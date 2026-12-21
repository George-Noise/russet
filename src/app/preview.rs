//! Interaction and overlay preview for the "preview-then-commit" tools
//! (owner request 2026-11-10): the Line tool (straight drag / curve
//! polyline / Bezier anchors) and the Shape tool (rectangle / ellipse
//! drag). The layers' pixmaps and the history never see the pending
//! paint — the commit stays the single writer of layer pixels — and a
//! cancelled preview leaves no trace and no history snapshot behind. The
//! pending paint's DISPLAY goes through the wet integration
//! ([`wet`], 2026-12-21 — the F27 payment): the display buffer
//! recomposites over the ink's region with the active layer's pixels
//! substituted by the wet view, so the preview shows the committed bytes
//! at any layer opacity. A child module of `app`, so it can touch `App`'s
//! private fields; `app.rs` stays the orchestrator. The PURE Shape color
//! rules (which wells a gesture uses, what the commit records) live in
//! the child [`colors`]. Holding `Shift` during a Shape drag constrains
//! it to a proportional square/circle (Paint.NET-style — owner request
//! 2026-11-16), live, through the pure [`proportional_current`]; the
//! TESTING diameter-circle rule (owner request 2026-11-21) replaces that
//! for the Ellipse kind through the pure [`diameter_rect`].
//!
//! The multi-point gestures' VERTEX EDITING (owner request 2026-12-05):
//! while a polyline or a Bezier line is pending — before anything lands
//! on the canvas — a press NEAR an already-placed anchor (or one of the
//! Bezier's handles) grabs that piece instead of adding a point, and the
//! drag moves it live; the pure [`grab_at`] decides what a press grabs.

mod colors;
mod commit;
mod geometry;
mod layers;
mod overlay;
mod wet;

pub(super) use layers::LineLayers;
pub(in crate::app) use wet::WetPreview;

use geometry::{diameter_guides, diameter_rect, proportional_current};

use colors::{shape_gesture_wells, shape_record_colors};

use crate::tools::{BezierAnchor, LineCaps, LineMode, ShapeKind, ShapeOutline, Tool};
use eframe::egui::{self, Color32, Key, PointerButton, Pos2, Rect};

use super::App;

/// Pending gesture of the preview tools. Coordinates are canvas points.
#[derive(Default)]
pub(super) enum PreviewState {
    #[default]
    None,
    /// A straight line or a shape dragged from `start` to `current`.
    /// A shape stores the colors it will commit with: `outline` is the
    /// primary-well stroke color, `fill` the secondary-well fill color;
    /// `None` = the paint radio (owner request 2026-11-20) leaves that
    /// well out. A straight line always has `outline` set and `fill = None`.
    /// `outline_pos` carries the outline placement the shape commits with
    /// (owner request 2026-11-20; lines never outline, so they store the
    /// default) — stored like the colors, so a mid-drag panel switch
    /// cannot change what the release commits. `diameter` carries the
    /// TESTING diameter-circle rule (owner request 2026-11-21) the same
    /// way, refreshed live every frame like `current`: when set, the two
    /// raw drag points are the committed circle's diameter endpoints, so
    /// both the overlay and the commit draw the circle's bounding square
    /// ([`diameter_rect`]) instead of the corner-to-corner rect. `caps`
    /// snapshots the per-END cap choice at drag start (owner request
    /// 2026-12-05; shapes have no open ends and ignore it).
    Drag {
        kind: DragKind,
        start: Pos2,
        current: Pos2,
        outline: Option<Color32>,
        fill: Option<Color32>,
        width: f32,
        outline_pos: ShapeOutline,
        diameter: bool,
        caps: LineCaps,
        /// The selection mask snapshot at drag start (owner request
        /// 2026-11-21): the commit transfers only masked pixels — the
        /// selection confines every painting tool. The selection cannot
        /// change mid-drag (the pointer is busy), so the snapshot stays
        /// exact.
        clip: Option<crate::selection::Mask>,
    },
    /// A multi-point line gesture — the Curve polyline and the Bezier
    /// (owner request 2026-12-05): `points` are the placed anchors, the
    /// rubber follows the pointer, and `drag` is the vertex/handle grab
    /// in flight ([`grab_at`]) — a press near a placed piece edits it
    /// instead of adding a point. `mode` is remembered so that switching
    /// the Line mode mid-gesture cancels it; `caps` snapshot at gesture
    /// start (the panel cannot change what the commit draws mid-gesture).
    Polyline {
        points: Vec<BezierAnchor>,
        rubber: Option<Pos2>,
        drag: Option<Grab>,
        color: Color32,
        width: f32,
        mode: LineMode,
        caps: LineCaps,
        /// The selection mask snapshot at gesture start (owner request
        /// 2026-11-21): the commit transfers only masked pixels.
        clip: Option<crate::selection::Mask>,
    },
}

impl PreviewState {
    /// A preview gesture is pending (a drag or a polyline is live): the
    /// side-button undo/redo guard ([`super::mouse_side`]) swallows its
    /// presses so a mid-drag undo cannot corrupt the pending commit.
    pub(super) fn is_active(&self) -> bool {
        !matches!(self, PreviewState::None)
    }
}

/// What a [`PreviewState::Drag`] is drawing.
#[derive(Clone, Copy)]
pub(super) enum DragKind {
    Line,
    Shape(ShapeKind),
}

/// The piece a multi-point gesture's press grabs for editing (owner
/// request 2026-12-05): the anchor itself, or one of the Bezier's two
/// control handles. The release ends the grab.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Grab {
    /// The anchor moves; its handles translate with it.
    Vertex(usize),
    /// The anchor's outgoing handle follows the pointer (the leaving
    /// segment's tangent re-steers).
    HandleOut(usize),
    /// The anchor's incoming handle follows the pointer (the arriving
    /// segment's tangent re-steers).
    HandleIn(usize),
    /// A FRESH anchor's handle pull (the pen-tool press–drag): the
    /// outgoing handle follows the pointer and the incoming one mirrors
    /// it until the release; a pull that never leaves a half-pixel
    /// radius leaves the anchor plain (a corner).
    NewPull(usize),
}

/// What a press at `pos` (canvas coordinates) grabs: the nearest HANDLE
/// first (they hang off the curve on thin guides), then the nearest
/// ANCHOR — anything within `radius`. `None` = nothing under the press;
/// the press adds a point instead. Pure — the editing tests share it.
pub(super) fn grab_at(points: &[BezierAnchor], pos: Pos2, radius: f32) -> Option<Grab> {
    let r2 = radius * radius;
    let mut handle: Option<(f32, Grab)> = None;
    for (i, a) in points.iter().enumerate() {
        for (h, grab) in [
            (a.handle_out, Grab::HandleOut(i)),
            (a.handle_in, Grab::HandleIn(i)),
        ] {
            if let Some(h) = h {
                let d2 = (h - pos).length_sq();
                if d2 <= r2 && handle.as_ref().is_none_or(|(best, _)| d2 < *best) {
                    handle = Some((d2, grab));
                }
            }
        }
    }
    if let Some((_, grab)) = handle {
        return Some(grab);
    }
    let mut vertex: Option<(f32, usize)> = None;
    for (i, a) in points.iter().enumerate() {
        let d2 = (a.pos - pos).length_sq();
        if d2 <= r2 && vertex.as_ref().is_none_or(|(best, _)| d2 < *best) {
            vertex = Some((d2, i));
        }
    }
    vertex.map(|(_, i)| Grab::Vertex(i))
}

impl App {
    /// Press/drag/release and click handling for the Line and Shape tools.
    pub(super) fn handle_preview_input(
        &mut self,
        ui: &egui::Ui,
        rect: Rect,
        response: &egui::Response,
        panning: bool,
    ) {
        self.cancel_stale_preview();

        let (cursor, primary_pressed, secondary_pressed, primary_double, any_released) =
            ui.input(|i| {
                (
                    i.pointer.latest_pos(),
                    i.pointer.button_pressed(PointerButton::Primary),
                    i.pointer.button_pressed(PointerButton::Secondary),
                    i.pointer.button_double_clicked(PointerButton::Primary),
                    i.pointer.any_released(),
                )
            });
        let (escape, enter, backspace, shift) = ui.input(|i| {
            (
                i.key_pressed(Key::Escape),
                i.key_pressed(Key::Enter),
                i.key_pressed(Key::Backspace),
                i.modifiers.shift,
            )
        });
        let pos = cursor.map(|c| self.canvas_pos(rect, c));

        // Global finish/cancel keys work while a multi-point line is
        // pending, even when the pointer left the canvas.
        if let PreviewState::Polyline { .. } = self.preview {
            if escape {
                self.preview = PreviewState::None;
                self.wet_clear();
                return;
            }
            if enter || primary_double || secondary_pressed {
                self.finish_polyline();
                return;
            }
        }

        match self.preview {
            PreviewState::None => {
                if panning || !response.hovered() {
                    return;
                }
                let button = if primary_pressed {
                    Some(PointerButton::Primary)
                } else if secondary_pressed {
                    Some(PointerButton::Secondary)
                } else {
                    None
                };
                let Some((button, _)) = button.zip(cursor) else {
                    return;
                };
                let Some(pos) = pos else {
                    return;
                };
                let width = self.tools.size;
                match self.tools.tool {
                    Tool::Line => {
                        let color = if button == PointerButton::Primary {
                            self.tools.primary
                        } else {
                            self.tools.secondary
                        };
                        match self.tools.line_mode {
                            LineMode::Straight => {
                                self.preview = PreviewState::Drag {
                                    kind: DragKind::Line,
                                    start: pos,
                                    current: pos,
                                    outline: Some(color),
                                    fill: None,
                                    width,
                                    outline_pos: ShapeOutline::Center,
                                    diameter: false,
                                    caps: self.tools.line_caps,
                                    clip: self.selection_clip(),
                                };
                                // Blocks Space-pan while the drag is in
                                // progress, same as a freehand stroke.
                                self.is_stroking = true;
                            }
                            LineMode::Curve => {
                                self.preview = PreviewState::Polyline {
                                    points: vec![BezierAnchor::plain(pos)],
                                    rubber: Some(pos),
                                    drag: None,
                                    color,
                                    width,
                                    mode: LineMode::Curve,
                                    caps: self.tools.line_caps,
                                    clip: self.selection_clip(),
                                };
                            }
                            LineMode::Bezier => {
                                // The pen-tool press–drag: the anchor lands
                                // at the press and the drag pulls its
                                // symmetric handle pair out ([`Grab::NewPull`]
                                // — a click without movement stays a plain
                                // corner anchor).
                                self.preview = PreviewState::Polyline {
                                    points: vec![BezierAnchor::plain(pos)],
                                    rubber: Some(pos),
                                    drag: Some(Grab::NewPull(0)),
                                    color,
                                    width,
                                    mode: LineMode::Bezier,
                                    caps: self.tools.line_caps,
                                    clip: self.selection_clip(),
                                };
                            }
                        }
                    }
                    Tool::Shape => {
                        // Primary paints the outline, secondary the fill
                        // (owner request 2026-11-10); a RIGHT-button gesture
                        // uses the two wells INVERTED without swapping them
                        // (owner request 2026-11-15). Exactly one paint is
                        // ever active (the panel's radio), so a color always
                        // reaches the gesture — the pure
                        // [`shape_gesture_wells`].
                        let paint = self.tools.shape_paint;
                        let (outline, fill) = shape_gesture_wells(
                            button,
                            paint.outlines(),
                            paint.fills(),
                            self.tools.primary,
                            self.tools.secondary,
                        );
                        self.preview = PreviewState::Drag {
                            kind: DragKind::Shape(self.tools.shape_kind),
                            start: pos,
                            current: pos,
                            outline,
                            fill,
                            width,
                            outline_pos: self.tools.shape_outline,
                            diameter: false,
                            caps: self.tools.line_caps,
                            clip: self.selection_clip(),
                        };
                        self.is_stroking = true;
                    }
                    _ => {}
                }
            }
            PreviewState::Drag { .. } => {
                if escape {
                    // Esc cancels an in-progress drag (like Paint.NET's
                    // shape tools); nothing was committed, so no snapshot.
                    self.preview = PreviewState::None;
                    self.is_stroking = false;
                    self.wet_clear();
                    return;
                }
                if let Some(pos) = pos
                    && let PreviewState::Drag {
                        kind,
                        start,
                        current,
                        diameter,
                        ..
                    } = &mut self.preview
                {
                    // Shift held mid-drag: a Shape grows proportionally
                    // (square/circle), live — the free pointer point is
                    // pulled onto the dominant-axis square each frame. The
                    // constrained point is STORED, so both the overlay
                    // preview and the commit rasterize the same geometry.
                    // TESTING (owner request 2026-11-21): with the Ellipse
                    // kind and the panel's diameter-circle checkbox on, the
                    // Shift rule is the DIAMETER circle instead — `current`
                    // stays the raw pointer position (both drag points are
                    // the circle's diameter endpoints) and the flag marks
                    // the geometry the overlay and the commit must convert.
                    // The flag is refreshed live like the point, so the
                    // release commits exactly what the preview showed.
                    let diameter_now = shift
                        && matches!(kind, DragKind::Shape(ShapeKind::Ellipse))
                        && self.tools.shape_diameter_circle;
                    *current = if shift && matches!(kind, DragKind::Shape(_)) && !diameter_now {
                        proportional_current(*start, pos)
                    } else {
                        pos
                    };
                    *diameter = diameter_now;
                }
                if any_released {
                    let state = std::mem::take(&mut self.preview);
                    if let PreviewState::Drag {
                        kind,
                        start,
                        current,
                        outline,
                        fill,
                        width,
                        outline_pos,
                        diameter,
                        caps,
                        clip,
                    } = state
                    {
                        self.commit_drag(
                            kind,
                            start,
                            current,
                            outline,
                            fill,
                            width,
                            outline_pos,
                            diameter,
                            caps,
                            clip.as_ref(),
                        );
                    }
                    self.is_stroking = false;
                }
            }
            PreviewState::Polyline { .. } => {
                if panning {
                    return; // a Space/middle drag pans; clicks are ignored
                }
                // The release ends a grab: the grabbed piece keeps its
                // moved position, and a fresh Bezier anchor whose pull
                // never left a half-pixel radius keeps NO handles (a plain
                // corner — the click-without-drag case).
                if any_released
                    && let PreviewState::Polyline { points, drag, .. } = &mut self.preview
                {
                    if let Some(Grab::NewPull(i)) = *drag
                        && let Some(a) = points.get_mut(i)
                        && let Some(out) = a.handle_out
                        && (out - a.pos).length_sq() < 0.25
                    {
                        a.handle_out = None;
                        a.handle_in = None;
                    }
                    *drag = None;
                }
                // A press GRABS a nearby piece (vertex editing) or places a
                // new anchor: the polyline adds a plain vertex; the Bezier
                // adds one AND starts the fresh pull.
                let grab_radius = self.grab_radius();
                if primary_pressed
                    && let Some(pos) = pos
                    && let PreviewState::Polyline {
                        points, drag, mode, ..
                    } = &mut self.preview
                {
                    if let Some(grab) = grab_at(points, pos, grab_radius) {
                        *drag = Some(grab);
                    } else {
                        points.push(BezierAnchor::plain(pos));
                        if *mode == LineMode::Bezier {
                            *drag = Some(Grab::NewPull(points.len() - 1));
                        }
                    }
                }
                // The pointer's frame update: the rubber follows it, and an
                // in-flight grab moves its piece (the vertex translation
                // carries its handles along; the fresh pull mirrors the
                // handles around the anchor).
                if let Some(pos) = pos
                    && let PreviewState::Polyline {
                        points,
                        rubber,
                        drag,
                        ..
                    } = &mut self.preview
                {
                    *rubber = Some(pos);
                    if let Some(grab) = *drag {
                        let idx = match grab {
                            Grab::Vertex(i) | Grab::NewPull(i) => i,
                            Grab::HandleOut(i) | Grab::HandleIn(i) => i,
                        };
                        if let Some(a) = points.get_mut(idx) {
                            match grab {
                                Grab::Vertex(_) => {
                                    let delta = pos - a.pos;
                                    if let Some(h) = a.handle_in {
                                        a.handle_in = Some(h + delta);
                                    }
                                    if let Some(h) = a.handle_out {
                                        a.handle_out = Some(h + delta);
                                    }
                                    a.pos = pos;
                                }
                                Grab::HandleOut(_) => a.handle_out = Some(pos),
                                Grab::HandleIn(_) => a.handle_in = Some(pos),
                                Grab::NewPull(_) => {
                                    let d = pos - a.pos;
                                    if d.length_sq() >= 0.25 {
                                        a.handle_out = Some(a.pos + d);
                                        a.handle_in = Some(a.pos - d);
                                    }
                                }
                            }
                        }
                    }
                }
                if backspace && let PreviewState::Polyline { points, .. } = &mut self.preview {
                    points.pop();
                    if points.is_empty() {
                        self.preview = PreviewState::None;
                        self.wet_clear();
                    }
                }
            }
        }
    }

    /// The grab radius of the vertex editing, in CANVAS units: 8 pt on
    /// screen, scaled by the view (a zoomed-out canvas grabs with a wider
    /// canvas radius, a zoomed-in one with a narrower — the same finger
    /// target at every zoom).
    fn grab_radius(&self) -> f32 {
        8.0 * self.ctx.pixels_per_point() / self.zoom.max(1e-3)
    }

    /// Drops pending previews that no longer match the active tool or the
    /// Line mode (e.g. the tool was switched mid-gesture).
    fn cancel_stale_preview(&mut self) {
        match self.preview {
            PreviewState::Drag { kind, .. } => {
                let stale = match kind {
                    DragKind::Line => self.tools.tool != Tool::Line,
                    DragKind::Shape(_) => self.tools.tool != Tool::Shape,
                };
                if stale {
                    self.preview = PreviewState::None;
                    self.is_stroking = false;
                    self.wet_clear();
                }
            }
            PreviewState::Polyline { mode, .. } => {
                if self.tools.tool != Tool::Line || self.tools.line_mode != mode {
                    self.preview = PreviewState::None;
                    self.wet_clear();
                }
            }
            PreviewState::None => {}
        }
    }

    /// Cancels any pending preview gesture (tool switch, canvas reset…).
    pub(super) fn cancel_preview(&mut self) {
        self.preview = PreviewState::None;
        self.is_stroking = false;
        self.wet_clear();
    }
}

#[cfg(test)]
mod tests;
