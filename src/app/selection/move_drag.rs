//! The selection's MOVE drag: the lift (the selected pixels leave the
//! layer into a floating buffer + a full-layer backup), the per-frame
//! integer offset tracking, the release commit (stamp + ONE move node,
//! the zero-offset release records nothing) and the cancel restore. Pure
//! code motion out of the parent (the 2026-12-15 split round): every line
//! moved verbatim, no behavior change.

use eframe::egui::{self, Color32, Pos2};

use super::{App, SelectGesture};
use crate::history_tree::ActionKind;
use crate::selection::{self, IRect};

impl App {
    /// Starts the move: lift the selected pixels out of the active layer
    /// (erased from it — the full-layer backup rides along for the
    /// restore), and draw them back at the zero offset. The drag redraw
    /// and the commit live in [`App::redraw_moved`] / [`App::commit_move`].
    pub(super) fn start_move(&mut self, grab: Pos2) {
        let Some(mask) = self
            .selection
            .build_mask(self.canvas.width, self.canvas.height)
        else {
            return;
        };
        let Some(origin) = self.selection.bounds() else {
            return;
        };
        // THE SIZE MODEL'S DRAW GATE (owner request 2026-12-16): a layer
        // smaller/larger than the canvas fits FIRST — the visually neutral,
        // node-carrying lazy fit — and the fit rides INSIDE the move
        // session (the touch takeover's revert removes it with the
        // session's nodes). BEFORE the extract and the full-layer backup,
        // so both see the FITTED buffer: a cancel restores the backup = the
        // fit node's own snapshot — buffer and tree never diverge.
        self.fit_active_layer_to_canvas();
        let Some(floating) = selection::extract_masked(self.layers.active().pixmap(), &mask) else {
            return;
        };
        let backup = self.layers.active().pixmap().clone();
        // The lift: erase the selected pixels (one composite + texture sync
        // over the bounds) — the ONLY layer write until the release. The
        // floating buffer rides as a GPU overlay texture (kept alive by the
        // gesture) instead of being re-stamped into the layer per frame.
        selection::erase_masked(self.layers.active_mut().pixmap_mut(), &mask);
        let overlay = self.ctx.load_texture(
            "select_move_overlay",
            egui::ColorImage::from_rgba_premultiplied(
                [floating.width() as usize, floating.height() as usize],
                floating.data(),
            ),
            self.canvas_texture_options(),
        );
        self.composite_dirty(
            origin.x.max(0) as u32,
            origin.y.max(0) as u32,
            origin.w,
            origin.h,
        );
        self.sync_texture(
            origin.x.max(0) as u32,
            origin.y.max(0) as u32,
            origin.w,
            origin.h,
        );
        self.dirty = true;
        self.select_gesture = SelectGesture::MoveDrag {
            floating,
            backup,
            origin,
            grab,
            offset: (0, 0),
            overlay,
        };
        self.ctx.request_repaint();
    }

    /// One frame of a moved selection: ONLY the integer offset updates —
    /// the layer is not written (owner redesign 2026-11-20: the drag must
    /// not paint onto the canvas at all; the pixels follow the pointer as
    /// the overlay element).
    pub(super) fn update_move(&mut self, offset: (i64, i64)) {
        if let SelectGesture::MoveDrag { offset: last, .. } = &mut self.select_gesture
            && *last != offset
        {
            *last = offset;
            self.ctx.request_repaint();
        }
    }

    /// Commits a released move: stamp the floating at the final offset
    /// (the layer's second and last write — the drag itself painted
    /// nothing), refresh that region, translate the selection, and record
    /// ONE move node with the post-move layer (the pixels already sit at
    /// the final position). A ZERO-OFFSET release (owner request
    /// 2026-12-05 — a plain click inside the selection that never dragged)
    /// stamps the lift right back — a byte-identical canvas — and records
    /// no node and no Tool Log row.
    pub(super) fn commit_move(&mut self, offset: (i64, i64)) {
        let state = std::mem::replace(&mut self.select_gesture, SelectGesture::None);
        let SelectGesture::MoveDrag {
            floating, origin, ..
        } = state
        else {
            return;
        };
        let moved = IRect {
            x: origin.x + offset.0,
            y: origin.y + offset.1,
            w: origin.w,
            h: origin.h,
        };
        selection::stamp(
            self.layers.active_mut().pixmap_mut(),
            &floating,
            moved.x,
            moved.y,
        );
        if let Some(dirty) = moved.clamped(self.canvas.width, self.canvas.height) {
            self.composite_dirty(dirty.x as u32, dirty.y as u32, dirty.w, dirty.h);
            self.sync_texture(dirty.x as u32, dirty.y as u32, dirty.w, dirty.h);
        }
        self.dirty = true;
        let (width, height) = (self.canvas.width, self.canvas.height);
        self.selection.translate(offset.0, offset.1, width, height);
        // Owner bug report 2026-11-20: a move that lands PARTIALLY
        // off-canvas must shrink the selection to the pixels that actually
        // survived (the stamp clips them) — the un-clipped region list
        // would restore the full shape on the next move, because
        // `contains` (the move hit test) and `translate` work on the ops,
        // not the derived views.
        self.selection.clip_to_canvas(width, height);
        if offset != (0, 0) {
            self.record_active_action(ActionKind::Move, Color32::WHITE, None);
            self.action_log.push("Selection moved");
        }
    }

    /// Drops the pending gesture, restoring a lifted move (the ONLY
    /// gesture state that touched pixels): the full-layer backup goes back
    /// and one composite pass refreshes the buffer. Tool switches, pans,
    /// resizes and document resets go through here.
    pub(in crate::app) fn cancel_select_gesture(&mut self) {
        let state = std::mem::replace(&mut self.select_gesture, SelectGesture::None);
        let SelectGesture::MoveDrag { backup, .. } = state else {
            return;
        };
        let (width, height) = (self.canvas.width, self.canvas.height);
        selection::restore_region(
            self.layers.active_mut().pixmap_mut(),
            &backup,
            IRect {
                x: 0,
                y: 0,
                w: width,
                h: height,
            },
        );
        self.refresh_composite();
        self.dirty = true;
    }
}
