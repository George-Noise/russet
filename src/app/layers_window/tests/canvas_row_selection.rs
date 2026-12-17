//! The canvas-size pseudo-row's selection FOLLOW-THROUGH (owner request
//! 2026-12-17): the clicked row highlights like a layer row (the SAME
//! selection fill, EXCLUSIVE — the active layer's row loses it), the MAIN
//! History Tree window's subject follows the selection (the canvas's
//! resize-only tree, "Canvas: W × H", back to the layer graph on a layer
//! click), and undo/redo step the CANVAS tree one resize node at a time —
//! size AND placement follow, no layer's history or buffer ever moves.
//! The click semantics themselves live in [`super::canvas_row_menu`].

use super::super::*;
use super::common::{button, canvas_row_rect, collect_texts, layers_pass, layers_pass_output};
use crate::history_tree::{ResizeAnchor, ResizeFilter, ResizeMode};

use eframe::egui::{self, Color32, PointerButton};

/// One headless pass that shows the Layers window AND the History Tree
/// windows exactly as the frame flow does — the subject-follow checks read
/// the tree window's painted subject label (the private view state is not
/// the test's business).
fn frame_pass_output(
    ctx: &egui::Context,
    events: Vec<egui::Event>,
    app: &mut App,
) -> egui::FullOutput {
    let input = egui::RawInput {
        events,
        ..Default::default()
    };
    let mut output = ctx.run_pass(input, |ctx| {
        app.layers_window(ctx);
        app.tree_windows(ctx);
    });
    output.textures_delta.clear();
    output
}

#[test]
fn the_selection_fill_follows_the_canvas_row_like_a_layer_row() {
    // "Выделяется как слой" (owner request 2026-12-17): the selected
    // strip paints the SAME selection fill the active layer's row paints
    // — and the fill is EXCLUSIVE: while the pseudo-row holds it, the
    // active layer's row loses it (the active layer itself stays).
    let mut app = App::new_headless();
    app.add_layer(); // one active row + one plain row + the pinned row
    let ctx = egui::Context::default();
    // Advancing wall-clock time: the window's fade-in animation completes,
    // so the painted colors carry FULL opacity (a fresh headless context
    // never advances time on its own — the openness stalls mid-fade and
    // every fill arrives alpha-halved).
    for seconds in [0.0, 0.25, 0.5, 2.0] {
        let input = egui::RawInput {
            time: Some(seconds),
            ..Default::default()
        };
        let mut output = ctx.run_pass(input, |ctx| app.layers_window(ctx));
        output.textures_delta.clear();
    }
    let theme = ctx.theme();
    let selection_fill = ctx.style_of(theme).visuals.selection.bg_fill;

    // Before the click: the ACTIVE layer's row paints the fill, the
    // pinned row does not.
    let active_row = app.layer_row_rects[0];
    let output = layers_pass_output(&ctx, vec![], &mut app);
    let (count, where_) = count_selection_fills(&output, selection_fill);
    assert_eq!(count, 1, "one selection fill: the active row");
    assert!(
        where_[0].intersects(active_row),
        "the fill sits on the active layer's row"
    );
    let pseudo = canvas_row_rect(&ctx).expect("the pinned row painted");
    assert!(
        !where_[0].intersects(pseudo),
        "the pinned row is not selected yet"
    );

    // The click moves the fill onto the pseudo-row.
    layers_pass(
        &ctx,
        vec![button(pseudo.center(), PointerButton::Primary, true)],
        &mut app,
    );
    layers_pass(
        &ctx,
        vec![button(pseudo.center(), PointerButton::Primary, false)],
        &mut app,
    );
    let output = layers_pass_output(&ctx, vec![], &mut app);
    let (count, where_) = count_selection_fills(&output, selection_fill);
    assert_eq!(count, 1, "still ONE selection fill — the exclusive move");
    assert!(
        (where_[0].center() - pseudo.center()).length() < 1.0,
        "the fill now sits on the pseudo-row's strip"
    );
    assert!(
        !where_[0].intersects(active_row),
        "the active layer's row lost the fill (the layer itself stayed)"
    );
}

/// Flattens every painted RECT shape whose fill equals `color` out of the
/// pass shapes, as (count, rects).
fn count_selection_fills(output: &egui::FullOutput, color: Color32) -> (usize, Vec<egui::Rect>) {
    let mut rects = Vec::new();
    collect_rect_fills(&output.shapes, color, &mut rects);
    (rects.len(), rects)
}

fn collect_rect_fills(
    shapes: &[egui::epaint::ClippedShape],
    color: Color32,
    out: &mut Vec<egui::Rect>,
) {
    for clipped in shapes {
        collect_shape_fill(&clipped.shape, color, out);
    }
}

fn collect_shape_fill(shape: &egui::Shape, color: Color32, out: &mut Vec<egui::Rect>) {
    match shape {
        egui::Shape::Rect(rect) if rect.fill == color => out.push(rect.rect),
        egui::Shape::Vec(nested) => {
            for shape in nested {
                collect_shape_fill(shape, color, out);
            }
        }
        _ => {}
    }
}

#[test]
fn selecting_the_canvas_row_turns_the_main_tree_window_to_the_canvas() {
    // The MAIN History Tree window follows the Layers window's selection
    // (owner request 2026-12-17): the canvas's resize-only tree (its
    // passive label names "Canvas: W × H") while the pseudo-row holds the
    // selection, the active layer's graph ("Layer: <name>") back after a
    // layer click.
    let mut app = App::new_headless();
    app.add_layer(); // active = 1 = "Layer 2"
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
        frame_pass_output(&ctx, vec![], &mut app);
    }
    let mut texts = Vec::new();
    collect_texts(
        &frame_pass_output(&ctx, vec![], &mut app).shapes,
        &mut texts,
    );
    assert!(
        texts.iter().any(|t| t.contains("Layer: Layer 2")),
        "the main window starts on the active layer; painted texts: {texts:?}"
    );
    assert!(
        !texts.iter().any(|t| t.contains("Canvas: 800 × 600")),
        "the canvas tree is not the subject yet; painted texts: {texts:?}"
    );

    let pseudo = canvas_row_rect(&ctx).expect("the pinned row painted");
    layers_pass(
        &ctx,
        vec![button(pseudo.center(), PointerButton::Primary, true)],
        &mut app,
    );
    layers_pass(
        &ctx,
        vec![button(pseudo.center(), PointerButton::Primary, false)],
        &mut app,
    );
    texts.clear();
    collect_texts(
        &frame_pass_output(&ctx, vec![], &mut app).shapes,
        &mut texts,
    );
    assert!(
        texts.iter().any(|t| t.contains("Canvas: 800 × 600")),
        "the selection moved the main window to the canvas tree; painted texts: {texts:?}"
    );
    assert!(
        !texts.iter().any(|t| t.contains("Layer: Layer 2")),
        "the layer graph is not the subject anymore; painted texts: {texts:?}"
    );

    let row = app.layer_row_rects[1].center();
    layers_pass(
        &ctx,
        vec![button(row, PointerButton::Primary, true)],
        &mut app,
    );
    layers_pass(
        &ctx,
        vec![button(row, PointerButton::Primary, false)],
        &mut app,
    );
    assert!(
        !app.canvas_row_selected,
        "the layer click cleared the pseudo-row's selection"
    );
    texts.clear();
    collect_texts(
        &frame_pass_output(&ctx, vec![], &mut app).shapes,
        &mut texts,
    );
    assert!(
        texts.iter().any(|t| t.contains("Layer: Layer 1")),
        "the layer click handed the main window back (the clicked layer); painted texts: {texts:?}"
    );
}

#[test]
fn undo_redo_step_the_canvas_tree_while_the_canvas_row_is_selected() {
    // The history machinery follows the selection (owner request
    // 2026-12-17): with the pseudo-row selected, undo/redo move the
    // CANVAS tree's head one resize node at a time — size AND placement
    // follow, the active layer's history and buffer never move.
    let mut app = App::new_headless();
    app.add_layer(); // active = 1
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let pseudo = canvas_row_rect(&ctx).expect("the pinned row painted");
    layers_pass(
        &ctx,
        vec![button(pseudo.center(), PointerButton::Primary, true)],
        &mut app,
    );
    layers_pass(
        &ctx,
        vec![button(pseudo.center(), PointerButton::Primary, false)],
        &mut app,
    );
    assert!(app.canvas_row_selected);
    assert!(
        !app.can_undo_now(),
        "the fresh canvas tree has nothing to undo"
    );
    assert!(!app.can_redo_now());

    let layer_nodes_before = app.layers.layer_nodes(1).map(|nodes| nodes.len());
    let layer_size_before = app
        .layers
        .layer(1)
        .map(|l| (l.pixmap().width(), l.pixmap().height()));

    app.apply_resize(
        ResizeMode::Canvas,
        1000,
        800,
        ResizeAnchor::Center,
        ResizeFilter::Bicubic,
    );
    app.apply_resize(
        ResizeMode::Canvas,
        500,
        400,
        ResizeAnchor::Center,
        ResizeFilter::Bicubic,
    );
    assert_eq!(app.layers.canvas_size(), (500, 400));
    assert!(app.can_undo_now(), "two resize nodes below the head");
    assert!(!app.can_redo_now());

    app.undo();
    assert_eq!(app.layers.canvas_size(), (1000, 800), "one node back");
    assert_eq!(
        app.layers.canvas_origin(),
        (-100, -100),
        "the Center anchor's placement followed the head"
    );
    assert!(app.can_redo_now());

    app.undo();
    assert_eq!(app.layers.canvas_size(), (800, 600), "back at the Start");
    assert_eq!(app.layers.canvas_origin(), (0, 0));
    assert!(!app.can_undo_now(), "the Start root again");

    app.redo();
    assert_eq!(app.layers.canvas_size(), (1000, 800), "one node forward");
    assert_eq!(app.layers.canvas_origin(), (-100, -100));

    // The ACTIVE layer (the row click never changed it) kept its own
    // history and its native buffer through every canvas step.
    assert_eq!(app.layers.active_layer(), 1);
    assert_eq!(
        app.layers.layer_nodes(1).map(|nodes| nodes.len()),
        layer_nodes_before,
        "the layer's tree never grew"
    );
    assert_eq!(
        app.layers
            .layer(1)
            .map(|l| (l.pixmap().width(), l.pixmap().height())),
        layer_size_before,
        "the layer's buffer never moved"
    );
}
