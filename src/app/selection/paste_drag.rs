//! The pending paste's interaction (owner request 2026-12-22, the
//! DEBTS-functional F18 half): the clipboard's piece floats ABOVE the
//! canvas — nothing is stamped until the user places it. This module owns
//! the frame handler (the drag tracking, the commit paths and the cancel
//! paths), the commit (the stamp + ONE paste node + the pasted-rect
//! selection, the move's off-canvas clip rule) and the cancel (a pure
//! state drop — the pending never touched a pixel). The seeding lives in
//! [`ops`](super::ops), the rendering in [`overlay`](super::overlay).

use eframe::egui::{self, Key, PointerButton, Pos2, Rect};

use super::{App, PasteDrag};
use crate::history_tree::ActionKind;
use crate::selection::{IRect, Region, stamp};

impl App {
    /// One frame of the pending paste (the dispatch lives in `draw_canvas`
    /// in front of the per-tool match — the piece is GLOBAL clipboard
    /// state, any tool's frame routes here, and the tool dispatch stands
    /// down while the piece waits). The keyboard paths (Enter commit, Esc
    /// cancel) keep the hotkey ladder's gates: a focused text field keeps
    /// its keys (the wants-keyboard gate) and the §3.15 startup prompt
    /// owns Enter/Esc while it is open. The pointer protocol:
    /// - a press INSIDE the piece starts the drag (the grab anchors the
    ///   pointer to the piece; a same-frame press+release — a fast click —
    ///   accepts the piece where it floats);
    /// - the drag follows the pointer with the integer offset (the layer
    ///   is never written — the overlay carries the piece), the release
    ///   commits the stamp at the final offset;
    /// - a press OUTSIDE the piece accepts the piece where it floats (the
    ///   click says "yes, there" — the Paint.NET commit-on-outside-click;
    ///   the piece was never part of the document, so a deliberate
    ///   discard has its own key: Esc).
    ///
    /// A REAL pan (the Space/middle drag; the touch session) cancels —
    /// the same rule the Select gestures apply.
    pub(in crate::app) fn handle_paste_input(
        &mut self,
        ui: &egui::Ui,
        rect: Rect,
        response: &egui::Response,
        panning: bool,
        dispatch_suppressed: bool,
    ) {
        let (cursor, primary_pressed, any_released, enter, escape) = ui.input(|i| {
            (
                i.pointer.latest_pos(),
                i.pointer.button_pressed(PointerButton::Primary),
                i.pointer.any_released(),
                i.key_pressed(Key::Enter),
                i.key_pressed(Key::Escape),
            )
        });
        let pos = cursor.map(|c| self.canvas_pos(rect, c));
        let keyboard_free = !self.ctx.egui_wants_keyboard_input() && self.startup_prompt.is_none();

        // Esc first: the piece is discarded — nothing was ever stamped, so
        // the cancel is a pure state drop; the selection stays what it was
        // (the NEXT Esc deselects — the ladder's GLOBAL Esc guard stands
        // down while the pending is live, so the piece sees its key first).
        if keyboard_free && escape {
            self.cancel_paste();
            return;
        }
        // A REAL pan takes the pointer (the Space/middle-button drag; the
        // multi-touch touch session): the piece is dropped — the same
        // cancel the Select gestures apply.
        if panning {
            self.cancel_paste();
            return;
        }
        // Enter commits the piece where it floats (the keyboard path of
        // the click accept — move the mouse, press Enter, no click).
        if keyboard_free && enter {
            self.commit_paste();
            return;
        }

        // The drag lives: track the offset (the canvas is not written
        // during the drag — the overlay carries the piece), commit the
        // stamp on release.
        if let Some(paste) = self.paste_drag.as_ref()
            && let Some(grab) = paste.grab
        {
            let last = paste.offset;
            let offset = match pos {
                Some(p) => ((p.x - grab.x).round() as i64, (p.y - grab.y).round() as i64),
                None => last,
            };
            if any_released {
                if let Some(p) = &mut self.paste_drag {
                    p.offset = offset;
                }
                self.commit_paste();
            } else {
                self.update_paste(offset);
            }
            return;
        }

        // No drag: a canvas press routes — inside the piece the drag grabs
        // (a same-frame press+release accepts instead), outside it the
        // piece is accepted where it floats. The press gates are the
        // gesture-less dispatch's own (the canvas hover; the web tap's
        // DUPLICATE press never dispatches — the Fill double-fire rule).
        if !primary_pressed || !response.hovered() || dispatch_suppressed {
            return;
        }
        let Some(p) = pos else {
            return;
        };
        if self.paste_hit(p) {
            if any_released {
                self.commit_paste();
            } else {
                self.start_paste_drag(p);
            }
        } else {
            self.commit_paste();
        }
    }

    /// Starts the drag: the grab anchors the pointer to the piece (the
    /// offset stays where it was — the press itself moves nothing). The
    /// drag redraw and the commit live in [`App::update_paste`] /
    /// [`App::commit_paste`].
    pub(super) fn start_paste_drag(&mut self, grab: Pos2) {
        if let Some(p) = &mut self.paste_drag {
            p.grab = Some(grab);
            self.ctx.request_repaint();
        }
    }

    /// One frame of a dragged piece: ONLY the integer offset updates —
    /// the layer is not written (the move drag's owner redesign
    /// 2026-11-20 applies verbatim: the floating piece is a separate
    /// element from the canvas and paints nothing onto it).
    pub(super) fn update_paste(&mut self, offset: (i64, i64)) {
        if let Some(p) = &mut self.paste_drag
            && p.offset != offset
        {
            p.offset = offset;
            self.ctx.request_repaint();
        }
    }

    /// Commits the pending paste: stamp the clipboard's piece at the
    /// CURRENT rect (the layer's ONLY write — the float painted nothing),
    /// refresh that region, select the pasted rect, and record ONE paste
    /// node with the post-paste layer. A piece dropped FULLY off-canvas
    /// places nothing (the stamp clips every pixel away — the layer does
    /// not change), so the commit falls back to the cancel's semantics: a
    /// pure state drop, no node, no Tool Log row. The clipboard SURVIVES
    /// (repeated pastes work).
    pub(super) fn commit_paste(&mut self) {
        let state = self.paste_drag.take();
        let Some(PasteDrag {
            floating,
            origin,
            offset,
            ..
        }) = state
        else {
            return;
        };
        let pasted = IRect {
            x: origin.x + offset.0,
            y: origin.y + offset.1,
            w: origin.w,
            h: origin.h,
        };
        let Some(clamped) = pasted.clamped(self.canvas.width, self.canvas.height) else {
            return;
        };
        // THE SIZE MODEL'S DRAW GATE (owner request 2026-12-16): the stamp
        // below writes to the active layer's own buffer — a layer
        // smaller/larger than the canvas fits FIRST (the visually neutral,
        // node-carrying lazy fit); the Paste node lands on top of it.
        self.fit_active_layer_to_canvas();
        stamp(
            self.layers.active_mut().pixmap_mut(),
            &floating,
            pasted.x,
            pasted.y,
        );
        self.composite_dirty(clamped.x as u32, clamped.y as u32, clamped.w, clamped.h);
        self.sync_texture(clamped.x as u32, clamped.y as u32, clamped.w, clamped.h);
        self.dirty = true;
        let (width, height) = (self.canvas.width, self.canvas.height);
        // The commit selects the ON-CANVAS strip directly (the move's
        // off-canvas clip rule, owner bug report 2026-11-20 — the
        // partially-off paste must not claim the clipped pixels).
        self.selection.replace(
            Some(Region::Rect {
                a: Pos2::new(clamped.x as f32, clamped.y as f32),
                b: Pos2::new(
                    (clamped.x + clamped.w as i64) as f32,
                    (clamped.y + clamped.h as i64) as f32,
                ),
            }),
            width,
            height,
        );
        self.record_active_action(ActionKind::Paste, egui::Color32::WHITE, None);
        self.action_log.push("Paste");
    }

    /// Drops the pending paste: nothing was ever stamped (the piece rode
    /// an overlay), so the cancel is a PURE STATE DROP — the layer, the
    /// selection and the clipboard are untouched, no node, no Tool Log
    /// row. Tool switches, pans, resizes, crops, document resets and
    /// canvas-tree moves go through here.
    pub(in crate::app) fn cancel_paste(&mut self) {
        self.paste_drag = None;
    }

    /// Whether the canvas point sits inside the piece's CURRENT rect
    /// (`origin` + `offset`) — the drag's grab hit test and the cursor's
    /// hover probe. A point past the piece's right/bottom edge is outside.
    pub(in crate::app) fn paste_hit(&self, p: Pos2) -> bool {
        match &self.paste_drag {
            Some(paste) => {
                let (x, y) = paste.rect_xy();
                p.x >= x as f32
                    && p.y >= y as f32
                    && p.x < (x + paste.origin.w as i64) as f32
                    && p.y < (y + paste.origin.h as i64) as f32
            }
            None => false,
        }
    }
}

impl PasteDrag {
    /// The piece's CURRENT top-left (`origin` + `offset`), in canvas
    /// pixels.
    pub(super) fn rect_xy(&self) -> (i64, i64) {
        (self.origin.x + self.offset.0, self.origin.y + self.offset.1)
    }
}
