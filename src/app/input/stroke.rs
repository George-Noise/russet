//! The freehand stroke machinery (pencil / brush / eraser): the gesture's
//! press → drag → release pipeline, the color/tool freeze at stroke start,
//! the selection-clip snapshot, the smoothed-piece painting (direct for
//! the pencil, the wet layer for brush/eraser), the release's ONE history
//! node commit (with the no-op gesture rule) and the gesture state reset.
//! Pure code motion out of the parent (the 2026-12-15 split round): every
//! line moved verbatim, no behavior change.

use eframe::egui::{self, Color32, Key, PointerButton, Pos2, Rect};

use super::super::App;
use crate::history_tree::ActionKind;
use crate::tools::{
    PencilTrail, SmoothPiece, SmoothStroke, StrokeWet, Tool, draw_segment, pencil_pixel,
    rasterize_smooth_pieces,
};

impl App {
    fn stroke_color(&self) -> Color32 {
        match self.tools.tool {
            Tool::Eraser => Color32::WHITE,
            Tool::Pencil | Tool::Brush => {
                if self.stroke_button == Some(PointerButton::Secondary) {
                    self.tools.secondary
                } else {
                    self.tools.primary
                }
            }
            // Unreachable in practice: the Line/Shape/Text tools freeze
            // their color when the gesture starts (see preview.rs /
            // text_tool.rs); the Eyedropper never paints; Select never
            // strokes; the Fill commits in one click (its own handler).
            Tool::Eyedropper
            | Tool::Line
            | Tool::Shape
            | Tool::Text
            | Tool::Select
            | Tool::Fill => {
                if self.stroke_button == Some(PointerButton::Secondary) {
                    self.tools.secondary
                } else {
                    self.tools.primary
                }
            }
        }
    }

    pub(super) fn paint_segment(&mut self, from: Pos2, to: Pos2) {
        let color = self.stroke_color();
        let tool = self.stroke_tool.unwrap_or(self.tools.tool);
        let size = self.tools.size;
        // Brush/eraser paint through the gesture's wet layer (owner bug
        // fix 2026-11-23): the press dot lands in the scratch at full
        // alpha, so a translucent color cannot double-blend under the
        // first frame's start cap. The pencil keeps the direct path — its
        // trail dedupes the dot's pixel instead.
        if matches!(tool, Tool::Brush | Tool::Eraser) {
            self.paint_wet_segment(from, to, color, tool, size);
            return;
        }
        // The gesture paints the ACTIVE layer's buffer; the display buffer
        // is re-blended for the same dirty region right after.
        let dirty = draw_segment(
            self.layers.active_mut().pixmap_mut(),
            tool,
            size,
            color,
            from,
            to,
            self.stroke_clip.as_ref(),
        );
        if let Some(dirty) = dirty {
            self.stroke_painted = true;
            self.composite_dirty(dirty.x, dirty.y, dirty.w, dirty.h);
            self.sync_texture(dirty.x, dirty.y, dirty.w, dirty.h);
            self.dirty = true;
        }
    }

    /// The press dot of a wet (brush/eraser) gesture: starts the wet layer
    /// over the active layer's CURRENT pixels (the base every recomposite
    /// blends against) and marks the dot's coverage in the scratch with
    /// the brush geometry (the scratch is coverage-only — the eraser's
    /// destination-out must not carve its own footprint out of it), then
    /// recomposites the dot's region once.
    fn paint_wet_segment(&mut self, from: Pos2, to: Pos2, color: Color32, tool: Tool, size: f32) {
        let erase = matches!(tool, Tool::Eraser);
        if self.stroke_wet.is_none()
            && let Some(wet) = StrokeWet::start(self.layers.active().pixmap())
        {
            self.stroke_wet = Some(wet);
        }
        let Some(mut wet) = self.stroke_wet.take() else {
            return;
        };
        let dirty = draw_segment(
            wet.scratch_mut(),
            Tool::Brush,
            size,
            full_alpha(color),
            from,
            to,
            None,
        );
        self.composite_wet_region(&mut wet, dirty, color, erase);
        self.stroke_wet = Some(wet);
    }

    /// Recomposites the wet layer's `dirty` region onto the active layer
    /// and syncs the display buffer + texture for it (the wet path's tail
    /// shared by the press dot and the frame pieces).
    fn composite_wet_region(
        &mut self,
        wet: &mut StrokeWet,
        dirty: Option<crate::tools::DirtyRect>,
        color: Color32,
        erase: bool,
    ) {
        let Some(dirty) = dirty else {
            return;
        };
        let region = {
            let layer = self.layers.active_mut().pixmap_mut();
            wet.composite_region(layer, dirty, color, erase, self.stroke_clip.as_ref())
        };
        if let Some(region) = region {
            self.stroke_painted = true;
            self.composite_dirty(region.x, region.y, region.w, region.h);
            self.sync_texture(region.x, region.y, region.w, region.h);
            self.dirty = true;
        }
    }

    /// Rasterizes one frame's smoothed pieces into the ACTIVE layer's
    /// buffer in one batch (one dirty-rect composite + texture sync for
    /// the whole frame, however many pointer events it carried) and
    /// paints with the color captured at stroke START — the gesture's
    /// single history-node color. Brush/eraser route through the gesture's
    /// wet layer instead (owner bug fix 2026-11-23 — see
    /// [`Self::paint_wet_pieces`]); a mid-gesture tool switch re-rasterizes
    /// nothing (the tool is frozen at stroke start). `pin` is the release
    /// hook (see [`crate::tools::smooth::rasterize_smooth_pieces`]).
    pub(super) fn paint_smooth_pieces(&mut self, pieces: &[SmoothPiece], pin: Option<Pos2>) {
        let Some(color) = self.stroke_paint else {
            return;
        };
        let tool = self.stroke_tool.unwrap_or(self.tools.tool);
        let size = self.tools.size;
        if matches!(tool, Tool::Brush | Tool::Eraser) {
            self.paint_wet_pieces(pieces, pin, color, tool, size);
            return;
        }
        let dirty = rasterize_smooth_pieces(
            self.layers.active_mut().pixmap_mut(),
            tool,
            size,
            color,
            pieces,
            &mut self.stroke_trail,
            pin,
            self.stroke_clip.as_ref(),
        );
        if let Some(dirty) = dirty {
            self.stroke_painted = true;
            self.composite_dirty(dirty.x, dirty.y, dirty.w, dirty.h);
            self.sync_texture(dirty.x, dirty.y, dirty.w, dirty.h);
            self.dirty = true;
        }
    }

    /// One frame's pieces of a wet (brush/eraser) gesture: rasterizes them
    /// into the wet scratch — one continuous FULL-ALPHA stroke (the pieces
    /// join at their shared midpoints, so a frame adds no seams; overlaps
    /// union instead of stacking) — and recomposites the changed region
    /// from the gesture-start base. The layer therefore always shows the
    /// one-shot result: the whole gesture's coverage blended with the
    /// stroke's alpha exactly once, so the frame joints and the press dot
    /// are indistinguishable from the stroke body even with a translucent
    /// color (owner bug fix 2026-11-23). The eraser marks its footprint
    /// with the brush geometry too (the scratch is coverage-only) and the
    /// composite destination-outs by the coverage once.
    fn paint_wet_pieces(
        &mut self,
        pieces: &[SmoothPiece],
        pin: Option<Pos2>,
        color: Color32,
        tool: Tool,
        size: f32,
    ) {
        let erase = matches!(tool, Tool::Eraser);
        let Some(mut wet) = self.stroke_wet.take() else {
            return;
        };
        let dirty = rasterize_smooth_pieces(
            wet.scratch_mut(),
            Tool::Brush,
            size,
            full_alpha(color),
            pieces,
            &mut self.stroke_trail,
            pin,
            None,
        );
        self.composite_wet_region(&mut wet, dirty, color, erase);
        self.stroke_wet = Some(wet);
    }

    /// Rasterizes the smoothing window's closing piece (the last midpoint
    /// → the final raw point) so a released stroke carries its full path.
    /// The pencil's trail pins on the raw release point: the stroke ends
    /// exactly on the released pixel, like the classic Bresenham run.
    fn flush_stroke_close(&mut self) {
        if let Some(piece) = self.stroke_smooth.close() {
            let pin = match piece {
                SmoothPiece::Line { to, .. } | SmoothPiece::Quad { to, .. } => Some(to),
            };
            self.paint_smooth_pieces(std::slice::from_ref(&piece), pin);
        }
    }

    /// Commits an in-flight freehand gesture as its ONE history node —
    /// the pointer RELEASE path's body (`handle_stroke`, with its Tool
    /// Log row). One gesture = one node of ONE tool — the tool frozen
    /// at stroke start — with the whole gesture's pixels on record; the
    /// whole gesture state resets with it, so the leftover finger of a
    /// touch session paints nothing until every finger has lifted (the
    /// multi-touch takeover in [`super::touch_takeover`] never gets here:
    /// it discards the in-flight stroke and reverts to the baseline — a
    /// zoom/pan attempt records no node at all). A gesture that wrote NO
    /// pixel (owner request 2026-12-05 — a stray press outside the
    /// canvas, a stroke fully outside the selection) records no node and
    /// no Tool Log row either.
    pub(in crate::app) fn commit_stroke_gesture(&mut self) {
        if self.is_stroking {
            // The smoothing window holds a closing piece; rasterize it
            // BEFORE the snapshot so the recorded canvas carries the whole
            // stroke.
            self.flush_stroke_close();
            // The no-op gesture (owner request 2026-12-05): a press or
            // stroke that wrote NO pixel — a stray click outside the
            // canvas, a stroke fully outside the selection — records no
            // node and no Tool Log row. The paint tails set
            // `stroke_painted` only when their rasterizer reported a
            // write; the closing piece above had its chance to set it.
            if self.stroke_painted
                && let Some(color) = self.stroke_paint.take()
            {
                // One gesture = one node of ONE tool — the tool frozen at
                // stroke start, not whatever a hotkey switched to mid-drag
                // (the pixels were painted with the frozen tool's wet
                // layer).
                let gesture_tool = self.stroke_tool.unwrap_or(self.tools.tool);
                let kind = match gesture_tool {
                    Tool::Pencil => Some(ActionKind::Pencil),
                    Tool::Brush => Some(ActionKind::Brush),
                    Tool::Eraser => Some(ActionKind::Eraser),
                    // Unreachable for a freehand gesture (the frozen tool
                    // is always one of the painting trio).
                    Tool::Eyedropper
                    | Tool::Line
                    | Tool::Shape
                    | Tool::Text
                    | Tool::Select
                    | Tool::Fill => None,
                };
                if let Some(kind) = kind {
                    self.record_active_action(kind, color, None);
                    let label = match gesture_tool {
                        Tool::Pencil => "Pencil stroke",
                        Tool::Brush => "Brush stroke",
                        Tool::Eraser => "Eraser stroke",
                        Tool::Eyedropper
                        | Tool::Line
                        | Tool::Shape
                        | Tool::Text
                        | Tool::Select
                        | Tool::Fill => "Stroke",
                    };
                    self.action_log.push(label);
                }
            }
        }
        self.reset_stroke_state();
    }

    /// The freehand gesture state's ground zero (shared by the release
    /// path, the panning abandon path and the touch-gesture takeover).
    pub(super) fn reset_stroke_state(&mut self) {
        self.stroke_paint = None;
        self.is_stroking = false;
        self.stroke_clip = None;
        self.stroke_smooth = SmoothStroke::new(Pos2::ZERO);
        self.stroke_trail = PencilTrail::default();
        self.stroke_button = None;
        self.stroke_tool = None;
        self.stroke_wet = None;
        self.stroke_painted = false;
    }

    pub(in crate::app) fn handle_stroke(
        &mut self,
        ui: &egui::Ui,
        rect: Rect,
        response: &egui::Response,
        panning: bool,
    ) {
        if panning {
            self.reset_stroke_state();
            return;
        }

        let space = ui.input(|i| i.key_down(Key::Space));
        let (pointer_moves, primary_pressed, secondary_pressed, any_released) = ui.input(|i| {
            (
                pointer_move_positions(&i.events),
                i.pointer.button_pressed(PointerButton::Primary),
                i.pointer.button_pressed(PointerButton::Secondary),
                i.pointer.any_released(),
            )
        });

        if any_released {
            // One completed gesture = one node with the post-stroke canvas
            // as its PNG snapshot (the design concept's tldraw-style mark).
            // Owner request 2026-11-13: EVERY freehand tool records — pencil,
            // brush and eraser alike — on the active layer's tree. The color
            // was captured at stroke start — it is what the gesture painted
            // with. A single-finger tap's release is the only caller (the
            // multi-touch takeover reverts instead of committing — see
            // [`super::touch_takeover`]).
            self.commit_stroke_gesture();
        }

        if !self.is_stroking && response.hovered() && !space {
            let button = if primary_pressed {
                Some(PointerButton::Primary)
            } else if secondary_pressed {
                Some(PointerButton::Secondary)
            } else {
                None
            };
            if let (Some(button), Some(cursor)) = (button, ui.input(|i| i.pointer.latest_pos())) {
                self.stroke_button = Some(button);
                self.is_stroking = true;
                self.stroke_paint = Some(self.stroke_color());
                // One gesture = one tool: frozen here, used by every paint
                // call and by the release's node kind.
                self.stroke_tool = Some(self.tools.tool);
                // THE SIZE MODEL'S DRAW GATE (owner request 2026-12-16):
                // a layer smaller/larger than the canvas fits FIRST — a
                // visually neutral top-left crop/pad recorded as one
                // `resize` node in the LAYER's tree; the gesture's node
                // lands on top of it. Before the clip snapshot and the wet
                // layer, so both read the FITTED buffer.
                self.fit_active_layer_to_canvas();
                // The gesture's clip snapshot (owner request 2026-11-21): an
                // active selection confines the stroke to its region. The
                // selection cannot change mid-stroke (the OPS buttons need
                // the Select tool), so the snapshot stays exact.
                self.stroke_clip = self.selection_clip();
                let pos = self.canvas_pos(rect, cursor);
                self.stroke_smooth = SmoothStroke::new(pos);
                // The press dot's pixel seeds the pencil trail's dedupe so
                // the first piece does not re-blend over the dot.
                self.stroke_trail = PencilTrail::starting_from(pencil_pixel(pos));
                self.paint_segment(pos, pos);
                ui.ctx().request_repaint();
                // The press frame's own coalesced moves are dropped: the
                // stroke starts AT the press point, like the touch dot says.
                return;
            }
        }

        // Drag: feed EVERY coalesced pointer move of the frame — one point
        // per frame (the old `latest_pos`) is what drew long straight runs
        // with sharp corners under a fast mouse.
        if self.is_stroking && !pointer_moves.is_empty() {
            let mut pieces = Vec::new();
            for screen in pointer_moves {
                let pos = self.canvas_pos(rect, screen);
                if let Some(piece) = self.stroke_smooth.push(pos) {
                    pieces.push(piece);
                }
            }
            if !pieces.is_empty() {
                self.paint_smooth_pieces(&pieces, None);
                ui.ctx().request_repaint();
            }
        }
    }
}

/// The gesture's paint color with the alpha stripped: the wet scratch
/// stores COVERAGE at full opacity — the stroke's alpha applies once at
/// composite time ([`crate::tools::StrokeWet::composite_region`]), never per
/// rasterized overlap.
fn full_alpha(color: Color32) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 255)
}

/// The frame's raw pointer stream: every `Event::PointerMoved` in event
/// order. egui coalesces the OS pointer stream per frame — `latest_pos`
/// alone would keep only the last one. Shared with the Select tool's
/// lasso drag ([`crate::app::selection`]).
pub(in crate::app) fn pointer_move_positions(events: &[egui::Event]) -> Vec<Pos2> {
    events
        .iter()
        .filter_map(|event| match event {
            egui::Event::PointerMoved(pos) => Some(*pos),
            _ => None,
        })
        .collect()
}
