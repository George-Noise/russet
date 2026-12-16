//! The list viewport's height behavior around the height resize (owner
//! bug report 2026-12-15): the auto-hug hands over to the user's size on
//! the first height drag, a shrunk window STAYS shrunk (the former
//! unbounded viewport grew the window forever), and the toolbar's height
//! reserve feeds the user-mode viewport cap.

use super::super::super::viewport::{
    HeightDragEdge, layers_list_max_height, layers_scroll_max_height,
};
use super::super::super::*;
use super::super::common::layers_pass;
use super::{press_and_drag, release, window_rect};

use eframe::egui;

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
}

#[test]
fn the_shrunk_window_stays_shrunk() {
    let mut app = App::new_headless();
    // Enough rows that the content is clearly taller than a shrunk
    // window: the former user-mode viewport filled everything and egui's
    // `Resize` grew the window back forever (the owner's re-expansion
    // bug).
    for _ in 0..8 {
        app.add_layer();
    }
    let ctx = egui::Context::default();
    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let auto_height = window_rect(&ctx).height();

    // Shrink hard: drag the bottom edge up far below the content height.
    let total = -(auto_height - LAYERS_MIN_HEIGHT);
    let end = press_and_drag(&ctx, &mut app, HeightDragEdge::Bottom, total, 8);
    release(&ctx, &mut app, end);
    let shrunk = window_rect(&ctx).height();

    // Ten quiet frames: the size must hold — no frame may grow it.
    let mut heights = Vec::new();
    for _ in 0..10 {
        layers_pass(&ctx, vec![], &mut app);
        heights.push(window_rect(&ctx).height());
    }
    for (i, h) in heights.iter().enumerate() {
        assert!(
            (h - shrunk).abs() <= 1.0,
            "frame {i} re-expanded the window ({h:.1} vs the shrunk {shrunk:.1})"
        );
    }
    assert!(
        shrunk < auto_height,
        "the drag shrank the window ({shrunk:.1} < {auto_height:.1})"
    );
}

#[test]
fn the_scroll_cap_follows_the_user_mode() {
    // Auto mode: the designed cap (5.5 rows, never half the screen).
    // User mode: the offered height minus the toolbar's reserve — the
    // list fills the window the user sized and the toolbar's room is
    // never eaten (an unbounded viewport grew the window forever).
    assert_eq!(
        layers_scroll_max_height(false, 1000.0, 800.0, 40.0),
        layers_list_max_height(1000.0)
    );
    assert_eq!(
        layers_scroll_max_height(false, 500.0, 800.0, 40.0),
        layers_list_max_height(500.0)
    );
    assert_eq!(
        layers_scroll_max_height(true, 1000.0, 800.0, 40.0),
        760.0,
        "user mode = offered minus the toolbar's reserve"
    );
    assert_eq!(
        layers_scroll_max_height(true, 1000.0, 30.0, 40.0),
        0.0,
        "a pathological tiny window never asks for a negative viewport"
    );
}

#[test]
fn the_below_scroll_reserve_is_measured_each_frame() {
    let mut app = App::new_headless();
    let ctx = egui::Context::default();
    layers_pass(&ctx, vec![], &mut app);

    // The below-scroll block (the pinned canvas row + the toolbar) draws
    // on the first frame, so the reserve is known before the user's first
    // height drag (the fallback never matters in practice).
    let reserve = app
        .layer_below_scroll_reserve
        .expect("the below-scroll reserve is recorded");
    assert!(
        reserve > 0.0 && reserve < 140.0,
        "the reserve is a sane canvas-row + toolbar footprint ({reserve})"
    );
    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    assert_eq!(
        app.layer_below_scroll_reserve,
        Some(reserve),
        "the below-scroll footprint is stable across frames"
    );
}
