//! The selection's overlay rendering: the marching-ants boundary loops
//! (white underlay + black dashes) for the committed selection and the
//! pending gesture, plus the move drag's and the pending paste's
//! FOREGROUND overlays (the floating pixels visible past the canvas
//! bounds with the ants riding along). Never touches the Pixmap. Pure
//! code motion out of the parent (the 2026-12-15 split round): every
//! line moved verbatim, no behavior change.

use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke};

use super::{App, SelectGesture};

impl App {
    /// The dashed selection overlay (white underlay + black dashes): the
    /// committed selection's boundary loops under EVERY tool, plus the
    /// pending gesture's outline — all clipped to the canvas panel. While
    /// a move drag is live the committed loops are drawn by
    /// [`App::draw_move_overlay`][Self::draw_move_overlay] instead, on the
    /// foreground layer, so they follow the floating pixels past the
    /// canvas bounds. Never touches the Pixmap.
    pub(in crate::app) fn draw_selection_overlay(
        &self,
        painter: &egui::Painter,
        canvas_rect: Rect,
    ) {
        let ppp = self.ctx.pixels_per_point();
        let to_screen = |p: Pos2| self.screen_pos(canvas_rect, p);
        if !matches!(self.select_gesture, SelectGesture::MoveDrag { .. }) {
            // The committed selection's loops — unless a move drag carries
            // them on the foreground overlay.
            for loop_points in self.selection.ants() {
                let screen: Vec<Pos2> = loop_points.iter().map(|p| to_screen(*p)).collect();
                draw_ant_loop(painter, &screen, ppp);
            }
        }
        // The pending region gesture's outline.
        match &self.select_gesture {
            SelectGesture::RectDrag { start, current, .. } => {
                let a = to_screen(*start);
                let b = to_screen(*current);
                let rect = Rect::from_two_pos(a, b);
                draw_ant_loop(
                    painter,
                    &[
                        rect.left_top(),
                        rect.right_top(),
                        rect.right_bottom(),
                        rect.left_bottom(),
                    ],
                    ppp,
                );
            }
            SelectGesture::LassoDrag { points, .. } => {
                let screen: Vec<Pos2> = points.iter().map(|p| to_screen(*p)).collect();
                draw_ant_loop(painter, &screen, ppp);
            }
            _ => {}
        }
    }

    /// The move drag's floating pixels as a SEPARATE element ABOVE
    /// everything (owner redesign 2026-11-20): the dragged part is an
    /// overlay, visible past the canvas bounds until release, and the
    /// canvas texture is not touched while it moves. Painted on
    /// `Order::Foreground` with the whole-screen clip: the floating
    /// texture at the dragged offset plus the selection's dashed loops
    /// riding with it.
    pub(in crate::app) fn draw_move_overlay(&self, canvas_rect: Rect) {
        let SelectGesture::MoveDrag {
            overlay, offset, ..
        } = &self.select_gesture
        else {
            return;
        };
        let painter = egui::Painter::new(
            self.ctx.clone(),
            egui::LayerId::new(
                egui::Order::Foreground,
                // Id::unique hashes deterministically (fixed seeds) — a
                // stable layer id across frames; `Id::new` is deprecated
                // in egui 0.37.
                egui::Id::unique("select_move_overlay"),
            ),
            self.ctx.viewport_rect(),
        );
        let to_screen = |p: Pos2| {
            self.screen_pos(
                canvas_rect,
                Pos2::new(p.x + offset.0 as f32, p.y + offset.1 as f32),
            )
        };
        for loop_points in self.selection.ants() {
            let screen: Vec<Pos2> = loop_points.iter().map(|p| to_screen(*p)).collect();
            draw_ant_loop(&painter, &screen, self.ctx.pixels_per_point());
        }
        let rect = self.move_overlay_rect(canvas_rect);
        painter.image(
            overlay.id(),
            rect,
            Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }

    /// The screen rect the floating pixels are drawn at for the CURRENT
    /// drag offset (a helper so the overlay geometry is unit-testable —
    /// the owner's "visible past the canvas bounds" promise). `Rect::NOTHING`
    /// when no move drag is live.
    pub(super) fn move_overlay_rect(&self, canvas_rect: Rect) -> Rect {
        let SelectGesture::MoveDrag { origin, offset, .. } = &self.select_gesture else {
            return Rect::NOTHING;
        };
        let min = self.screen_pos(
            canvas_rect,
            Pos2::new((origin.x + offset.0) as f32, (origin.y + offset.1) as f32),
        );
        let scale = self.zoom / self.ctx.pixels_per_point();
        Rect::from_min_size(
            min,
            egui::vec2(origin.w as f32 * scale, origin.h as f32 * scale),
        )
    }

    /// The pending paste's floating piece as a SEPARATE element ABOVE
    /// everything (owner request 2026-12-22): the move overlay's contract
    /// applies verbatim — the piece is visible past the canvas bounds
    /// until its commit, and the canvas texture is not touched while it
    /// waits. Painted on `Order::Foreground` with the whole-screen clip:
    /// the floating texture at the pending position plus the piece's
    /// dashed RECT loop (the commit selects this rect — the same ants the
    /// committed selection will show).
    pub(in crate::app) fn draw_paste_overlay(&self, canvas_rect: Rect) {
        let Some(paste) = &self.paste_drag else {
            return;
        };
        let painter = egui::Painter::new(
            self.ctx.clone(),
            egui::LayerId::new(
                egui::Order::Foreground,
                // Id::unique hashes deterministically (fixed seeds) — a
                // stable layer id across frames; `Id::new` is deprecated
                // in egui 0.37.
                egui::Id::unique("paste_overlay"),
            ),
            self.ctx.viewport_rect(),
        );
        let (x, y) = paste.rect_xy();
        let to_screen = |p: Pos2| self.screen_pos(canvas_rect, p);
        let corners = [
            Pos2::new(x as f32, y as f32),
            Pos2::new((x + paste.origin.w as i64) as f32, y as f32),
            Pos2::new(
                (x + paste.origin.w as i64) as f32,
                (y + paste.origin.h as i64) as f32,
            ),
            Pos2::new(x as f32, (y + paste.origin.h as i64) as f32),
        ];
        let screen: Vec<Pos2> = corners.iter().map(|p| to_screen(*p)).collect();
        draw_ant_loop(&painter, &screen, self.ctx.pixels_per_point());
        let rect = self.paste_overlay_rect(canvas_rect);
        painter.image(
            paste.overlay.id(),
            rect,
            Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }

    /// The screen rect the pending paste's piece is drawn at for the
    /// CURRENT offset (the move overlay rect's twin — the same geometry
    /// contract, unit-testable). `Rect::NOTHING` when no pending is live.
    pub(super) fn paste_overlay_rect(&self, canvas_rect: Rect) -> Rect {
        let Some(paste) = &self.paste_drag else {
            return Rect::NOTHING;
        };
        let (x, y) = paste.rect_xy();
        let min = self.screen_pos(canvas_rect, Pos2::new(x as f32, y as f32));
        let scale = self.zoom / self.ctx.pixels_per_point();
        Rect::from_min_size(
            min,
            egui::vec2(paste.origin.w as f32 * scale, paste.origin.h as f32 * scale),
        )
    }
}

/// One dashed ant loop (white underlay + black dashes) over SCREEN points.
/// The dash rhythm lives in SCREEN points — the ants read the same at
/// every zoom. Shared by the canvas-painter overlay and the foreground
/// move overlay.
fn draw_ant_loop(painter: &egui::Painter, points: &[Pos2], ppp: f32) {
    if points.len() < 2 {
        return;
    }
    let white = Stroke::new(1.0, Color32::from_white_alpha(230));
    let black = Stroke::new(1.0, Color32::from_black_alpha(230));
    let (dash, gap) = (4.0 / ppp.max(0.5), 3.0 / ppp.max(0.5));
    painter.add(Shape::closed_line(points.to_vec(), white));
    let mut dashed_path = points.to_vec();
    dashed_path.push(points[0]); // dashed_line is open — close it
    for shape in Shape::dashed_line(&dashed_path, black, dash, gap) {
        painter.add(shape);
    }
}
