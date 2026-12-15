//! The window's height resize (owner request 2026-12-15): egui 0.37
//! registers the vertical edge-drag widgets for a vertically-resizable
//! window, the user's first height drag flips the list to FILL the
//! window (the auto-hug stays until then), and the builder brackets the
//! drag with a min height and the half-screen law's ceiling.

use super::super::*;
use super::common::layers_pass;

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
fn the_auto_list_hugs_until_the_user_resizes_the_height() {
    let mut app = App::new_headless();
    app.add_layer(); // two rows — comfortably below any viewport cap
    let ctx = egui::Context::default();
    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let auto_size = egui::AreaState::load(&ctx, layers_window_id())
        .and_then(|state| state.size)
        .expect("the window's area state exists");
    assert!(
        !app.layers_height_user_set,
        "no drag happened yet — the auto-hug is live"
    );

    // The user's height drag (simulated the way the app sees it: the
    // flag the edge-drag detection sets) — the list now FILLS the window,
    // so the window takes its offered (sticky) height instead of hugging.
    app.layers_height_user_set = true;
    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let user_size = egui::AreaState::load(&ctx, layers_window_id())
        .and_then(|state| state.size)
        .expect("the window's area state exists");

    assert!(
        user_size.y > auto_size.y,
        "user mode fills the offered height ({} > {})",
        user_size.y,
        auto_size.y
    );
    assert_eq!(
        user_size.x, auto_size.x,
        "the width never changes — the resize is height-only"
    );
    let screen_h = ctx.content_rect().height();
    assert!(
        user_size.y <= 0.5 * screen_h + 1.0,
        "the builder caps the window at half the screen ({} vs {})",
        user_size.y,
        0.5 * screen_h
    );
}

#[test]
fn the_scroll_cap_follows_the_user_mode() {
    // Auto mode: the designed cap (5.5 rows, never half the screen).
    // User mode: no cap — the list fills the window the user sized (the
    // window itself is builder-capped, so the ½-screen law survives).
    assert_eq!(
        layers_scroll_max_height(false, 1000.0),
        layers_list_max_height(1000.0)
    );
    assert_eq!(
        layers_scroll_max_height(false, 500.0),
        layers_list_max_height(500.0)
    );
    assert_eq!(
        layers_scroll_max_height(true, 1000.0),
        f32::INFINITY,
        "the cap lifts in user mode"
    );
}
