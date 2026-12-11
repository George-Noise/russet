//! The left-drag reorder: the headless end-to-end drag through real
//! passes, and the (from, to) request the context menu shares.

use super::super::*;
use super::common::{button, layers_pass, stack_names};

use eframe::egui::{self, PointerButton};

#[test]
fn a_primary_row_drag_reorders_the_stack() {
    let mut app = App::new_headless();
    app.add_layer();
    app.add_layer(); // bottom→top: L1, L2, L3; display top first: L3, L2, L1
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let rects = app.layer_row_rects.clone();
    assert_eq!(rects.len(), 3);
    let from = rects[0].center(); // display row 0 = the TOP layer (L3, stack 2)
    let to = rects[2].center(); // display row 2 = the bottom slot (stack 0)

    layers_pass(
        &ctx,
        vec![button(from, PointerButton::Primary, true)],
        &mut app,
    );
    layers_pass(&ctx, vec![egui::Event::PointerMoved(to)], &mut app);
    layers_pass(
        &ctx,
        vec![button(to, PointerButton::Primary, false)],
        &mut app,
    );

    assert_eq!(
        stack_names(&app),
        vec!["Layer 3", "Layer 1", "Layer 2"],
        "Layer 3 moved to the bottom of the composite"
    );
    assert_eq!(
        app.layers.active_layer(),
        0,
        "the dragged layer stayed active (the index followed)"
    );
    let moved = app
        .action_log
        .items()
        .iter()
        .filter(|e| e.label == "Layer moved")
        .count();
    assert_eq!(moved, 1, "ONE Tool Log row for the whole drag");
}

#[test]
fn the_reorder_request_moves_a_layer_to_the_target_slot() {
    let mut app = App::new_headless();
    app.add_layer();
    app.add_layer(); // bottom→top: L1, L2, L3

    // A context-menu move (no drag session): (from, to) stack indices.
    app.apply_layer_request(LayerRequest {
        reorder: Some((2, 0)),
        ..Default::default()
    });

    assert_eq!(stack_names(&app), vec!["Layer 3", "Layer 1", "Layer 2"]);
    let moved = app
        .action_log
        .items()
        .iter()
        .filter(|e| e.label == "Layer moved")
        .count();
    assert_eq!(moved, 1, "a menu move logs its own row immediately");
}
