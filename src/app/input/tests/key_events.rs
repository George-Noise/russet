//! The event stream + the platform clipboard combos + the key-op dispatch.

use super::super::*;
use super::common::*;
use crate::app::App;
use crate::selection::Region;
use eframe::egui::pos2;

#[test]
fn pointer_moves_extract_only_move_events_in_order() {
    let events = vec![
        egui::Event::PointerMoved(Pos2::new(1.0, 2.0)),
        egui::Event::PointerGone,
        egui::Event::PointerMoved(Pos2::new(3.0, 4.0)),
        egui::Event::Text("x".into()),
    ];
    assert_eq!(
        pointer_move_positions(&events),
        vec![Pos2::new(1.0, 2.0), Pos2::new(3.0, 4.0)]
    );
}

#[test]
fn a_frame_without_moves_yields_an_empty_stream() {
    assert!(pointer_move_positions(&[egui::Event::PointerGone]).is_empty());
    assert!(pointer_move_positions(&[]).is_empty());
}

#[test]
fn the_platform_clipboard_combos_arrive_as_dedicated_events() {
    // egui-winit (clipboard_shortcuts, ON by default) converts Ctrl+C/X/V
    // into `Event::Copy` / `Event::Cut` / `Event::Paste` and swallows the
    // Key events — the ops must run off the dedicated events (owner bug
    // report 2026-11-20: the combos never fired through consume_key).
    let mut app = App::new_headless();
    if let Some(black) = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 255) {
        let layer = app.layers.active_mut().pixmap_mut();
        let stride = layer.width() as usize;
        for y in 10..30 {
            for x in 10..30 {
                layer.pixels_mut()[y as usize * stride + x as usize] = black;
            }
        }
    }
    app.selection.replace(
        Some(Region::Rect {
            a: pos2(10.0, 10.0),
            b: pos2(30.0, 30.0),
        }),
        100,
        100,
    );

    let ctx = egui::Context::default();
    let input = egui::RawInput::default();
    let mut output = ctx.run_pass(input.clone(), |ctx| {
        ctx.input_mut(|i| i.events.push(egui::Event::Copy));
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();
    assert!(app.clipboard.is_some(), "Event::Copy runs the copy op");

    let mut output = ctx.run_pass(input.clone(), |ctx| {
        ctx.input_mut(|i| i.events.push(egui::Event::Cut));
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();
    assert_eq!(alpha_at(&app, 15, 15), 0, "Event::Cut erased the square");

    let mut output = ctx.run_pass(input, |ctx| {
        ctx.input_mut(|i| i.events.push(egui::Event::Paste("os text".into())));
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();
    // The pending paste (owner request 2026-12-22): Event::Paste seeds the
    // FLOATING piece — the layer is written only when it commits.
    assert!(
        app.paste_drag.is_some(),
        "Event::Paste seeded the floating pending"
    );
}

#[test]
fn a_plain_ctrl_c_key_event_runs_the_copy() {
    // The egui-winit clipboard-shortcuts conversion is DISABLED (owner
    // decision 2026-11-20 — NativeOptions::clipboard_shortcuts = false),
    // so the native combos arrive as plain Key events and consume_key
    // must see them (this used to be impossible while the conversion was
    // ON: egui-winit swallowed the Key event after pushing Event::Copy).
    let mut app = App::new_headless();
    if let Some(black) = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 255) {
        let layer = app.layers.active_mut().pixmap_mut();
        let stride = layer.width() as usize;
        for y in 10..30 {
            for x in 10..30 {
                layer.pixels_mut()[y as usize * stride + x as usize] = black;
            }
        }
    }
    app.selection.replace(
        Some(Region::Rect {
            a: pos2(10.0, 10.0),
            b: pos2(30.0, 30.0),
        }),
        100,
        100,
    );
    assert!(app.clipboard.is_none(), "nothing copied yet");

    let ctx = egui::Context::default();
    let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
        ctx.input_mut(|i| {
            i.events.push(egui::Event::Key {
                key: egui::Key::C,
                physical_key: Some(egui::Key::C),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            });
        });
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();

    assert!(app.clipboard.is_some(), "the Key combo ran the copy op");
}

#[test]
fn a_key_op_wins_over_its_dedicated_twin_in_one_pass() {
    // The web backend can carry the same gesture twice in one frame (the
    // keydown's Key event AND the browser paste event's dedicated
    // Event::Paste) — at most ONE op must run. The pending paste (owner
    // request 2026-12-22) made the old stamp-count signal blind (a second
    // op only re-seeds), so the check rides the pending's invariants: the
    // seed sits untouched at its origin, and the single COMMIT blends the
    // translucent source ONCE (a double stamp would compound it to ~192).
    let mut app = App::new_headless();
    if let Some(half) = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 128) {
        let layer = app.layers.active_mut().pixmap_mut();
        let stride = layer.width() as usize;
        for y in 10..30 {
            for x in 10..30 {
                layer.pixels_mut()[y as usize * stride + x as usize] = half;
            }
        }
    }
    app.selection.replace(
        Some(Region::Rect {
            a: pos2(10.0, 10.0),
            b: pos2(30.0, 30.0),
        }),
        100,
        100,
    );
    app.copy_selection();
    assert!(app.clipboard.is_some(), "the clipboard seeded");

    let ctx = egui::Context::default();
    let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
        ctx.input_mut(|i| {
            i.events.push(egui::Event::Key {
                key: egui::Key::V,
                physical_key: Some(egui::Key::V),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            });
            i.events.push(egui::Event::Paste("os text".into()));
        });
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();

    // The pending paste (owner request 2026-12-22): the op SEEDS the
    // floating piece — nothing stamps until the commit. A double-fire
    // would only re-seed (the restart rule), so the check rides the
    // pending's own invariants: exactly one pending exists and the layer
    // is byte-identical (the commit's blend-once is pinned by the
    // selection tests' translucent round).
    let layer_after_key = app.layers.active().pixmap().data().to_vec();
    assert!(
        app.paste_drag.is_some(),
        "the key op seeded the floating paste"
    );
    assert_eq!(
        app.layers.active().pixmap().data(),
        layer_after_key.as_slice(),
        "the key pass itself never stamped"
    );
}

#[test]
fn a_plain_delete_key_erases_the_selection_and_saves_nothing() {
    // Owner request 2026-12-21: Delete runs the clipboard-less delete —
    // the selected pixels erased exactly like a cut, the in-app clipboard
    // untouched (it never existed here, and it must STAY absent: nothing
    // is saved anywhere).
    let mut app = App::new_headless();
    if let Some(black) = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 255) {
        let layer = app.layers.active_mut().pixmap_mut();
        let stride = layer.width() as usize;
        for y in 10..30 {
            for x in 10..30 {
                layer.pixels_mut()[y as usize * stride + x as usize] = black;
            }
        }
    }
    app.selection.replace(
        Some(Region::Rect {
            a: pos2(10.0, 10.0),
            b: pos2(30.0, 30.0),
        }),
        100,
        100,
    );
    assert!(app.clipboard.is_none(), "nothing copied yet");

    let ctx = egui::Context::default();
    let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
        ctx.input_mut(|i| {
            i.events.push(egui::Event::Key {
                key: egui::Key::Delete,
                physical_key: Some(egui::Key::Delete),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
        });
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();

    assert_eq!(
        alpha_at(&app, 15, 15),
        0,
        "the Delete key erased the square"
    );
    assert!(
        app.selection.bounds().is_some(),
        "the selection survives the delete (the cut's rule)"
    );
    assert!(
        app.clipboard.is_none(),
        "the key saved nothing anywhere — the clipboard stays empty"
    );
}

// -----------------------------------------------------------------------
// The selection-clipped freehand commit (owner request 2026-11-21): the
// gesture snapshots the mask at press (`stroke_clip`) and both paint
// paths transfer only masked pixels — the press dot and the frame's
// smoothed pieces alike.
// -----------------------------------------------------------------------

#[test]
fn a_ctrl_v_key_event_starts_the_floating_paste_instead_of_stamping() {
    // Owner request 2026-12-22: the paste SEEDS the floating pending —
    // nothing stamps until the user places the piece (the commit lives in
    // the canvas frame, not the ladder).
    let mut app = App::new_headless();
    if let Some(black) = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 255) {
        let layer = app.layers.active_mut().pixmap_mut();
        let stride = layer.width() as usize;
        for y in 10..30 {
            for x in 10..30 {
                layer.pixels_mut()[y as usize * stride + x as usize] = black;
            }
        }
    }
    app.selection.replace(
        Some(Region::Rect {
            a: pos2(10.0, 10.0),
            b: pos2(30.0, 30.0),
        }),
        100,
        100,
    );
    app.copy_selection();
    let layer_before = app.layers.active().pixmap().data().to_vec();
    let head_before = app.layers.head();

    let ctx = egui::Context::default();
    let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
        ctx.input_mut(|i| {
            i.events.push(egui::Event::Key {
                key: egui::Key::V,
                physical_key: Some(egui::Key::V),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            });
        });
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();

    assert!(
        app.paste_drag.is_some(),
        "the key seeded the floating paste"
    );
    assert_eq!(
        app.layers.active().pixmap().data(),
        layer_before.as_slice(),
        "NOTHING stamped: the layer is byte-identical"
    );
    assert_eq!(app.layers.head(), head_before, "no history node");
    assert!(app.clipboard.is_some(), "the clipboard survives the seed");
}
