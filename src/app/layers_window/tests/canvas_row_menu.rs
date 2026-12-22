//! The canvas-size pseudo-row's INTERACTION semantics (owner request
//! 2026-12-16): the double-click and the context menu's "Resize Canvas…"
//! item both open the SAME "Resize Canvas" dialog the Canvas menu opens,
//! and the menu's "History Tree" item spawns the canvas's personal tree
//! window — no rename, no drag session ever rides the row. Since owner
//! request 2026-12-17 a single left-click SELECTS the row (it never
//! changes the active layer, never drags; a layer click hands the
//! selection back). The selection's DOWNSTREAM effects (the highlight
//! fill, the main tree window's subject, the undo/redo target) live in
//! [`super::canvas_row_selection`]; the geometry and the label in
//! [`super::canvas_row`].

use super::super::*;
use super::common::{button, canvas_row_rect, collect_texts, layers_pass};

use eframe::egui::{self, PointerButton};

#[test]
fn a_canvas_row_double_click_opens_the_resize_canvas_dialog() {
    let mut app = App::new_headless();
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let pos = canvas_row_rect(&ctx)
        .expect("the pinned row painted")
        .center();

    for _ in 0..2 {
        layers_pass(
            &ctx,
            vec![button(pos, PointerButton::Primary, true)],
            &mut app,
        );
        layers_pass(
            &ctx,
            vec![button(pos, PointerButton::Primary, false)],
            &mut app,
        );
    }

    assert!(
        app.show_resize_dialog,
        "the double-click opened the SAME dialog the Canvas menu opens"
    );
    assert!(
        app.layer_rename.is_none(),
        "the pseudo-row never opens a rename editor"
    );
    assert_eq!(
        app.layers.active_layer(),
        1,
        "the pseudo-row never becomes the active layer (the startup active is Layer 1)"
    );
}

#[test]
fn a_canvas_row_right_click_opens_a_resize_and_history_menu() {
    let mut app = App::new_headless();
    app.add_layer(); // three rows, so the layer menus' items would differ
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let pos = canvas_row_rect(&ctx)
        .expect("the pinned row painted")
        .center();

    layers_pass(
        &ctx,
        vec![button(pos, PointerButton::Secondary, true)],
        &mut app,
    );
    layers_pass(
        &ctx,
        vec![button(pos, PointerButton::Secondary, false)],
        &mut app,
    );

    // The popup opens the pass after the click; its first pass is the
    // sizing pass (nothing painted) — read the pass after that.
    let mut texts = Vec::new();
    for _ in 0..2 {
        let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
            app.layers_window(ctx);
        });
        collect_texts(&output.shapes, &mut texts);
        output.textures_delta.clear();
    }

    assert!(
        texts.iter().any(|t| t.contains("Resize Canvas")),
        "the menu paints \"Resize Canvas\"; painted texts: {texts:?}"
    );
    assert!(
        texts.iter().any(|t| t.contains("History Tree")),
        "the menu paints \"History Tree\" (the canvas's personal tree); painted texts: {texts:?}"
    );
    for absent in [
        "Rename",
        "Hide layer",
        "Show layer",
        "Move to Top",
        "Delete layer",
    ] {
        assert!(
            !texts.iter().any(|t| t.contains(absent)),
            "the pseudo-row's menu never offers \"{absent}\"; painted texts: {texts:?}"
        );
    }
}

#[test]
fn a_canvas_row_click_selects_the_row_and_starts_no_drag() {
    let mut app = App::new_headless();
    app.add_layer(); // active = 2
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let rect = canvas_row_rect(&ctx).expect("the pinned row painted");
    let pos = egui::pos2(rect.left() + 10.0, rect.center().y);
    let elsewhere = egui::pos2(rect.center().x, rect.center().y);

    // Press, wander inside the row, release: no drag session.
    layers_pass(
        &ctx,
        vec![button(pos, PointerButton::Primary, true)],
        &mut app,
    );
    layers_pass(&ctx, vec![egui::Event::PointerMoved(elsewhere)], &mut app);
    layers_pass(
        &ctx,
        vec![button(elsewhere, PointerButton::Primary, false)],
        &mut app,
    );

    assert!(app.layer_drag.is_none(), "the pseudo-row is unmovable");
    let moved = app
        .action_log
        .items()
        .iter()
        .filter(|e| e.label == "Layer moved")
        .count();
    assert_eq!(moved, 0, "no reorder ever rode the pseudo-row");

    // A plain click SELECTS the row (owner request 2026-12-17) — but it
    // is not a layer: the paint-active layer stays untouched, so drawing
    // keeps writing the layer that was active before the click.
    layers_pass(
        &ctx,
        vec![button(rect.center(), PointerButton::Primary, true)],
        &mut app,
    );
    layers_pass(
        &ctx,
        vec![button(rect.center(), PointerButton::Primary, false)],
        &mut app,
    );
    assert!(
        app.canvas_row_selected,
        "the click selected the canvas-size pseudo-row"
    );
    assert_eq!(
        app.layers.active_layer(),
        2,
        "the click never changed the active layer"
    );
    assert!(
        app.layer_rename.is_none(),
        "the pseudo-row never opens a rename editor"
    );

    // A layer-row click hands the selection back (the selection is
    // exclusive): the flag clears, the clicked layer becomes active —
    // display row 2 is the BOTTOM layer (Background, stack index 0), not
    // the one that was active.
    let row = app.layer_row_rects[2].center();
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
        "the layer click took the selection back"
    );
    assert_eq!(app.layers.active_layer(), 0, "the layer click selected it");
}
