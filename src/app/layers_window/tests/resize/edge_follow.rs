//! The dragged edge follows the pointer (owner bug report 2026-12-15:
//! the window body used to move instead). The headless drag simulations
//! press the egui edge widgets and read the area state back.

use super::super::super::viewport::{HeightDragEdge, layers_window_edge_ids};
use super::super::super::*;
use super::super::common::layers_pass;
use super::{press_and_drag, release, window_rect};

use eframe::egui;

#[test]
fn the_window_registers_its_vertical_resize_edges() {
    let mut app = App::new_headless();
    let ctx = egui::Context::default();

    layers_pass(&ctx, vec![], &mut app);

    // The edge widgets exist only on a vertically-resizable window (the
    // builder's `.resizable([false, true])`) — their presence is the
    // resize affordance the owner asked for; the width stays fixed.
    let (top, bottom) = layers_window_edge_ids();
    assert!(
        ctx.read_response(top).is_some(),
        "the top resize edge is registered"
    );
    assert!(
        ctx.read_response(bottom).is_some(),
        "the bottom resize edge is registered"
    );
}

#[test]
fn the_bottom_edge_follows_the_pointer_when_dragged() {
    let mut app = App::new_headless();
    app.add_layer();
    let ctx = egui::Context::default();
    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let start = window_rect(&ctx);

    // 30 pt: the drag stays inside the headless screen (the window opens
    // near the screen's bottom edge; a longer drag would clamp against
    // the screen — egui's own constrain, and correct behavior).
    let end = press_and_drag(&ctx, &mut app, HeightDragEdge::Bottom, 30.0, 6);
    let dragged = window_rect(&ctx);
    release(&ctx, &mut app, end);
    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let settled = window_rect(&ctx);

    // The dragged edge tracks the pointer: the bottom moved down by the
    // drag, the TOP edge stayed (the owner's "the window starts moving"
    // bug is the top edge flying away). The mid-drag snapshot lags the
    // pointer by at most one step (the frame the pivot applies in); the
    // settled window is exact.
    assert!(
        (dragged.bottom() - (start.bottom() + 30.0)).abs() <= 7.0,
        "while dragging: the bottom edge follows the pointer ({} vs {})",
        dragged.bottom(),
        start.bottom() + 30.0
    );
    assert!(
        (dragged.top() - start.top()).abs() <= 2.0,
        "while dragging: the top edge stays ({} vs {})",
        dragged.top(),
        start.top()
    );
    assert!(
        (settled.bottom() - (start.bottom() + 30.0)).abs() <= 2.0,
        "after release: the bottom edge follows the pointer ({} vs {})",
        settled.bottom(),
        start.bottom() + 30.0
    );
    assert!(
        (settled.top() - start.top()).abs() <= 2.0,
        "after release: the top edge stays ({} vs {})",
        settled.top(),
        start.top()
    );
    assert!(
        settled.height() > start.height(),
        "the window grew ({:.1} > {:.1})",
        settled.height(),
        start.height()
    );
}

#[test]
fn the_top_edge_follows_the_pointer_when_dragged() {
    let mut app = App::new_headless();
    app.add_layer();
    let ctx = egui::Context::default();
    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let start = window_rect(&ctx);

    let end = press_and_drag(&ctx, &mut app, HeightDragEdge::Top, -40.0, 4);
    let dragged = window_rect(&ctx);
    release(&ctx, &mut app, end);
    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let settled = window_rect(&ctx);

    // The top edge tracks the pointer upward; the BOTTOM edge stays. The
    // mid-drag snapshot lags the pointer by at most one step (the frame
    // the pivot applies in); the settled window is exact.
    assert!(
        (dragged.top() - (start.top() - 40.0)).abs() <= 12.0,
        "while dragging: the top edge follows the pointer ({} vs {})",
        dragged.top(),
        start.top() - 40.0
    );
    assert!(
        (dragged.bottom() - start.bottom()).abs() <= 2.0,
        "while dragging: the bottom edge stays ({} vs {})",
        dragged.bottom(),
        start.bottom()
    );
    assert!(
        (settled.top() - (start.top() - 40.0)).abs() <= 2.0,
        "after release: the top edge follows the pointer ({} vs {})",
        settled.top(),
        start.top() - 40.0
    );
    assert!(
        (settled.bottom() - start.bottom()).abs() <= 2.0,
        "after release: the bottom edge stays ({} vs {})",
        settled.bottom(),
        start.bottom()
    );
}

#[test]
fn the_window_grows_past_half_the_screen_when_dragged() {
    let mut app = App::new_headless();
    app.add_layer();
    let ctx = egui::Context::default();
    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let screen_h = ctx.content_rect().height();

    // A long downward drag on the bottom edge: the window must grow well
    // past the former half-screen builder cap (the owner: the window
    // "can't become bigger than some size" — it must size freely; the
    // screen is the only limit).
    let end = press_and_drag(&ctx, &mut app, HeightDragEdge::Bottom, 0.8 * screen_h, 10);
    release(&ctx, &mut app, end);
    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let settled = window_rect(&ctx);

    assert!(
        settled.height() > 0.5 * screen_h,
        "the window grew past the half-screen mark ({:.1} vs {:.1})",
        settled.height(),
        0.5 * screen_h
    );
    // The growth follows the drag even past the mark: ~80% of the screen
    // minus egui's own screen constrain (the dragged bottom clamps into
    // the screen at worst).
    assert!(
        settled.height() >= 0.6 * screen_h,
        "the drag carried the window most of the way ({:.1})",
        settled.height()
    );
}
