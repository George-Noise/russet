//! The STARTUP PROMPT's app-level behavior (owner request 2026-12-21,
//! SPEC §3.15): the §3.9 hotkey ladder stands down while the
//! "Edit last screenshot?" modal is open (the modal owns Enter and Esc —
//! a stray tool key must not switch tools behind the question's back),
//! ESC answers No and ENTER answers Yes. The pure probe decision lives
//! in `file_io/tests/screenshots.rs`; here the REAL app state machine
//! runs. The Enter test's decode worker never touches a real file — its
//! path does not exist on any platform, the read fails deterministically,
//! and the assertion is the slot's occupancy, not the file's contents.

use super::super::App;
use crate::tools::Tool;
use eframe::egui::{self, Event, Key, Modifiers, RawInput};

/// A key press of ONE logical key, as winit hands it over.
fn press(key: Key) -> RawInput {
    RawInput {
        events: vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        ..RawInput::default()
    }
}

/// Runs one pass and discards the returned texture deltas (the headless
/// discipline the dialog tests established: the font-atlas deltas each
/// pass hands back must be explicitly dropped — epaint asserts otherwise).
fn run_pass(ctx: &egui::Context, input: &RawInput, body: impl FnMut(&egui::Context)) {
    let mut output = ctx.run_pass(input.clone(), body);
    output.textures_delta.clear();
}

/// While the startup prompt is open the hotkey ladder stands down: a B
/// press does NOT switch the tool (the fresh app starts on Pencil).
#[test]
fn hotkeys_stand_down_while_the_startup_prompt_is_open() {
    let mut app = App::new_headless();
    app.startup_prompt = Some(std::path::PathBuf::from(
        "C:\\Users\\me\\Pictures\\Screenshots\\Screenshot (1).png",
    ));
    let ctx = app.ctx.clone();

    run_pass(&ctx, &press(Key::B), |ctx| {
        app.handle_hotkeys(ctx);
    });

    assert_eq!(app.tools.tool, Tool::Pencil);
}

/// The control: without the prompt the SAME press switches to Brush —
/// the stand-down above is the prompt's doing, not the headless
/// context's.
#[test]
fn hotkeys_read_again_once_the_startup_prompt_is_answered() {
    let mut app = App::new_headless();
    assert!(app.startup_prompt.is_none());
    let ctx = app.ctx.clone();

    run_pass(&ctx, &press(Key::B), |ctx| {
        app.handle_hotkeys(ctx);
    });

    assert_eq!(app.tools.tool, Tool::Brush);
}

/// The first rendered frame takes the ONE-TIME Yes focus (the default
/// focus sits on Yes, owner request 2026-12-21) and keeps the prompt
/// open; the dialog goes on asking.
#[test]
fn the_first_frame_focuses_yes_and_keeps_asking() {
    let mut app = App::new_headless();
    app.startup_prompt = Some(std::path::PathBuf::from("/shots/shot.png"));
    let ctx = app.ctx.clone();

    run_pass(&ctx, &RawInput::default(), |ctx| {
        app.startup_prompt_dialog(ctx);
    });

    assert!(app.startup_prompt.is_some());
    assert!(app.startup_prompt_focus_done);
    assert!(app.file_task.is_none());
}

/// ESC answers No: the consumed key clears the prompt, nothing opens.
#[test]
fn the_startup_prompt_answers_esc_as_no() {
    let mut app = App::new_headless();
    app.startup_prompt = Some(std::path::PathBuf::from("/shots/shot.png"));
    let ctx = app.ctx.clone();

    run_pass(&ctx, &RawInput::default(), |ctx| {
        app.startup_prompt_dialog(ctx);
    });
    run_pass(&ctx, &press(Key::Escape), |ctx| {
        app.startup_prompt_dialog(ctx);
    });

    assert!(app.startup_prompt.is_none());
    assert!(app.file_task.is_none());
}

/// ENTER answers Yes: the prompt is consumed and the screenshot opens —
/// the file-task slot takes the decode (the Open route; the slot's
/// occupancy is the assertion — see the module header about the
/// never-existing path).
#[test]
fn the_startup_prompt_answers_enter_as_yes() {
    let mut app = App::new_headless();
    app.startup_prompt = Some(std::path::PathBuf::from("/shots/shot.png"));
    let ctx = app.ctx.clone();

    run_pass(&ctx, &RawInput::default(), |ctx| {
        app.startup_prompt_dialog(ctx);
    });
    run_pass(&ctx, &press(Key::Enter), |ctx| {
        app.startup_prompt_dialog(ctx);
    });

    assert!(app.startup_prompt.is_none());
    assert!(app.file_task.is_some());
}
