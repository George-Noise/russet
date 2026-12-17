//! The History Tree windows' canvas subject (owner request 2026-12-16,
//! the size model): the spawn from the Layers window's canvas-size row,
//! the canvas-subject window's passive label, and the dot-click dispatch —
//! a canvas node jump moves the CANVAS SIZE and recalculates NO layer.
//! The pure graph painter's tests live in the child `paint/tests.rs`.

use super::*;
use crate::app::App;

use eframe::egui;
use eframe::egui::Shape;

/// Flattens every painted text shape (recursing into shape nests).
fn painted_texts(output: &egui::FullOutput) -> Vec<String> {
    fn walk(shape: &Shape, out: &mut Vec<String>) {
        match shape {
            Shape::Text(text) => out.push(text.galley.text().to_string()),
            Shape::Vec(nested) => nested.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &output.shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

#[test]
fn the_canvas_row_item_spawns_a_canvas_subject_window() {
    let mut app = App::new_headless();

    assert_eq!(app.tree_views.len(), 1);
    assert_eq!(app.tree_views[0].subject, TreeSubject::ActiveLayer);

    app.open_canvas_tree_window();
    assert_eq!(app.tree_views.len(), 2);
    assert_eq!(app.tree_views[1].subject, TreeSubject::Canvas);
    assert_eq!(
        app.tree_views[1].pin,
        Some(Pin::End),
        "the window starts at the tree's end"
    );

    app.open_canvas_tree_window();
    assert_eq!(app.tree_views.len(), 3, "one more window per item click");
    assert_eq!(app.tree_views[2].subject, TreeSubject::Canvas);
}

#[test]
fn a_canvas_window_labels_the_canvas_and_its_live_size() {
    let mut app = App::new_headless();
    let ctx = egui::Context::default();
    app.open_canvas_tree_window();

    let mut texts = Vec::new();
    for _ in 0..3 {
        let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
            app.tree_windows(ctx);
        });
        texts = painted_texts(&output);
        output.textures_delta.clear();
    }

    assert!(
        texts.iter().any(|t| t.contains("Canvas: 800 × 600")),
        "a canvas-subject window names the canvas and its live size: {texts:?}"
    );
    assert!(
        texts.iter().any(|t| t.contains("Canvas History Tree")),
        "the canvas window's title distinguishes it: {texts:?}"
    );
    assert_eq!(
        texts.iter().filter(|t| t.starts_with("Layer:")).count(),
        1,
        "only the MAIN window names a layer — the canvas one names the canvas: {texts:?}"
    );
}

#[test]
fn a_canvas_node_jump_moves_the_size_and_touches_no_layer() {
    let mut app = App::new_headless();
    // A stroke so the active layer's tree has a node the jump must NOT
    // move, then two canvas resizes (the dialog's own code path).
    app.layers
        .record_action(
            crate::history_tree::ActionKind::Pencil,
            egui::Color32::BLACK,
            None,
        )
        .expect("encoded");
    app.apply_resize(
        crate::history_tree::ResizeMode::Canvas,
        1000,
        800,
        crate::history_tree::ResizeAnchor::Center,
        crate::history_tree::ResizeFilter::Bicubic,
    );
    app.apply_resize(
        crate::history_tree::ResizeMode::Canvas,
        1200,
        900,
        crate::history_tree::ResizeAnchor::Center,
        crate::history_tree::ResizeFilter::Bicubic,
    );
    let layer_head_before = app.layers.head();
    let layer_nodes_before = app.layers.layer_nodes(0).map(|nodes| nodes.len());

    // The FIRST resize node: the canvas goes back to 1000×800.
    let first_id = app
        .layers
        .canvas_layout()
        .rows
        .iter()
        .find(|row| {
            app.layers
                .canvas_node(row.id)
                .and_then(|node| node.resize)
                .is_some_and(|info| (info.to_w, info.to_h) == (1000, 800))
        })
        .map(|row| row.id)
        .expect("the first canvas resize node");
    app.jump_canvas_node(first_id);

    assert_eq!(app.layers.canvas_size(), (1000, 800));
    assert_eq!(
        (app.canvas.width, app.canvas.height),
        (1000, 800),
        "the display buffer follows the jumped size"
    );
    assert_eq!(
        app.layers.head(),
        layer_head_before,
        "the active layer's tree never moved"
    );
    assert_eq!(
        app.layers.layer_nodes(0).map(|nodes| nodes.len()),
        layer_nodes_before,
        "no layer node was touched by the canvas jump"
    );
    assert_eq!(
        app.layers
            .layer(0)
            .map(|l| (l.pixmap().width(), l.pixmap().height())),
        Some((800, 600)),
        "no layer buffer was resized by the canvas jump"
    );
    assert!(app.dirty);
    assert!(
        app.action_log
            .items()
            .iter()
            .any(|e| e.label.contains("Canvas size 1000×800")),
        "the jump leaves a Tool Log row"
    );
}

#[test]
fn the_canvas_debug_removal_follows_the_size_to_the_new_head() {
    let mut app = App::new_headless();
    app.apply_resize(
        crate::history_tree::ResizeMode::Canvas,
        1000,
        800,
        crate::history_tree::ResizeAnchor::Center,
        crate::history_tree::ResizeFilter::Bicubic,
    );
    assert!(app.layers.canvas_can_remove_last());

    app.remove_canvas_last_action();

    assert_eq!(
        app.layers.canvas_size(),
        (800, 600),
        "the size follows the head"
    );
    assert_eq!((app.canvas.width, app.canvas.height), (800, 600));
    assert!(
        !app.layers.canvas_can_remove_last(),
        "the Start root refuses"
    );
    assert!(
        app.layers
            .layer(0)
            .map(|l| (l.pixmap().width(), l.pixmap().height()))
            == Some((800, 600)),
        "no layer buffer was resized by the removal"
    );
}

#[test]
fn a_canvas_window_rows_read_their_own_kind_words() {
    // Owner request 2026-12-17 fix: a canvas-subject window's row lookups
    // read the CANVAS tree — the former lookup went through the ACTIVE
    // layer's tree, missed every canvas id and degraded every row to the
    // "action" fallback (no "start", no "resize canvas …" summary, no
    // node-aware hover).
    let mut app = App::new_headless();
    let ctx = egui::Context::default();
    app.apply_resize(
        crate::history_tree::ResizeMode::Canvas,
        1000,
        800,
        crate::history_tree::ResizeAnchor::Center,
        crate::history_tree::ResizeFilter::Bicubic,
    );
    app.open_canvas_tree_window();

    let mut texts = Vec::new();
    for _ in 0..3 {
        let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
            app.tree_windows(ctx);
        });
        texts = painted_texts(&output);
        output.textures_delta.clear();
    }

    assert!(
        texts
            .iter()
            .any(|t| t.starts_with("resize canvas 800×600→1000×800")),
        "the resize row reads its kind word + the choices summary: {texts:?}"
    );
    assert!(
        texts.iter().any(|t| t == "start"),
        "the Start root row reads its kind word: {texts:?}"
    );
    assert!(
        !texts.iter().any(|t| t == "action"),
        "the unknown-node fallback never fires for canvas rows: {texts:?}"
    );
}
