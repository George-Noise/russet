//! The row semantics: click selects, double-click renames, right-click
//! opens the action menu.

use super::super::*;
use super::common::{button, collect_texts, layers_pass};

use eframe::egui::{self, PointerButton};

#[test]
fn a_row_click_selects_the_layer() {
    let mut app = App::new_headless();
    app.add_layer(); // active = 2 (Layer 2); display: L2, L1, Background
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let rects = app.layer_row_rects.clone();
    let pos = rects[2].center(); // display row 2 = the bottom layer (Background)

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

    assert_eq!(
        app.layers.active_layer(),
        0,
        "the click selected the bottom layer"
    );
    assert_eq!(app.layers.active_layer_name(), "Background");
}

#[test]
fn a_row_double_click_starts_the_inline_rename() {
    let mut app = App::new_headless();
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let pos = app.layer_row_rects[0].center();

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

    let (index, buffer) = app.layer_rename.clone().expect("the rename editor opened");
    assert_eq!(
        index, 1,
        "display row 0 is Layer 1 (stack index 1, above the Background)"
    );
    assert_eq!(buffer, "Layer 1", "the buffer seeds from the layer's name");
}

#[test]
fn a_row_right_click_opens_the_action_menu() {
    let mut app = App::new_headless();
    app.add_layer(); // two layers
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let pos = app.layer_row_rects[0].center();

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

    for expected in [
        "Rename",
        "Hide layer",
        "Move to Top",
        "Move to Bottom",
        "Delete layer",
    ] {
        assert!(
            texts.iter().any(|t| t.contains(expected)),
            "the menu paints \"{expected}\"; painted texts: {texts:?}"
        );
    }
}
