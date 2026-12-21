//! The wet-display preview integration (owner bug report 2026-12-21, the
//! F27 payment): the pending Line/Shape ink integrates into the DISPLAY
//! BUFFER exactly the way the commit will read — the active layer's
//! content is substituted in the region composite
//! ([`crate::layers::composite_with_wet`]) with a wet pixmap that already
//! carries the ink composited over, so the in-flight preview shows the
//! COMMITTED BYTES at any layer opacity. The former tinted-texture
//! overlay (owner request 2026-12-18) drew the pending paint as an alpha
//! texture OVER the canvas display, where the active layer's own dimmed
//! content beneath the pending footprint showed through and stacked with
//! it — the owner's report: an OPAQUE second square's overlap with the
//! first read MORE opaque than either square (the overlap double-blended
//! the layer's own ink), correct again the moment the release committed.
//! The algebra killed every overlay fix: pending = ink·o ⊕ (layer·o ⊕
//! backdrop) vs committed = (ink ⊕ layer)·o ⊕ backdrop — src-over scaling
//! does not distribute over over; only recompositing with the ink already
//! INSIDE the layer is exact.
//!
//! The layers themselves are NEVER touched: the wet lives in
//! [`WetPreview`] — the active layer's plane view at gesture start
//! (`base`, canvas-rect sized) and the `live` pixmap the frame's ink
//! rasters stamp into — and only `App`'s display buffer
//! (`composite_with_wet` + `sync_texture`) receives the result. A
//! cancelled preview restores the plain composite over the touched rect
//! and leaves no trace and no history snapshot behind (the §3.5 promise,
//! now about the DISPLAY buffer: the layers stay pristine during the
//! whole gesture, the commit remains the single writer of layer pixels).
//!
//! The multi-calque structure survives (owner request 2026-12-07): the
//! caller passes the STABLE rasters (the cached prefix/suffix — rebuilt
//! only when the split plan moves, `stable_changed` flags it) and the
//! frame's single MOVING raster (the tail, or the whole-line fallback, or
//! a shape's scratch). Per frame only the moving rect's region is
//! recomposited: erase (base restore) over the previous frame's rect ∪
//! the current one, stamp, re-blend, partial upload — the stable pieces
//! ride the composite from the frame that built them.

use tiny_skia::Pixmap;

use super::App;
use crate::selection::stamp;
use crate::tools::{DirtyRect, StrokeScratch};

/// The wet-display state of ONE pending preview gesture: the active
/// layer's plane view at (re)start and the rect bookkeeping of what the
/// display currently shows. See the module doc.
pub(in crate::app) struct WetPreview {
    /// The active layer's plane content as the canvas rect sees it at the
    /// wet's start (the layer's pixmap blitted at the layer's plane
    /// offset) — the restore source for every erase.
    base: Pixmap,
    /// The wet content: `base` with the CURRENT frame's ink rasters
    /// stamped over (canvas-rect space, the composite's own mapping).
    live: Pixmap,
    /// The stack index the wet substitutes (the active layer at start —
    /// a mid-gesture switch restarts the wet against the new layer).
    layer_index: usize,
    /// The layer's plane offset at start (`pos − origin`): a change means
    /// the layer's placement moved — the base view is stale.
    delta: (i64, i64),
    /// The canvas rect the CURRENT stable stamps occupy (the prefix/suffix
    /// rasters' bbox; `None` = no stable pieces this gesture).
    stable: Option<DirtyRect>,
    /// The canvas rect of the PREVIOUS frame's moving raster — this
    /// frame's erase region always includes it.
    tail: Option<DirtyRect>,
    /// The canvas rect ANY wet frame ever displayed over — the final
    /// restore's region ([`App::wet_clear`]).
    touched: Option<DirtyRect>,
}

/// The canvas-rect bbox of one raster (its own canvas origin + size).
fn rect_of(s: &StrokeScratch) -> DirtyRect {
    DirtyRect {
        x: s.x,
        y: s.y,
        w: s.pm.width(),
        h: s.pm.height(),
    }
}

/// The bounding box of two rects (`None` either side).
fn union(a: Option<DirtyRect>, b: Option<DirtyRect>) -> Option<DirtyRect> {
    match (a, b) {
        (None, b) => b,
        (a, None) => a,
        (Some(a), Some(b)) => {
            let x0 = a.x.min(b.x);
            let y0 = a.y.min(b.y);
            let x1 = (a.x + a.w).max(b.x + b.w);
            let y1 = (a.y + a.h).max(b.y + b.h);
            Some(DirtyRect {
                x: x0,
                y: y0,
                w: x1 - x0,
                h: y1 - y0,
            })
        }
    }
}

/// Writes `src`'s bytes back over `rect` (both pixmaps canvas-rect sized,
/// the rect relative to both) — the wet's per-frame erase, a byte copy,
/// not a blend: the region may currently hold ink stamps that must
/// vanish.
fn restore_rect(dst: &mut Pixmap, src: &Pixmap, rect: DirtyRect) {
    let width = dst.width().min(src.width());
    let height = dst.height().min(src.height());
    let x1 = rect.x.saturating_add(rect.w).min(width);
    let y1 = rect.y.saturating_add(rect.h).min(height);
    if x1 <= rect.x || y1 <= rect.y {
        return;
    }
    let stride = dst.width() as usize * 4;
    let src_stride = src.width() as usize * 4;
    let src_data = src.data();
    let dst_data = dst.data_mut();
    for row in rect.y..y1 {
        let start = row as usize * stride + rect.x as usize * 4;
        let end = row as usize * stride + x1 as usize * 4;
        let src_start = row as usize * src_stride + rect.x as usize * 4;
        dst_data[start..end].copy_from_slice(&src_data[src_start..src_start + (end - start)]);
    }
}

impl App {
    /// Integrates ONE preview frame's pending ink into the display buffer.
    /// `stable` is the gesture's frozen rasters (the multi-calque
    /// prefix/suffix; empty for a shape or a whole-line fallback),
    /// restamped every frame over the recomposited region;
    /// `stable_changed` says the frozen plan was (re)built this frame —
    /// the PREVIOUS stable rect joins the erase region (the old stamps
    /// must vanish); `tail` is the frame's one moving raster (the live
    /// tail, the whole-line fallback, or a shape's scratch) — the region
    /// always covers the previous tail's rect ∪ the current one. An EMPTY
    /// frame (no stable, no tail) restores the display
    /// ([`App::wet_clear`]) — a dropped or degenerate gesture.
    pub(in crate::app) fn wet_show(
        &mut self,
        stable: &[&StrokeScratch],
        stable_changed: bool,
        tail: Option<&StrokeScratch>,
    ) {
        if stable.is_empty() && tail.is_none() {
            self.wet_clear();
            return;
        }

        let (width, height) = (self.canvas.width, self.canvas.height);
        // The wet rides the ACTIVE layer: a mid-gesture switch (or a moved
        // placement, or a canvas resize) makes the state stale — restart
        // against the current layer.
        let index = self.layers.active_layer();
        let origin = self.layers.canvas_origin();
        let delta = {
            let active = self.layers.active();
            (active.pos().0 - origin.0, active.pos().1 - origin.1)
        };
        let mut restarted = match &self.wet {
            Some(w) => {
                w.layer_index != index
                    || w.delta != delta
                    || (w.base.width(), w.base.height()) != (width, height)
            }
            None => true,
        };
        if restarted {
            // The display still shows the OLD wet over its touched rect —
            // restore it before the state is rebuilt (no-op when the wet
            // was already gone).
            self.wet_clear();
            let mut base = match Pixmap::new(width, height) {
                Some(pixmap) => pixmap,
                None => return, // impossible at the clamped canvas sizes
            };
            {
                let active = self.layers.active();
                // The plane view: dst (px, py) shows layer (px − delta.0,
                // py − delta.1) — the composite's own mapping reversed.
                stamp(&mut base, active.pixmap(), delta.0, delta.1);
            }
            self.wet = Some(WetPreview {
                live: base.clone(),
                base,
                layer_index: index,
                delta,
                stable: None,
                tail: None,
                touched: None,
            });
            restarted = true;
        }
        // A fresh wet carries NO stable stamps: everything stamps now.
        let stable_changed = stable_changed || restarted;

        let new_stable = stable
            .iter()
            .fold(None, |acc, s| union(acc, Some(rect_of(s))));
        let new_tail = tail.map(rect_of);
        let mut region = None;
        if stable_changed {
            region = union(region, self.wet.as_ref().and_then(|w| w.stable));
        }
        region = union(region, new_stable);
        region = union(region, self.wet.as_ref().and_then(|w| w.tail));
        region = union(region, new_tail);
        let Some(region) = region else {
            return;
        };

        // Erase + stamp: the wet content over the region is the base with
        // exactly THIS frame's ink on it (the rasters' rects all sit
        // inside the region).
        if let Some(w) = self.wet.as_mut() {
            restore_rect(&mut w.live, &w.base, region);
            for s in stable {
                stamp(&mut w.live, &s.pm, i64::from(s.x), i64::from(s.y));
            }
            if let Some(s) = tail {
                stamp(&mut w.live, &s.pm, i64::from(s.x), i64::from(s.y));
            }
        }

        // Re-blend the region with the wet layer substituted and upload it.
        {
            let Some(w) = self.wet.as_ref() else {
                return;
            };
            let stack = self.layers.stack();
            crate::layers::composite_with_wet(
                stack,
                w.layer_index,
                &w.live,
                self.canvas.pixmap_mut(),
                region.x,
                region.y,
                region.w,
                region.h,
                origin,
            );
        }
        self.sync_texture(region.x, region.y, region.w, region.h);

        if let Some(w) = self.wet.as_mut() {
            w.stable = new_stable;
            w.tail = new_tail;
            w.touched = union(w.touched, Some(region));
        }
    }

    /// Restores the display buffer over EVERY rect the wet ever displayed
    /// (the plain composite from the layers — the pending ink leaves no
    /// trace) and drops the state. A no-op without a wet.
    pub(in crate::app) fn wet_clear(&mut self) {
        let Some(w) = self.wet.take() else {
            return;
        };
        let Some(rect) = w.touched else {
            return;
        };
        let origin = self.layers.canvas_origin();
        crate::layers::composite(
            self.layers.stack(),
            self.canvas.pixmap_mut(),
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            origin,
        );
        self.sync_texture(rect.x, rect.y, rect.w, rect.h);
    }
}
