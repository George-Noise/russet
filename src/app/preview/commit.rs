//! The preview gestures' COMMITS (pure code motion, owner-approved
//! 2026-11-21 file-guard split): the drag commit ([`commit_drag`]) and the
//! polyline commit ([`finish_polyline`]) — the only places a preview
//! gesture writes the canvas (through the tools' rasterizers, so an active
//! selection clips these commits too) and records history. Methods on
//! [`App`]; the input FSM stayed in the parent. A commit that writes NO
//! pixel (owner request 2026-12-05 — a drag fully outside the canvas or
//! fully outside the selection) records no history node and no Tool Log
//! row either (the no-op gesture rule, [`super::super::input`]).

use eframe::egui::{Color32, Pos2};

use super::{App, DragKind, PreviewState, diameter_rect, shape_record_colors};
use crate::history_tree::ActionKind;
use crate::tools::{
    LineCaps, LineMode, ShapeKind, ShapeOutline, rasterize_bezier, rasterize_polyline,
    rasterize_shape,
};

impl App {
    /// Commits a finished drag: straight line, rectangle or ellipse. The
    /// committed pixels land on the ACTIVE layer and the post-commit
    /// buffer becomes the node's PNG snapshot (owner request 2026-11-13).
    #[allow(clippy::too_many_arguments)] // the flat paint list the Drag state carries (same as layers_window.rs)
    pub(super) fn commit_drag(
        &mut self,
        kind: DragKind,
        start: Pos2,
        current: Pos2,
        outline: Option<Color32>,
        fill: Option<Color32>,
        width: f32,
        outline_pos: ShapeOutline,
        diameter: bool,
        caps: LineCaps,
        clip: Option<&crate::selection::Mask>,
    ) {
        // THE SIZE MODEL'S DRAW GATE (owner request 2026-12-16): the
        // rasterizers below write to the active layer's OWN buffer — a
        // layer smaller/larger than the canvas fits FIRST (the visually
        // neutral, node-carrying lazy fit); the commit's node lands on top
        // of the fit's resize node.
        self.fit_active_layer_to_canvas();
        match kind {
            DragKind::Line => {
                let Some(color) = outline else {
                    return;
                };
                // A click without movement draws a dot (round cap — or
                // nothing when both caps are off, the no-op rule).
                let dirty = rasterize_polyline(
                    self.layers.active_mut().pixmap_mut(),
                    &[start, current],
                    width,
                    color,
                    caps,
                    clip,
                );
                // The no-op gesture rule (owner request 2026-12-05): the
                // node and its Tool Log row ride the WRITE — a drag that
                // rasterized nothing records nothing.
                if let Some(dirty) = dirty {
                    self.composite_dirty(dirty.x, dirty.y, dirty.w, dirty.h);
                    self.sync_texture(dirty.x, dirty.y, dirty.w, dirty.h);
                    self.dirty = true;
                    // A press–drag–release on this arm is the Straight mode
                    // by construction (the Curve/Bezier polylines commit
                    // through `finish_polyline`) — the tree row's payload
                    // says so (owner request 2026-12-06).
                    self.record_active_action(ActionKind::Line(LineMode::Straight), color, None);
                    self.action_log.push("Line");
                }
            }
            DragKind::Shape(shape_kind) => {
                let label = match shape_kind {
                    ShapeKind::Rectangle => "Rectangle",
                    ShapeKind::Ellipse => "Ellipse",
                };
                // TESTING (owner request 2026-11-21): a diameter-circle
                // gesture commits the circle's bounding SQUARE (the circle
                // through both raw drag points), not the corner-to-corner
                // rect — the same geometry the overlay previewed.
                let (from, to) = if diameter {
                    let rect = diameter_rect(start, current);
                    (rect.min, rect.max)
                } else {
                    (start, current)
                };
                let dirty = rasterize_shape(
                    self.layers.active_mut().pixmap_mut(),
                    shape_kind,
                    from,
                    to,
                    width,
                    outline,
                    fill,
                    outline_pos,
                    clip,
                );
                // The no-op gesture rule (owner request 2026-12-05): same
                // as the Line arm — the node rides the write.
                if let Some(dirty) = dirty {
                    self.composite_dirty(dirty.x, dirty.y, dirty.w, dirty.h);
                    self.sync_texture(dirty.x, dirty.y, dirty.w, dirty.h);
                    self.dirty = true;
                    let (color, color2) = shape_record_colors(outline, fill, self.tools.primary);
                    self.record_active_action(ActionKind::Shape(shape_kind), color, color2);
                    self.action_log.push(label);
                }
            }
        }
    }

    /// Commits the pending multi-point line (the Curve polyline or the
    /// Bezier) and logs it.
    pub(super) fn finish_polyline(&mut self) {
        let state = std::mem::take(&mut self.preview);
        let PreviewState::Polyline {
            mut points,
            color,
            width,
            mode,
            caps,
            clip,
            ..
        } = state
        else {
            return;
        };
        // Double-click commits after adding a duplicate vertex — drop it
        // (the anchor equality covers the plain double-added corner).
        points.dedup();
        if points.is_empty() {
            return;
        }
        // THE SIZE MODEL'S DRAW GATE (owner request 2026-12-16): the same
        // lazy fit the drag commit applies — the rasterizers write to the
        // active layer's own buffer, so a mismatched layer fits first.
        self.fit_active_layer_to_canvas();
        // The no-op gesture rule (owner request 2026-12-05): the node and
        // its Tool Log row ride the WRITE.
        let (dirty, label) = match mode {
            LineMode::Curve => (
                rasterize_polyline(
                    self.layers.active_mut().pixmap_mut(),
                    &points.iter().map(|a| a.pos).collect::<Vec<_>>(),
                    width,
                    color,
                    caps,
                    clip.as_ref(),
                ),
                "Curve",
            ),
            LineMode::Bezier => (
                rasterize_bezier(
                    self.layers.active_mut().pixmap_mut(),
                    &points,
                    width,
                    color,
                    caps,
                    clip.as_ref(),
                ),
                "Bezier",
            ),
            // Unreachable: the Straight mode never builds a Polyline state.
            LineMode::Straight => (
                rasterize_polyline(
                    self.layers.active_mut().pixmap_mut(),
                    &points.iter().map(|a| a.pos).collect::<Vec<_>>(),
                    width,
                    color,
                    caps,
                    clip.as_ref(),
                ),
                "Line",
            ),
        };
        if let Some(dirty) = dirty {
            self.composite_dirty(dirty.x, dirty.y, dirty.w, dirty.h);
            self.sync_texture(dirty.x, dirty.y, dirty.w, dirty.h);
            self.dirty = true;
            // The payload carries the mode the gesture actually drew with
            // (owner request 2026-12-06) — the Tool Log's word above and
            // the tree row's mark stay the same distinction.
            self.record_active_action(ActionKind::Line(mode), color, None);
            self.action_log.push(label);
        }
    }
}
