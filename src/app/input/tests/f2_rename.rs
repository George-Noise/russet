//! The F2 rename hotkey (SPEC 3.9) over the Layers window's active layer.

use super::super::*;
use crate::app::App;

#[test]
fn f2_opens_the_rename_editor_for_the_active_layer() {
    // Owner request 2026-12-14: F2 renames the ACTIVE layer — the inline
    // editor seeds from the layer's name, like the row's double-click.
    let mut app = App::new_headless();
    app.layers.add_layer(800, 600); // the model switches active to it ("Layer 2")
    let ctx = egui::Context::default();

    let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
        ctx.input_mut(|i| {
            i.events.push(egui::Event::Key {
                key: egui::Key::F2,
                physical_key: Some(egui::Key::F2),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
        });
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();

    let (index, buffer) = app.layer_rename.clone().expect("the editor opened");
    assert_eq!(
        index, 2,
        "the ACTIVE layer's index (Background + Layer 1 start, the add switched to Layer 2)"
    );
    assert_eq!(buffer, "Layer 2", "the buffer seeds from the layer's name");
}

#[test]
fn f2_is_a_no_op_without_the_layers_window() {
    // The editor lives in the Layers window's rows — with the window
    // closed (or a drag session live) the key is consumed but does
    // nothing.
    let mut app = App::new_headless();
    app.layers_window_open = false;
    let ctx = egui::Context::default();

    let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
        ctx.input_mut(|i| {
            i.events.push(egui::Event::Key {
                key: egui::Key::F2,
                physical_key: Some(egui::Key::F2),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
        });
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();

    assert!(app.layer_rename.is_none(), "no window, no editor");

    // A live drag session keeps it out too: the drag starts through the
    // window's own pass (a left-button press on a row).
    app.layers_window_open = true;
    // Three warm-up passes: the window's first pass is a sizing pass whose
    // widgets are not registered for the next pass's hit-test (the
    // egui-quirks synthesized-drag rule).
    for _ in 0..3 {
        let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
            app.layers_window(ctx);
        });
        output.textures_delta.clear();
    }
    let row = app.layer_row_rects[0].center();
    let mut output = ctx.run_pass(
        egui::RawInput {
            events: vec![egui::Event::PointerButton {
                pos: row,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        },
        |ctx| {
            app.layers_window(ctx);
        },
    );
    output.textures_delta.clear();
    // `drag_started_by` turns true on the pass after the press hit-tested
    // the row (the egui-quirks three-pass rule) — move the pointer once.
    let mut output = ctx.run_pass(
        egui::RawInput {
            events: vec![egui::Event::PointerMoved(row + egui::vec2(40.0, 0.0))],
            ..Default::default()
        },
        |ctx| {
            app.layers_window(ctx);
        },
    );
    output.textures_delta.clear();
    assert!(app.layer_drag.is_some(), "the drag session is live");

    let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
        ctx.input_mut(|i| {
            i.events.push(egui::Event::Key {
                key: egui::Key::F2,
                physical_key: Some(egui::Key::F2),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
        });
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();

    assert!(app.layer_rename.is_none(), "a live drag keeps F2 out");
}
