//! The main-canvas viewport (SPEC §3.4) — the module map: where the
//! canvas sits on screen and how the view moves. The handlers live in
//! the child modules:
//!
//! - [`zoom`] — the discrete Paint.NET-style zoom steps (Ctrl+wheel
//!   toward the cursor), the crisp/smooth sampling family, and the
//!   wheel's notch conversion (F12 variant B) with the per-unit
//!   constants.
//! - [`pan`] — the middle-button / Space+LMB drag pan and the W/A/S/D
//!   key pan with the accelerator combo latch ([`PanKeyLatch`]).
//! - [`touch`] — the multi-touch gesture machine ([`TouchGesture`]):
//!   two-plus fingers pan + pinch-zoom, the session suppression, the
//!   second-finger takeover flag (the revert lives in
//!   `input/touch_takeover.rs`).
//!
//! This parent keeps the geometry glue every module shares:
//! [`App::canvas_rect`] (the physical-pixel-snapped view rect),
//! [`App::canvas_pos`] / [`App::screen_pos`] (the two-way mapping) and
//! [`App::fit_to_window`]. A child module of `app`, so it can touch
//! `App`'s private fields; `app.rs` stays the orchestrator. The owner's
//! 2026-12-15 split round took the grown file apart along its task seams
//! (pure code motion): [`zoom`], [`pan`], [`touch`].

use eframe::egui::{self, Pos2, Rect, Vec2};

use super::App;

mod pan;
mod touch;
mod zoom;

// The test-only free fns the camera test topics import from this parent's
// namespace (they live in the children).
#[cfg(test)]
use pan::{key_pan_dir, pan_suppressed_by_modifiers};
#[cfg(test)]
use touch::fold_touch_ids;
#[cfg(test)]
use zoom::wheel_notches;

pub(super) use pan::PanKeyLatch;
pub(super) use touch::TouchGesture;

impl App {
    pub(super) fn canvas_rect(&self, panel_rect: Rect) -> Rect {
        // Zoom is defined in PHYSICAL screen pixels (100% = 1 texel per
        // physical pixel): compute the rect on the physical pixel grid, snap
        // its top-left to whole physical pixels, feed egui the logical size
        // = physical / ppp.
        let ppp = self.ctx.pixels_per_point();
        let canvas = egui::vec2(self.canvas.width as f32, self.canvas.height as f32);
        let size_phys = canvas * self.zoom;
        let center_phys = panel_rect.center().to_vec2() * ppp;
        let min_phys = (center_phys - size_phys * 0.5 + self.pan * ppp).round();
        Rect::from_min_size((min_phys / ppp).to_pos2(), size_phys / ppp)
    }

    pub(super) fn canvas_pos(&self, rect: Rect, screen: Pos2) -> Pos2 {
        let ppp = self.ctx.pixels_per_point();
        let p = (screen - rect.min) * ppp / self.zoom;
        Pos2::new(p.x, p.y)
    }

    /// Inverse of [`Self::canvas_pos`]: canvas point → logical screen point
    /// (used by the preview overlays of the Line/Shape/Text tools).
    pub(super) fn screen_pos(&self, rect: Rect, canvas: Pos2) -> Pos2 {
        let ppp = self.ctx.pixels_per_point();
        rect.min + canvas.to_vec2() * (self.zoom / ppp)
    }

    pub(super) fn fit_to_window(&mut self) {
        let rect = self.last_panel_rect;
        if rect.width() <= 0.0 || rect.height() <= 0.0 {
            return;
        }
        let ppp = self.ctx.pixels_per_point();
        let sx = rect.width() * ppp / self.canvas.width as f32;
        let sy = rect.height() * ppp / self.canvas.height as f32;
        self.set_zoom(sx.min(sy), None, rect);
        self.pan = Vec2::ZERO;
    }
}

#[cfg(test)]
mod tests;
