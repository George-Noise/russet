//! The window's height resize (owner request 2026-12-15, the follow-up
//! bug report the same day), split by topic (AGENTS.md "Tests" rule 7 —
//! the file grew past ~300 lines): [`edge_follow`] the dragged-edge
//! follows-the-pointer behavior, [`viewport`] the auto-hug handover, the
//! shrink persistence and the toolbar's height reserve.

mod edge_follow;
mod viewport;

use super::super::viewport::HeightDragEdge; // the layers_window namespace (App, the helpers)
use super::super::*;
use super::common::{button, layers_pass};

use eframe::egui;

/// The window's drawn rect from the area state (position + size).
pub(super) fn window_rect(ctx: &egui::Context) -> egui::Rect {
    egui::AreaState::load(ctx, layers_window_id())
        .map(|state| state.rect())
        .expect("the window's area state exists")
}

/// Presses one vertical edge of the window and moves the pointer in
/// `steps` frames by `total` points (positive = down), keeping the button
/// down. Returns the press position.
pub(super) fn press_and_drag(
    ctx: &egui::Context,
    app: &mut App,
    edge: HeightDragEdge,
    total: f32,
    steps: usize,
) -> egui::Pos2 {
    let rect = window_rect(ctx);
    let x = rect.center().x;
    let press_y = match edge {
        HeightDragEdge::Top => rect.top() + 2.0,
        HeightDragEdge::Bottom => rect.bottom() - 2.0,
    };
    layers_pass(
        ctx,
        vec![button(
            egui::pos2(x, press_y),
            egui::PointerButton::Primary,
            true,
        )],
        app,
    );
    for step in 1..=steps {
        let y = press_y + total * (step as f32 / steps as f32);
        layers_pass(ctx, vec![egui::Event::PointerMoved(egui::pos2(x, y))], app);
    }
    egui::pos2(x, press_y + total)
}

/// Releases the pointer at the end position of [`press_and_drag`].
pub(super) fn release(ctx: &egui::Context, app: &mut App, end: egui::Pos2) {
    layers_pass(
        ctx,
        vec![button(end, egui::PointerButton::Primary, false)],
        app,
    );
}
