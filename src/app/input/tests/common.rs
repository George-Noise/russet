//! Shared helpers of the input test topics: the active-layer alpha
//! reader, the half-selection app with a stroke in flight, the gesture
//! arming helper. `use super::super::*` — the input namespace; the topics
//! are descendants and touch private items directly.

use super::super::*;
use crate::app::App;
use crate::selection::Region;
use eframe::egui::pos2;

/// The alpha of the active layer's pixel (the paste/cut probes read it).
pub(super) fn alpha_at(app: &App, x: u32, y: u32) -> u8 {
    app.layers
        .active()
        .pixmap()
        .pixel(x, y)
        .expect("in bounds")
        .alpha()
}

/// An app with a half-canvas selection and a brush stroke in flight at
/// (20, 20) — the state the press sets up, minus the egui plumbing.
pub(super) fn stroking_app() -> (App, crate::selection::Mask) {
    let mut app = App::new_headless();
    let (w, h) = (app.canvas.width, app.canvas.height);
    app.selection.replace(
        Some(Region::Rect {
            a: pos2(0.0, 0.0),
            b: pos2(20.0, h as f32),
        }),
        w,
        h,
    );
    let mask = app.selection.build_mask(w, h).expect("non-empty selection");
    app.tools.tool = Tool::Brush;
    app.tools.size = 4.0;
    app.tools.primary = Color32::BLACK;
    app.stroke_paint = Some(app.tools.primary);
    app.stroke_trail = PencilTrail::starting_from(pencil_pixel(pos2(20.0, 20.0)));
    (app, mask)
}
