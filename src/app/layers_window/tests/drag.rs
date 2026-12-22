//! The left-drag reorder: the headless end-to-end drag through real
//! passes, the (from, to) request the context menu shares, and the
//! paint-only insertion indicator.

use super::super::row_paint::{insertion_indicator_shapes, insertion_line_y};
use super::super::*;
use super::common::{button, layers_pass, layers_pass_output, stack_names};

use eframe::egui::{self, Color32, PointerButton};

#[test]
fn a_primary_row_drag_reorders_the_stack() {
    let mut app = App::new_headless();
    app.add_layer();
    app.add_layer(); // bottom→top: Background, L1, L2, L3; display top first: L3, L2, L1, Background
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let rects = app.layer_row_rects.clone();
    assert_eq!(rects.len(), 4);
    let from = rects[0].center(); // display row 0 = the TOP layer (L3, stack 3)
    let to = rects[3].center(); // display row 3 = the bottom slot (stack 0)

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
        vec!["Layer 3", "Background", "Layer 1", "Layer 2"],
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
    app.add_layer(); // bottom→top: Background, L1, L2, L3

    // A context-menu move (no drag session): (from, to) stack indices —
    // the top layer (L3, stack 3) moves to the bottom slot.
    app.apply_layer_request(LayerRequest {
        reorder: Some((3, 0)),
        ..Default::default()
    });

    assert_eq!(
        stack_names(&app),
        vec!["Layer 3", "Background", "Layer 1", "Layer 2"]
    );
    let moved = app
        .action_log
        .items()
        .iter()
        .filter(|e| e.label == "Layer moved")
        .count();
    assert_eq!(moved, 1, "a menu move logs its own row immediately");
}

#[test]
fn the_insertion_line_marks_the_hovered_rows_top_edge() {
    let top = 200.0;

    assert_eq!(insertion_line_y(top, 0), top, "display row 0: the list top");
    assert_eq!(
        insertion_line_y(top, 2),
        top + 2.0 * ROW_HEIGHT,
        "the row's TOP edge — the boundary the layer lands at"
    );
}

#[test]
fn the_insertion_indicator_is_a_line_with_two_end_caps() {
    let shapes = insertion_indicator_shapes(10.0, 90.0, 50.0, Color32::BLUE);

    assert_eq!(shapes.len(), 3, "the line plus one cap at each end");
    match &shapes[0] {
        egui::Shape::LineSegment { points, stroke } => {
            assert_eq!(points[0], egui::pos2(10.0, 50.0));
            assert_eq!(points[1], egui::pos2(90.0, 50.0));
            assert_eq!(stroke.width, 2.0);
        }
        other => panic!("the first shape is the line segment, got {other:?}"),
    }
}

#[test]
fn a_live_drag_paints_the_insertion_line_at_the_target_rows_top_edge() {
    let mut app = App::new_headless();
    app.add_layer();
    app.add_layer(); // bottom→top: L1, L2, L3; display top first
    let ctx = egui::Context::default();
    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let rects = app.layer_row_rects.clone();
    let from = rects[0].center();
    let to = rects[1].center();

    layers_pass(
        &ctx,
        vec![button(from, PointerButton::Primary, true)],
        &mut app,
    );
    let output = layers_pass_output(&ctx, vec![egui::Event::PointerMoved(to)], &mut app);

    let expected_y = rects[1].top();
    let line = output
        .shapes
        .iter()
        .any(|clipped| shape_has_line_at(&clipped.shape, expected_y));
    assert!(
        line,
        "the insertion line paints at display row 1's top edge ({expected_y})"
    );
}

#[test]
fn no_drag_session_paints_no_insertion_line() {
    let mut app = App::new_headless();
    let ctx = egui::Context::default();
    for _ in 0..2 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let rects = app.layer_row_rects.clone();

    let output = layers_pass_output(
        &ctx,
        vec![egui::Event::PointerMoved(rects[0].center())],
        &mut app,
    );

    let line = output
        .shapes
        .iter()
        .any(|clipped| shape_has_line_at(&clipped.shape, rects[0].top()));
    assert!(!line, "no drag session = no indicator, hover or not");
}

/// Whether `shape` (recursing into nests — the indicator rides a
/// `Shape::Vec`) carries a line segment flat at `y`.
fn shape_has_line_at(shape: &egui::Shape, y: f32) -> bool {
    match shape {
        egui::Shape::LineSegment { points, .. } => {
            (points[0].y - y).abs() < 0.5 && (points[1].y - y).abs() < 0.5
        }
        egui::Shape::Vec(nested) => nested.iter().any(|s| shape_has_line_at(s, y)),
        _ => false,
    }
}

#[test]
fn a_live_drag_also_paints_the_second_line_at_the_dragged_rows_bottom() {
    // The clamp pair (owner request 2026-12-15): the first line marks the
    // hovered row's top edge, the SECOND rides the dragged row's bottom
    // edge — the dragged layer sits between its own two lines.
    let mut app = App::new_headless();
    app.add_layer();
    app.add_layer(); // bottom→top: L1, L2, L3; display top first
    let ctx = egui::Context::default();
    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let rects = app.layer_row_rects.clone();
    let from = rects[0].center();
    let to = rects[1].center();

    layers_pass(
        &ctx,
        vec![button(from, PointerButton::Primary, true)],
        &mut app,
    );
    layers_pass(&ctx, vec![egui::Event::PointerMoved(to)], &mut app);
    // The swap applied at the pass's end — the NEXT pass paints the pair
    // with the dragged layer (L3) sitting at display row 1; its bottom
    // edge is the boundary below it.
    let output = layers_pass_output(&ctx, vec![egui::Event::PointerMoved(to)], &mut app);
    let expected_y = rects[1].bottom();
    let line = output
        .shapes
        .iter()
        .any(|clipped| shape_has_line_at(&clipped.shape, expected_y));
    assert!(
        line,
        "the second insertion line paints at the dragged row's bottom ({expected_y})"
    );
}
