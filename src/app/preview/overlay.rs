//! The preview OVERLAY (pure code motion, owner-approved 2026-11-21
//! file-guard split): [`draw_preview_overlay`], the live on-canvas drawing
//! of every in-flight gesture (the straight/curve/Bezier line, the shape,
//! the diameter guides) — painter-only, no canvas writes. Method on [`App`].
//!
//! The LINE gestures' preview is the COMMIT'S OWN RASTERIZER (owner
//! request 2026-12-05): the pending stroke is rasterized into an off-layer
//! scratch (the same path builders, stroke painter, canvas crop and
//! selection clip the commit runs) and uploaded as a texture — the preview
//! cannot differ from the commit, the way the hand-drawn egui stroke used
//! to (the screenshots' oversized start circle, the missing end cap, the
//! miter corners). The vertex/handle markers draw on top as egui shapes:
//! they are UI affordances (the grab targets), not paint.

use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke, pos2};
use std::f32::consts::TAU;

use super::{App, DragKind, Grab, PreviewState, StrokeKind, diameter_guides, diameter_rect};
use crate::tools::{
    BezierAnchor, LineCaps, LineMode, ShapeKind, ShapeOutline, StrokeScratch, bezier_scratch,
    polyline_scratch,
};

/// The gesture pieces a preview frame needs, cloned small so the &mut
/// texture upload below never fights the state borrow.
struct LineSnapshot {
    points: Vec<BezierAnchor>,
    rubber: Option<Pos2>,
    pulling: bool,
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
        let screen_stroke = |width: f32| {
            Stroke::new(
                (width * self.zoom / self.ctx.pixels_per_point()).max(1.0),
                Color32::TRANSPARENT,
            )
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
            // The raster preview (owner request 2026-12-05) — the
            // polyline strokes its point chain plus the rubber anchor;
            // the Bezier strokes its cubic chain (the rubber joins the
            // preview as the plain corner anchor a click would place —
            // EXCEPT while a fresh pull is in flight, when the last
            // anchor's own handles already curve and a straight rubber
            // would show a segment that never commits).
            let mut anchors = line.points.clone();
            if let Some(r) = line.rubber
                && (line.mode == LineMode::Curve || !line.pulling)
            {
                anchors.push(BezierAnchor::plain(r));
            }
            if !anchors.is_empty() {
                let canvas = (self.canvas.width, self.canvas.height);
                let clip = self.selection_clip();
                let scratch = match line.mode {
                    LineMode::Curve | LineMode::Straight => polyline_scratch(
                        &anchors.iter().map(|a| a.pos).collect::<Vec<_>>(),
                        line.width,
                        line.color,
                        line.caps,
                        canvas,
                        clip.as_ref(),
                    ),
                    LineMode::Bezier => bezier_scratch(
                        &anchors,
                        line.width,
                        line.color,
                        line.caps,
                        canvas,
                        clip.as_ref(),
                    ),
                };
                self.paint_stroke_preview(&painter, canvas_rect, scratch);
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
            // TESTING (owner request 2026-11-21): the diameter-circle
            // gesture previews the COMMITTED bounding square — the
            // circle through both raw drag points — not the raw
            // corner-to-corner rect.
            let (a, b) = if d.diameter {
                let rect = diameter_rect(d.start, d.current);
                (to_screen(rect.min), to_screen(rect.max))
            } else {
                (to_screen(d.start), to_screen(d.current))
            };
            let stroke = d
                .outline
                .map(|c| {
                    let mut s = screen_stroke(d.width);
                    s.color = c;
                    s
                })
                .unwrap_or(Stroke::NONE);
            let Some(kind) = (match &self.preview {
                PreviewState::Drag {
                    kind: DragKind::Shape(kind),
                    ..
                } => Some(*kind),
                _ => None,
            }) else {
                return;
            };
            let rect = Rect::from_two_pos(a, b);
            match kind {
                ShapeKind::Rectangle => {
                    if let Some(fill) = d.fill {
                        painter.rect_filled(rect, 0.0, fill);
                    }
                    if stroke.width > 0.0 {
                        // The stroke KIND carries the outline placement
                        // (owner request 2026-11-20): outside = fully beyond
                        // the two points, inside = fully within, centered =
                        // the classic straddle — the same bands the commit's
                        // shifted stroke paths draw.
                        let kind = match d.outline_pos {
                            ShapeOutline::Outside => StrokeKind::Outside,
                            ShapeOutline::Center => StrokeKind::Middle,
                            ShapeOutline::Inside => StrokeKind::Inside,
                        };
                        painter.rect_stroke(rect, 0.0, stroke, kind);
                    }
                }
                ShapeKind::Ellipse => {
                    // egui's EllipseShape strokes OUTSIDE the path, while the
                    // commit (tiny-skia) strokes the oval CENTERED — a closed
                    // PathShape with a plain (Middle-kind) stroke is centered,
                    // matching the commit (owner request 2026-11-10). For the
                    // outline PLACEMENT modes (owner request 2026-11-20) the
                    // commit shifts the stroked oval by half a stroke width
                    // (`tools.rs::outline_stroke_bounds`); egui strokes a path
                    // CENTERED, so the preview shifts the SAMPLED radii by the
                    // same half width and keeps the stroke centered — the band
                    // lands where the commit's does.
                    if rect.width() < 0.5 || rect.height() < 0.5 {
                        return; // degenerate click; commit draws nothing
                    }
                    let center = rect.center();
                    let (rx, ry) = (rect.width() * 0.5, rect.height() * 0.5);
                    let (rx, ry) = match d.outline_pos {
                        ShapeOutline::Center => (rx, ry),
                        ShapeOutline::Outside => (rx + stroke.width * 0.5, ry + stroke.width * 0.5),
                        ShapeOutline::Inside => (
                            (rx - stroke.width * 0.5).max(0.25),
                            (ry - stroke.width * 0.5).max(0.25),
                        ),
                    };
                    // ~3 pt chords keep the polygon smooth at any zoom.
                    let n = ((rx.max(ry) * TAU / 3.0) as usize).clamp(24, 256);
                    let points: Vec<Pos2> = (0..n)
                        .map(|i| {
                            let t = TAU * i as f32 / n as f32;
                            pos2(center.x + rx * t.cos(), center.y + ry * t.sin())
                        })
                        .collect();
                    painter.add(Shape::Path(egui::epaint::PathShape {
                        points,
                        closed: true,
                        fill: d.fill.unwrap_or(Color32::TRANSPARENT),
                        stroke: stroke.into(),
                    }));
                }
            }
            // TESTING (owner request 2026-11-21): while the diameter
            // rule shapes the gesture, the overlay also draws WHAT IS
            // MEASURED — the dashed chord between the two raw drag
            // points and the center dot at the segment's midpoint —
            // on top of the shape (only diameter gestures ever carry
            // the flag, so Line never draws guides).
            if d.diameter {
                let guide_color = d.outline.unwrap_or(d.fill.unwrap_or(Color32::GRAY));
                painter.extend(diameter_guides(
                    to_screen(d.start),
                    to_screen(d.current),
                    guide_color,
                ));
            }
        }
    }

    /// Paints a preview scratch as a texture: the commit's own raster
    /// (owner request 2026-12-05) at the canvas position — the same
    /// canvas→screen mapping the canvas texture itself uses, so the
    /// preview lands exactly where the commit will. `None` (nothing to
    /// draw — e.g. a both-caps-off dot) draws nothing.
    fn paint_stroke_preview(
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
            Color32::WHITE,
        );
    }
}
