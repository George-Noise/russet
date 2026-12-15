//! The live drag's edge autoscroll (owner request 2026-12-15): the pure
//! step rule (top edge scrolls up, bottom down, the middle holds) and the
//! post-pass step bookkeeping (set during a drag at an edge, zeroed
//! otherwise, dead with the session).

use super::super::viewport::drag_scroll_step;
use super::super::*;
use super::common::{button, layers_pass, layers_pass_output};

use eframe::egui::{self, PointerButton};

#[test]
fn the_drag_scroll_step_points_toward_the_nearest_edge() {
    let viewport = egui::Rect::from_min_max(egui::pos2(0.0, 100.0), egui::pos2(240.0, 400.0));
    let margin = AUTO_SCROLL_MARGIN_PT;
    let speed = 4.0;

    // Above the top margin: scroll UP (positive — the content moves down).
    assert_eq!(
        drag_scroll_step(viewport.top() + margin - 1.0, viewport, margin, speed),
        speed
    );
    // Below the bottom margin: scroll DOWN (negative).
    assert_eq!(
        drag_scroll_step(viewport.bottom() - margin + 1.0, viewport, margin, speed),
        -speed
    );
    // The middle: no scroll.
    assert_eq!(
        drag_scroll_step(viewport.center().y, viewport, margin, speed),
        0.0
    );
}

#[test]
fn a_drag_at_the_viewport_edge_sets_the_autoscroll_step() {
    let mut app = App::new_headless();
    app.add_layer();
    app.add_layer();
    let ctx = egui::Context::default();
    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let rects = app.layer_row_rects.clone();
    let viewport = app.layer_list_viewport.expect("the viewport was captured");

    layers_pass(
        &ctx,
        vec![button(rects[0].center(), PointerButton::Primary, true)],
        &mut app,
    );
    // The pointer parked inside the bottom edge margin (the list is short,
    // so the viewport's bottom edge is within reach of the rows).
    let near_bottom = egui::pos2(rects[0].center().x, viewport.bottom() - 4.0);
    layers_pass(&ctx, vec![egui::Event::PointerMoved(near_bottom)], &mut app);

    assert!(
        app.layer_drag_scroll < 0.0,
        "a drag at the bottom edge scrolls down (step {})",
        app.layer_drag_scroll
    );

    // Back in the middle: the step zeroes out.
    layers_pass(
        &ctx,
        vec![egui::Event::PointerMoved(rects[1].center())],
        &mut app,
    );
    assert_eq!(app.layer_drag_scroll, 0.0, "no edge, no scroll");
}

#[test]
fn no_drag_session_carries_no_autoscroll_step() {
    let mut app = App::new_headless();
    let ctx = egui::Context::default();
    for _ in 0..2 {
        layers_pass(&ctx, vec![], &mut app);
    }

    // A stale step from a finished drag must not survive the session.
    app.layer_drag_scroll = 5.0;
    layers_pass(&ctx, vec![], &mut app);

    assert_eq!(app.layer_drag_scroll, 0.0, "the step dies with the drag");
}

#[test]
fn a_live_drag_shows_the_pointer_hand_not_the_grab_ones() {
    // Owner request 2026-12-15: hover keeps the DEFAULT arrow and a live
    // drag shows the POINTER hand (the grab/grabbing hands are out).
    let mut app = App::new_headless();
    app.add_layer();
    let ctx = egui::Context::default();
    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let rects = app.layer_row_rects.clone();

    let output = layers_pass_output(
        &ctx,
        vec![egui::Event::PointerMoved(rects[1].center())],
        &mut app,
    );
    assert_eq!(
        output.platform_output.cursor_icon,
        egui::CursorIcon::Default,
        "hovering a row keeps the default arrow"
    );

    layers_pass(
        &ctx,
        vec![button(rects[1].center(), PointerButton::Primary, true)],
        &mut app,
    );
    let output = layers_pass_output(
        &ctx,
        vec![egui::Event::PointerMoved(rects[0].center())],
        &mut app,
    );
    assert_eq!(
        output.platform_output.cursor_icon,
        egui::CursorIcon::PointingHand,
        "a live drag shows the pointer hand"
    );
}
