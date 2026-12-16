//! The canvas CLICK tools: the Eyedropper's press/drag sampling and the
//! Fill tool's flood click — the tools that act at the PRESS (no drag
//! gesture state), sharing the well policy (primary for LMB, secondary
//! for RMB), the selection clip and the zero-written-bbox guard (a fill
//! that writes nothing records no node). Pure code motion out of the
//! parent (the 2026-12-15 split round): every line moved verbatim, no
//! behavior change.

use eframe::egui::{self, Color32, PointerButton, Rect};
use tiny_skia::PremultipliedColorU8;

use super::super::App;
use crate::history_tree::ActionKind;
use crate::tools::pick_color;

impl App {
    /// Eyedropper: pressing on the canvas samples the pixel under the
    /// pointer into the primary (LMB) or secondary (RMB) well, and holding
    /// the button down keeps sampling while dragging (Paint.NET-style).
    /// Never touches the canvas or the history.
    pub(in crate::app) fn handle_pick(
        &mut self,
        ui: &egui::Ui,
        rect: Rect,
        response: &egui::Response,
        panning: bool,
    ) {
        if panning {
            return;
        }
        let (cursor, primary_down, secondary_down, primary_pressed, secondary_pressed) =
            ui.input(|i| {
                (
                    i.pointer.latest_pos(),
                    i.pointer.button_down(PointerButton::Primary),
                    i.pointer.button_down(PointerButton::Secondary),
                    i.pointer.button_pressed(PointerButton::Primary),
                    i.pointer.button_pressed(PointerButton::Secondary),
                )
            });
        let start = (primary_pressed || secondary_pressed) && response.hovered();
        let drag_continue = response.dragged();
        if !start && !drag_continue {
            return;
        }
        let Some(cursor) = cursor else {
            return;
        };
        if !rect.contains(cursor) {
            return;
        }
        let pos = self.canvas_pos(rect, cursor);
        let x = pos.x.floor() as i32;
        let y = pos.y.floor() as i32;
        if x < 0 || y < 0 || x >= self.canvas.width as i32 || y >= self.canvas.height as i32 {
            return;
        }
        let Some(color) = pick_color(self.canvas.pixmap(), x as u32, y as u32) else {
            return;
        };
        if primary_down {
            self.tools.primary = color;
        } else if secondary_down {
            self.tools.secondary = color;
        }
    }

    /// The fill click's gate: `false` when an active selection does NOT
    /// contain the seed pixel — the click then floods nothing (owner
    /// request 2026-11-23: "if even one pixel is selected the fill
    /// must only fire inside the selection"). No selection = the
    /// fill fires anywhere.
    pub(super) fn fill_click_inside_selection(
        clip: Option<&crate::selection::Mask>,
        seed: (i64, i64),
    ) -> bool {
        clip.is_none_or(|mask| mask.get(seed.0, seed.1))
    }

    /// The Fill tool (owner request 2026-11-23: "the fill can be made with the
    /// same method as the magic wand's selection — the methods are very
    /// similar"): a click floods the clicked color band on the ACTIVE LAYER
    /// through [`crate::selection::flood_pixels`] — the wand's exact core —
    /// and paints the reached pixels with the frozen color: primary (LMB) or
    /// secondary (RMB), the same well policy the freehand strokes follow.
    /// The color bands are sampled on the layer itself (not the composite —
    /// the layer is what the fill paints), an active selection confines the
    /// click itself (outside it the click floods NOTHING), the masked-out
    /// pixels inside are skipped (the stroke-clip snapshot convention), and
    /// one click = one [`ActionKind::Fill`] node with the post-fill snapshot
    /// — unless NOTHING was written (a click outside an active selection, or
    /// a flood entirely masked out: neither changes a pixel, so neither
    /// records a node — owner bug report 2026-11-23, the cut-hole crash).
    pub(in crate::app) fn handle_fill_input(
        &mut self,
        ui: &egui::Ui,
        rect: Rect,
        response: &egui::Response,
        panning: bool,
    ) {
        if panning {
            return;
        }
        let (cursor, primary_pressed, secondary_pressed) = ui.input(|i| {
            (
                i.pointer.latest_pos(),
                i.pointer.button_pressed(PointerButton::Primary),
                i.pointer.button_pressed(PointerButton::Secondary),
            )
        });
        if !(primary_pressed || secondary_pressed) || !response.hovered() {
            return;
        }
        let Some(cursor) = cursor else {
            return;
        };
        if !rect.contains(cursor) {
            return;
        }
        let pos = self.canvas_pos(rect, cursor);
        let seed = (pos.x.floor() as i64, pos.y.floor() as i64);
        // The selection confines the CLICK itself: with an active
        // selection a fill click outside it floods NOTHING (no pixels, no
        // history node) — the mis-click that used to flood the whole
        // background outside the mask cannot even start (owner request
        // 2026-11-23; it is also the root of the cut-hole crash the zero
        // written-bbox guard already stops one layer deeper).
        let clip = self.selection_clip();
        if !Self::fill_click_inside_selection(clip.as_ref(), seed) {
            return;
        }
        // THE SIZE MODEL'S DRAW GATE (owner request 2026-12-16): the flood
        // reads the LAYER's own pixels — a layer smaller/larger than the
        // canvas fits FIRST (the visually neutral, node-carrying lazy fit),
        // so the flood works on the full canvas and the fill node lands on
        // top of the fit's resize node.
        self.fit_active_layer_to_canvas();
        // The color freezes at the click (one gesture = one color, the
        // stroke convention).
        let color = if secondary_pressed {
            self.tools.secondary
        } else {
            self.tools.primary
        };
        // The flood READS the layer (the borrow ends with the block); the
        // WRITE happens after, on the owned pixel set. The tolerance is the
        // panel's percent slider converted per channel (owner request
        // 2026-11-23: the threshold knob drives both flood tools).
        let tolerance = crate::selection::tolerance_from_percent(self.tools.flood_tolerance_pct);
        let spans = {
            let pm = self.layers.active().pixmap();
            let (width, height) = (pm.width(), pm.height());
            crate::selection::flood_spans(width, height, seed, tolerance, |px, py| {
                pm.pixel(px as u32, py as u32)
                    .map(crate::tools::sample_bytes_of)
            })
        };
        if spans.is_empty() {
            return;
        }
        let bounds = self.paint_flood_spans(&spans, color, clip.as_ref());
        if bounds.2 == 0 || bounds.3 == 0 {
            // Every flooded pixel was masked out by the selection: nothing
            // changed, so no composite, no history node (the crash guard —
            // owner bug report 2026-11-23).
            return;
        }
        let (x, y) = (bounds.0.max(0) as u32, bounds.1.max(0) as u32);
        let (w, h) = (bounds.2 as u32, bounds.3 as u32);
        self.composite_dirty(x, y, w, h);
        self.sync_texture(x, y, w, h);
        self.dirty = true;
        // One click = one node with the post-fill canvas (the stroke
        // release's shape).
        self.record_active_action(ActionKind::Fill, color, None);
        self.action_log.push("Fill");
        ui.ctx().request_repaint();
    }

    /// Writes the flooded SPANS: an src-over stamp of `color` per pixel,
    /// skipping the ones an active selection masks out. Returns the written
    /// bbox `(x, y, w, h)` for the dirty-region sync — `(0, 0, 0, 0)` when
    /// NOT A SINGLE pixel was written (owner bug report 2026-11-23: a fill
    /// click whose flood lies entirely outside the active selection — easy
    /// after a cut, because the transparent hole displays white, the same
    /// as the background — used to run the bbox arithmetic
    /// `i64::MIN - i64::MAX` into an overflow panic that killed the app;
    /// the caller treats the zero bbox as "nothing painted").
    ///
    /// The span form (the 2026-11-23 flood rewrite): the runs come
    /// in-canvas by construction (the core clamps to the grid), so there
    /// are no per-pixel bounds checks — the loop indexes the span's row
    /// slice directly; only the row index is defensively re-checked. The
    /// bbox is still updated per WRITTEN pixel (a selection may cut a
    /// span's ends off), the blend is the same src-over mix — a translucent
    /// fill composites, an opaque one replaces — and the transparent-hole
    /// case (a fill color over alpha-0 pixels) runs the identical math.
    pub(super) fn paint_flood_spans(
        &mut self,
        spans: &[crate::selection::FloodSpan],
        color: Color32,
        clip: Option<&crate::selection::Mask>,
    ) -> (i64, i64, i64, i64) {
        let (mut min_x, mut min_y) = (i64::MAX, i64::MAX);
        let (mut max_x, mut max_y) = (i64::MIN, i64::MIN);
        let (r, g, b, a) = (color.r(), color.g(), color.b(), color.a());
        // egui's Color32 stores PREMULTIPLIED bytes (from_rgba_unmultiplied
        // premultiplies at construction), and the pixmap buffer is
        // premultiplied too — so the blend already runs in premultiplied
        // space: `out = src + dst × (1 - src_a)`. The channels can never
        // exceed the alpha (they are premultiplied BY CONSTRUCTION), so
        // `from_rgba` below accepts every real color.
        let pm = self.layers.active_mut().pixmap_mut();
        let (stride, height) = (pm.width() as usize, pm.height() as i64);
        let dst = pm.pixels_mut();
        // src-over of a pixel of `color`: the premultiplied source is added
        // to the destination scaled by the source's inverse alpha (the same
        // blend the layer composite runs — a translucent fill composites,
        // an opaque one replaces).
        let ia = 255 - a as u32;
        let mix = |s: u32, d: u8| (s + (d as u32 * ia + 127) / 255) as u8;
        for span in spans {
            debug_assert!(
                span.x0 >= 0 && span.x1 < stride as i64,
                "the flood core clamps spans to the grid"
            );
            if span.y < 0 || span.y >= height {
                continue;
            }
            let row = &mut dst[span.y as usize * stride..];
            for x in span.x0..=span.x1 {
                if let Some(mask) = clip
                    && !mask.get(x, span.y)
                {
                    continue;
                }
                let d = row[x as usize];
                let out = PremultipliedColorU8::from_rgba(
                    mix(r as u32, d.red()),
                    mix(g as u32, d.green()),
                    mix(b as u32, d.blue()),
                    mix(a as u32, d.alpha()),
                )
                .unwrap_or(d);
                row[x as usize] = out;
                min_x = min_x.min(x);
                min_y = min_y.min(span.y);
                max_x = max_x.max(x + 1);
                max_y = max_y.max(span.y + 1);
            }
        }
        if max_x == i64::MIN {
            return (0, 0, 0, 0);
        }
        (
            min_x,
            min_y,
            max_x.saturating_sub(min_x),
            max_y.saturating_sub(min_y),
        )
    }
}
