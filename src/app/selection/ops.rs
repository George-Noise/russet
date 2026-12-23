//! The selection's clipboard + document ops: the in-app clipboard's
//! SAVE side (copy / cut — both ANNOUNCE the random token to the OS
//! clipboard through [`App::announce_clipboard_token`], owner request
//! 2026-12-23, the F18 OS-interop half), the paste SEEDING (one
//! [`App::seed_paste`] path for every source — the internal piece, the
//! OS image, the scaled OS image; the DECISION of what to paste lives in
//! [`app::clipboard`](super::super::clipboard), the commit is
//! `paste_drag`'s), the clipboard-less delete (the cut's erase, nothing
//! saved — owner request 2026-12-21), the GLOBAL Select All (the
//! full-canvas rect replace) and the crop (every layer, one node per
//! layer through the Resize machinery).

use eframe::egui::{Color32, ColorImage, Pos2};

use super::{App, PasteDrag};
use crate::history_tree::ActionKind;
use crate::selection::{self, IRect, Region};

impl App {
    /// Copy: the selected pixels of the ACTIVE layer into the in-app
    /// clipboard (no history node — the pixels do not change).
    pub(in crate::app) fn copy_selection(&mut self) {
        let Some(mask) = self
            .selection
            .build_mask(self.canvas.width, self.canvas.height)
        else {
            return;
        };
        let Some(clip) = selection::extract_masked(self.layers.active().pixmap(), &mask) else {
            return;
        };
        self.clipboard = Some(clip);
        self.announce_clipboard_token();
        self.action_log.push("Copy");
    }

    /// Cut: copy + erase the selected pixels (ONE cut node — the post-cut
    /// buffer becomes the snapshot). The selection stays (Paint.NET-style).
    pub(in crate::app) fn cut_selection(&mut self) {
        let Some(mask) = self
            .selection
            .build_mask(self.canvas.width, self.canvas.height)
        else {
            return;
        };
        let Some(clip) = selection::extract_masked(self.layers.active().pixmap(), &mask) else {
            return;
        };
        self.clipboard = Some(clip);
        self.announce_clipboard_token();
        let bounds = self.selection.bounds();
        // THE SIZE MODEL'S DRAW GATE (owner request 2026-12-16): the erase
        // below writes to the active layer's own buffer — a layer
        // smaller/larger than the canvas fits FIRST (the visually neutral,
        // node-carrying lazy fit); the Cut node lands on top of it. The
        // fit happens after the extract above so the clipboard keeps the
        // pixels the layer actually held.
        self.fit_active_layer_to_canvas();
        selection::erase_masked(self.layers.active_mut().pixmap_mut(), &mask);
        if let Some(rect) = bounds {
            self.composite_dirty(rect.x.max(0) as u32, rect.y.max(0) as u32, rect.w, rect.h);
            self.sync_texture(rect.x.max(0) as u32, rect.y.max(0) as u32, rect.w, rect.h);
        }
        self.dirty = true;
        self.record_active_action(ActionKind::Cut, Color32::WHITE, None);
        self.action_log.push("Cut");
    }

    /// Delete (owner request 2026-12-21, the §3.9 hotkey): the Cut WITHOUT
    /// the clipboard — the selected pixels erased from the active layer,
    /// ONE `delete` node, the selection stays (Paint.NET-style, the cut's
    /// rule). NOTHING is saved anywhere: no extract runs, the in-app
    /// clipboard keeps whatever it held (an empty one stays empty).
    pub(in crate::app) fn delete_selection(&mut self) {
        let Some(mask) = self
            .selection
            .build_mask(self.canvas.width, self.canvas.height)
        else {
            return;
        };
        let bounds = self.selection.bounds();
        // THE SIZE MODEL'S DRAW GATE (owner request 2026-12-16): the erase
        // below writes to the active layer's own buffer — a layer
        // smaller/larger than the canvas fits FIRST (the visually neutral,
        // node-carrying lazy fit); the Delete node lands on top of it.
        self.fit_active_layer_to_canvas();
        selection::erase_masked(self.layers.active_mut().pixmap_mut(), &mask);
        if let Some(rect) = bounds {
            self.composite_dirty(rect.x.max(0) as u32, rect.y.max(0) as u32, rect.w, rect.h);
            self.sync_texture(rect.x.max(0) as u32, rect.y.max(0) as u32, rect.w, rect.h);
        }
        self.dirty = true;
        self.record_active_action(ActionKind::Delete, Color32::WHITE, None);
        self.action_log.push("Delete");
    }

    /// ONE seeding path for every paste source (the internal clipboard's
    /// piece, the OS image, the scaled OS image): the piece floats at the
    /// old stamp position — centered in the viewport (clamped inside the
    /// canvas) — so it appears where the immediate paste used to land and
    /// the user drags it from there. Lives here because the `PasteDrag`
    /// fields are private to the `selection` subtree. The commit paths
    /// (a drag's release, any canvas press, Enter) live in
    /// [`App::handle_paste_input`]; the clipboard SURVIVES (repeated
    /// Ctrl+V works: a re-paste RESTARTS the pending at the seed
    /// position, the Paint.NET re-paste rule), and a canvas gesture in
    /// flight (a stroke, a move drag, a text entry) refuses the paste —
    /// starting the piece under a live gesture would freeze its
    /// per-frame dispatch (the Select All hotkey's rule).
    pub(in crate::app) fn seed_paste(&mut self, clip: tiny_skia::Pixmap) {
        let content = self.ctx.content_rect();
        let center = self.canvas_pos(self.canvas_rect(content), content.center());
        let x = (center.x - clip.width() as f32 / 2.0).round() as i64;
        let y = (center.y - clip.height() as f32 / 2.0).round() as i64;
        let x = x.clamp(0, (self.canvas.width as i64 - clip.width() as i64).max(0));
        let y = y.clamp(0, (self.canvas.height as i64 - clip.height() as i64).max(0));
        let (w, h) = (clip.width(), clip.height());
        let overlay = self.ctx.load_texture(
            "paste_overlay",
            ColorImage::from_rgba_premultiplied(
                [clip.width() as usize, clip.height() as usize],
                clip.data(),
            ),
            self.canvas_texture_options(),
        );
        self.paste_drag = Some(PasteDrag {
            floating: clip,
            origin: IRect { x, y, w, h },
            grab: None,
            offset: (0, 0),
            overlay,
        });
        self.ctx.request_repaint();
    }

    /// Select All (owner request 2026-11-24, the Ctrl+A hotkey in
    /// `input/hotkeys.rs` and the Edit menu item): one Rect region covering
    /// the WHOLE canvas replaces the selection. Layers keep their own
    /// sizes since the 2026-12-16 size model — the full-canvas rect is
    /// still "everything the canvas shows": the copy/cut/move ops read
    /// the ACTIVE layer through the canvas-space mask, and a mismatched
    /// layer fits lazily when one of them writes (the mask simply reads
    /// less of a smaller layer). A replace (not an add): pressing Ctrl+A
    /// twice lands the same rect, never a doubled op list.
    pub(in crate::app) fn select_all(&mut self) {
        let (width, height) = (self.canvas.width, self.canvas.height);
        self.selection.replace(
            Some(Region::Rect {
                a: Pos2::new(0.0, 0.0),
                b: Pos2::new(width as f32, height as f32),
            }),
            width,
            height,
        );
        self.action_log.push("Select all");
    }

    /// Crop: the canvas (and EVERY layer) becomes the selection's pixel
    /// bounds — the Resize machinery's per-layer crop (`crop_all`, one
    /// node per layer like a resize commit), then the display buffer
    /// rebuilds, the pending gestures drop (their coordinates shift) and
    /// the selection clears (its bounds shift off-canvas), exactly like
    /// `apply_resize`. Zoom and pan do not change.
    pub(in crate::app) fn crop_to_selection(&mut self) {
        let Some(rect) = self.selection.bounds() else {
            return;
        };
        self.cancel_select_gesture();
        self.cancel_paste();
        self.layers.crop_all(rect.x, rect.y, rect.w, rect.h);
        self.cancel_preview();
        self.cancel_text_edit();
        self.selection.clear();
        self.canvas.resize_canvas(rect.w, rect.h);
        self.refresh_composite();
        self.dirty = true;
        self.action_log
            .push(format!("Canvas cropped to {}×{}", rect.w, rect.h));
    }
}
