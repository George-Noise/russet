//! The preview OVERLAY (pure code motion, owner-approved 2026-11-21
//! file-guard split): [`draw_preview_overlay`], the live on-canvas drawing
//! of every in-flight gesture (the straight/curve/Bezier line, the shape,
//! the diameter guides) — painter-only, no canvas writes. Method on [`App`].
//!
//! EVERY preview-then-commit gesture's preview is the COMMIT'S OWN
//! RASTERIZER (owner requests 2026-12-05 for the lines, 2026-12-06 for the
//! shapes): the pending paint is rasterized into an off-layer scratch (the
//! same path builders / paint body, canvas crop and selection clip the
//! commit runs) and uploaded as a texture — the preview cannot differ from
//! the commit, and egui's feathered stroke can no longer spike on a tight
//! curvature (the size-100 ellipse's bowtie fans in the owner's
//! screenshots) or drift (the line previews' oversized start circle, the
//! missing end cap, the miter corners). The vertex/handle markers and the
//! diameter guides draw on top as egui shapes: they are UI affordances,
//! not paint.
//!
//! The pending paint's TEXTURES draw with the ACTIVE layer's opacity
//! ([`App::preview_tint`], owner request 2026-12-18): the tint is the
//! composite's own display alpha ([`crate::layers::display_alpha`]), so
//! the in-flight ink shows the same transparency the committed pixels
//! will and the release never changes the look. The affordances stay
//! full-color.

use eframe::egui::{self, Color32, Pos2, Rect, Stroke, pos2};

use super::{App, DragKind, Grab, PreviewState, diameter_guides, diameter_rect};
use crate::tools::{BezierAnchor, LineCaps, LineMode, ShapeOutline, StrokeScratch, shape_scratch};

/// The gesture pieces a preview frame needs, cloned small so the &mut
/// texture upload below never fights the state borrow.
struct LineSnapshot {
    points: Vec<BezierAnchor>,
    rubber: Option<Pos2>,
    pulling: bool,
    grab: Option<Grab>,
    color: Color32,
    width: f32,
    mode: LineMode,
    caps: LineCaps,
}

struct DragSnapshot {
    start: Pos2,
    current: Pos2,
    outline: Option<Color32>,
    fill: Option<Color32>,
    width: f32,
    outline_pos: ShapeOutline,
    diameter: bool,
}

/// The rubber-anchor visibility rule (owner request 2026-12-07): the
/// presumed place of the NEXT node does not paint while an EXISTING node
/// or handle is grabbed — it would sit on the pointer and hide the
/// dragged piece ("он мешает видеть перетаскиваемое"). A fresh Bezier
/// pull keeps the pre-existing suppression (the pulled handles already
/// curve; a straight rubber would show a segment that never commits).
/// Pure — the layers tests pin it.
pub(super) fn rubber_paints(mode: LineMode, pulling: bool, grab: Option<Grab>) -> bool {
    (mode == LineMode::Curve || !pulling)
        && !matches!(
            grab,
            Some(Grab::Vertex(_)) | Some(Grab::HandleOut(_)) | Some(Grab::HandleIn(_))
        )
}

impl App {
    /// The translucent on-canvas preview drawn on top of the canvas texture
    /// while a gesture is pending (never touches the `Pixmap`).
    pub(in crate::app) fn draw_preview_overlay(
        &mut self,
        painter: &egui::Painter,
        canvas_rect: Rect,
    ) {
        // The live preview follows the selection too (owner request
        // 2026-11-21): the commit will never paint outside the selected
        // region, so the overlay must not show paint there either. The
        // raster line preview applies the MASK itself (pixel-exact); this
        // bounds clip stays for the egui-drawn pieces (the shape preview,
        // the lasso's bounding-rect superset).
        let painter = match self.selection.bounds() {
            Some(b) => {
                let min = self.screen_pos(canvas_rect, Pos2::new(b.x as f32, b.y as f32));
                let max = self.screen_pos(
                    canvas_rect,
                    Pos2::new((b.x + b.w as i64) as f32, (b.y + b.h as i64) as f32),
                );
                painter
                    .clone()
                    .with_clip_rect(painter.clip_rect().intersect(Rect::from_two_pos(min, max)))
            }
            None => painter.clone(),
        };
        // The canvas→screen mapping captured WITHOUT self (the &mut texture
        // upload below must not fight an open borrow).
        let screen_scale = self.zoom / self.ctx.pixels_per_point();
        let to_screen = |p: Pos2| canvas_rect.min + p.to_vec2() * screen_scale;

        // The owned snapshots (borrow-free below).
        let line: Option<LineSnapshot> = match &self.preview {
            PreviewState::Polyline {
                points,
                rubber,
                drag,
                color,
                width,
                mode,
                caps,
                ..
            } => Some(LineSnapshot {
                points: points.clone(),
                rubber: *rubber,
                pulling: matches!(drag, Some(Grab::NewPull(_))),
                grab: *drag,
                color: *color,
                width: *width,
                mode: *mode,
                caps: *caps,
            }),
            PreviewState::Drag {
                kind: DragKind::Line,
                start,
                current,
                outline,
                width,
                caps,
                ..
            } => outline.map(|c| LineSnapshot {
                points: vec![BezierAnchor::plain(*start), BezierAnchor::plain(*current)],
                rubber: None,
                pulling: false,
                grab: None,
                // The straight line always carries an outline color (the
                // state's own invariant); no color = no preview.
                color: c,
                width: *width,
                mode: LineMode::Straight,
                caps: *caps,
            }),
            _ => None,
        };
        let drag_shape: Option<DragSnapshot> = match &self.preview {
            PreviewState::Drag {
                kind: DragKind::Shape(_),
                start,
                current,
                outline,
                fill,
                width,
                outline_pos,
                diameter,
                ..
            } => Some(DragSnapshot {
                start: *start,
                current: *current,
                outline: *outline,
                fill: *fill,
                width: *width,
                outline_pos: *outline_pos,
                diameter: *diameter,
            }),
            _ => None,
        };

        if let Some(line) = line {
            // The rubber joins the paint only by the visibility rule (the
            // owner's 2026-12-07 grab suppression + the fresh-pull rule).
            let rubber_paints_pos = line
                .rubber
                .filter(|_| rubber_paints(line.mode, line.pulling, line.grab));
            if !line.points.is_empty() {
                let clip = self.selection_clip();
                // The multi-calque preview (owner request 2026-12-07):
                // the frozen prefix/suffix layers + the live tail — the
                // commit's own painter everywhere, the whole-chain scratch
                // where the split doesn't apply (the layers module owns
                // the fallbacks).
                self.draw_line_preview(
                    &painter,
                    canvas_rect,
                    &line.points,
                    rubber_paints_pos,
                    line.grab,
                    line.color,
                    line.width,
                    line.mode,
                    line.caps,
                    clip,
                );
            } else {
                self.line_layers = None;
            }
            // The grab affordances on top: white anchor dots, and for the
            // Bezier the handle guides with their smaller dots.
            for a in &line.points {
                let at = to_screen(a.pos);
                if line.mode == LineMode::Bezier {
                    for h in [a.handle_in, a.handle_out].into_iter().flatten() {
                        let hs = to_screen(h);
                        painter.line_segment(
                            [at, hs],
                            Stroke::new(1.0, Color32::from_black_alpha(140)),
                        );
                        painter.circle_filled(hs, 2.5, Color32::WHITE);
                        painter.circle_stroke(
                            hs,
                            2.5,
                            Stroke::new(1.0, Color32::from_black_alpha(180)),
                        );
                    }
                }
                painter.circle_filled(at, 3.0, Color32::WHITE);
                painter.circle_stroke(at, 3.0, Stroke::new(1.0, Color32::from_black_alpha(180)));
            }
        } else if let Some(d) = drag_shape {
            let Some(kind) = (match &self.preview {
                PreviewState::Drag {
                    kind: DragKind::Shape(kind),
                    ..
                } => Some(*kind),
                _ => None,
            }) else {
                return;
            };
            // The raster preview (owner request 2026-12-06): the shape's
            // fill and outline through the COMMIT'S OWN RASTERIZER — the
            // egui-drawn bands cannot diverge from the commit, and egui's
            // feathered stroke can no longer spike on a tight curvature
            // (the size-100 ellipse's bowtie fans in the owner's
            // screenshots were the shrunk outline inverting inside the
            // oval). The diameter-circle gesture previews the COMMITTED
            // bounding square (owner request 2026-11-21) — the same two
            // corners the commit rasterizes.
            let (from, to) = if d.diameter {
                let rect = diameter_rect(d.start, d.current);
                (rect.min, rect.max)
            } else {
                (d.start, d.current)
            };
            let canvas = (self.canvas.width, self.canvas.height);
            let clip = self.selection_clip();
            let scratch = shape_scratch(
                kind,
                from,
                to,
                d.width,
                d.outline,
                d.fill,
                d.outline_pos,
                canvas,
                clip.as_ref(),
            );
            self.paint_stroke_preview(&painter, canvas_rect, scratch);
            // TESTING (owner request 2026-11-21): while the diameter
            // rule shapes the gesture, the overlay also draws WHAT IS
            // MEASURED — the dashed chord between the two raw drag
            // points and the center dot at the segment's midpoint —
            // on top of the shape (only diameter gestures ever carry
            // the flag, so Line never draws guides). The guides stay
            // egui: they are measurement aids, not paint.
            if d.diameter {
                let guide_color = d.outline.unwrap_or(d.fill.unwrap_or(Color32::GRAY));
                painter.extend(diameter_guides(
                    to_screen(d.start),
                    to_screen(d.current),
                    guide_color,
                ));
            }
        } else {
            // No line gesture pending: the frozen layers belong to it
            // alone — drop them (a shape drag or idle frame).
            self.line_layers = None;
        }
    }

    /// The tint EVERY preview texture draws with (owner request
    /// 2026-12-18): the ACTIVE layer's opacity scaled into a white
    /// premultiplied tint — [`crate::layers::display_alpha`], the
    /// composite's own display alpha of an opaque pixel — so the in-flight
    /// ink shows the transparency the committed pixels will have and the
    /// release never changes the look. The GPU multiplies all four
    /// premultiplied channels of the texture by the tint, the composite's
    /// own scaling law (the premultiplied invariant survives); opacity 100
    /// keeps the byte-exact former `Color32::WHITE`, 0 hides the pending
    /// paint like the composite hides the layer. Read live every frame:
    /// the gesture commits to whichever layer is active at the release.
    /// `pub(super)`: the multi-calque preview's frozen layers ride the
    /// same tint. The UI affordances (the anchor dots, the handle guides,
    /// the diameter guides) stay full-color — markers, not paint.
    pub(super) fn preview_tint(&self) -> Color32 {
        let a = crate::layers::display_alpha(self.layers.active().opacity());
        Color32::from_rgba_premultiplied(a, a, a, a)
    }

    /// Paints a preview scratch as a texture: the commit's own raster
    /// (owner request 2026-12-05) at the canvas position — the same
    /// canvas→screen mapping the canvas texture itself uses, so the
    /// preview lands exactly where the commit will. `None` (nothing to
    /// draw — e.g. a both-caps-off dot) draws nothing. `pub(super)`: the
    /// multi-calque preview's tail rides the same upload. The tint is the
    /// active layer's opacity ([`App::preview_tint`], owner request
    /// 2026-12-18).
    pub(super) fn paint_stroke_preview(
        &mut self,
        painter: &egui::Painter,
        canvas_rect: Rect,
        scratch: Option<StrokeScratch>,
    ) {
        let Some(s) = scratch else {
            return;
        };
        let image = egui::ColorImage::from_rgba_premultiplied(
            [s.pm.width() as usize, s.pm.height() as usize],
            s.pm.data(),
        );
        self.preview_stroke_tex
            .set(image, self.canvas_texture_options());
        let scale = self.zoom / self.ctx.pixels_per_point();
        let min = canvas_rect.min + Pos2::new(s.x as f32, s.y as f32).to_vec2() * scale;
        let rect = Rect::from_min_size(
            min,
            egui::vec2(s.pm.width() as f32 * scale, s.pm.height() as f32 * scale),
        );
        painter.image(
            self.preview_stroke_tex.id(),
            rect,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            self.preview_tint(),
        );
    }
}
