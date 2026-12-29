//! The close gate's app-level behavior (owner request 2026-12-28): the
//! platform Close event — the title bar's ✕, Alt+F4, and File ▸ Exit whose
//! `ViewportCommand::Close` becomes the same event a pass later — rides the
//! SAME unsaved-changes dialog New and Open use. The REAL app state machine
//! runs headless: a clean document closes silently (no `CancelClose`), a
//! dirty one cancels the close and parks [`PendingAction::Close`], the
//! dialog's OK confirms with a REAL `ViewportCommand::Close` (and drops the
//! dirty flag, so the close event the pass after is NOT cancelled again —
//! the no-feedback-loop property), Cancel keeps the app open, and a close
//! click while ANOTHER gate dialog is open only cancels the close.
//!
//! The dialog clicks are injected as raw pointer events at the painted
//! "OK"/"Cancel" text positions (the `windows/tests/select_panel.rs`
//! pattern) — the button row is the same code every dialog uses.

use super::super::super::{App, document::PendingAction};
use super::SCREEN;
use eframe::egui::{
    self, Event, FullOutput, PointerButton, Pos2, RawInput, Rect, Shape, ViewportCommand,
    ViewportEvent, ViewportId, ViewportIdMap, ViewportInfo,
};

/// Raw input carrying the platform's Close event, as winit hands it over
/// for the title bar's ✕ / Alt+F4 (and for File ▸ Exit a pass later).
fn close_input() -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
        viewports: ViewportIdMap::from_iter([(
            ViewportId::ROOT,
            ViewportInfo {
                events: vec![ViewportEvent::Close],
                ..ViewportInfo::default()
            },
        )]),
        ..RawInput::default()
    }
}

/// One headless pass of the close gate; the output is kept so the tests
/// can read the viewport commands the pass emitted.
fn run_gate(app: &mut App, input: &RawInput) -> FullOutput {
    let ctx = app.ctx.clone();
    let mut output = ctx.run_pass(input.clone(), |ctx| {
        app.gate_close_request(ctx);
    });
    output.textures_delta.clear();
    output
}

fn has_command(output: &FullOutput, command: ViewportCommand) -> bool {
    output
        .viewport_output
        .get(&ViewportId::ROOT)
        .is_some_and(|viewport| viewport.commands.contains(&command))
}

/// One headless pass of the discard dialog with the given events. Returns
/// the output for command assertions; `run_discard(app, &[])` three times
/// lets the window settle its geometry before any click pass.
fn run_discard(app: &mut App, events: &[Event]) -> FullOutput {
    let ctx = app.ctx.clone();
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
        events: events.to_vec(),
        ..RawInput::default()
    };
    let mut output = ctx.run_pass(input, |ctx| {
        app.discard_dialog(ctx);
    });
    output.textures_delta.clear();
    output
}

/// Joins every painted text run of one settled pass (the About-content
/// tests' trick: the question wording is exactly what the user reads).
fn painted_texts(app: &mut App) -> String {
    let ctx = app.ctx.clone();
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
        ..RawInput::default()
    };
    let mut rendered = String::new();
    for _ in 0..3 {
        let mut output = ctx.run_pass(input.clone(), |ctx| {
            app.discard_dialog(ctx);
        });
        output.textures_delta.clear();
        fn texts<'a>(shape: &'a Shape, out: &mut Vec<&'a str>) {
            match shape {
                Shape::Text(text) => out.push(text.galley.job.text.as_str()),
                Shape::Vec(children) => children.iter().for_each(|c| texts(c, out)),
                _ => {}
            }
        }
        let mut runs = Vec::new();
        for clipped in &output.shapes {
            texts(&clipped.shape, &mut runs);
        }
        rendered = runs.join("\n");
    }
    rendered
}

/// The press-release click pair at a painted button's text center (the
/// text sits INSIDE the button, so the point always hits the response).
fn click_events(at: Pos2) -> Vec<Event> {
    vec![
        Event::PointerMoved(at),
        Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        },
        Event::PointerButton {
            pos: at,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        },
    ]
}

/// Finds the painted button label's center from one settled pass's shapes.
fn button_click_point(shapes: &[egui::epaint::ClippedShape], label: &str) -> Pos2 {
    for clipped in shapes {
        if let Shape::Text(text) = &clipped.shape
            && text.galley.job.text == label
        {
            return text.pos + text.galley.rect.center().to_vec2();
        }
    }
    panic!("no painted {label:?} button in the dialog shapes");
}

/// Three settled passes of the dialog, then the LAST pass's shapes (the
/// first pass paints nothing — the headless first-frame cull quirk).
fn settled_shapes(app: &mut App) -> Vec<egui::epaint::ClippedShape> {
    let mut shapes = Vec::new();
    for _ in 0..3 {
        shapes = run_discard(app, &[]).shapes;
    }
    shapes
}

#[test]
fn a_close_request_on_a_clean_document_closes_without_asking() {
    let mut app = App::new_headless();
    assert!(!app.dirty);

    let output = run_gate(&mut app, &close_input());

    assert!(
        app.pending_action.is_none(),
        "a clean close must not open the discard dialog"
    );
    assert!(
        !has_command(&output, ViewportCommand::CancelClose),
        "a clean close must pass through — no CancelClose, eframe quits"
    );
}

#[test]
fn a_close_request_on_a_dirty_document_is_cancelled_and_asks() {
    let mut app = App::new_headless();
    app.dirty = true;

    let output = run_gate(&mut app, &close_input());

    assert_eq!(
        app.pending_action,
        Some(PendingAction::Close),
        "the dirty close parks the Close action in the shared gate slot"
    );
    assert!(
        has_command(&output, ViewportCommand::CancelClose),
        "the dirty close must be cancelled or eframe quits after the pass"
    );
}

#[test]
fn a_close_click_while_another_gate_dialog_is_open_only_cancels_the_close() {
    let mut app = App::new_headless();
    app.dirty = true;
    app.pending_action = Some(PendingAction::Open);

    let output = run_gate(&mut app, &close_input());

    assert_eq!(
        app.pending_action,
        Some(PendingAction::Open),
        "the visible dialog keeps asking its own action — no swap behind the user's back"
    );
    assert!(
        has_command(&output, ViewportCommand::CancelClose),
        "the app must not die while a gate dialog about the SAME unsaved changes is open"
    );
}

#[test]
fn confirming_the_close_dialog_discards_and_closes_the_app() {
    let mut app = App::new_headless();
    app.dirty = true;
    app.pending_action = Some(PendingAction::Close);
    let ok_at = button_click_point(&settled_shapes(&mut app), "OK");

    let output = run_discard(&mut app, &click_events(ok_at));

    assert!(app.pending_action.is_none());
    assert!(
        !app.dirty,
        "the confirmation consumes the dirty flag's protection"
    );
    assert!(
        has_command(&output, ViewportCommand::Close),
        "the confirmed close sends the REAL close command"
    );
}

#[test]
fn the_pass_after_a_confirmed_close_lets_the_platform_close_through() {
    let mut app = App::new_headless();
    app.dirty = true;
    app.pending_action = Some(PendingAction::Close);
    let ok_at = button_click_point(&settled_shapes(&mut app), "OK");
    run_discard(&mut app, &click_events(ok_at));

    // The pass after the confirmation sees the Close event the command
    // became — with the dirty flag dropped it must NOT cancel again, or
    // the app would ask forever and never close.
    let output = run_gate(&mut app, &close_input());

    assert!(
        !has_command(&output, ViewportCommand::CancelClose),
        "the confirmed close must not re-arm the gate (a CancelClose here would loop forever)"
    );
    assert!(app.pending_action.is_none());
}

#[test]
fn cancelling_the_close_dialog_keeps_the_app_open() {
    let mut app = App::new_headless();
    app.dirty = true;
    app.pending_action = Some(PendingAction::Close);
    let cancel_at = button_click_point(&settled_shapes(&mut app), "Cancel");

    let output = run_discard(&mut app, &click_events(cancel_at));

    assert!(app.pending_action.is_none(), "the dialog closes");
    assert!(
        app.dirty,
        "cancel keeps the unsaved changes (and the app) as they were"
    );
    assert!(
        !has_command(&output, ViewportCommand::Close)
            && !has_command(&output, ViewportCommand::CancelClose),
        "cancel closes the dialog only — no close, no cancel-of-close"
    );
}

#[test]
fn the_close_dialog_names_the_close_and_the_other_actions_keep_their_question() {
    let mut app = App::new_headless();

    app.pending_action = Some(PendingAction::Close);
    let close_texts = painted_texts(&mut app);
    assert!(
        close_texts.contains("You have unsaved changes. Discard them and close?"),
        "the close dialog must name the close; painted: {close_texts:?}"
    );

    app.pending_action = Some(PendingAction::New);
    let new_texts = painted_texts(&mut app);
    assert!(
        new_texts.contains("You have unsaved changes. Discard them and continue?"),
        "the New gate keeps its wording; painted: {new_texts:?}"
    );

    app.pending_action = Some(PendingAction::Open);
    let open_texts = painted_texts(&mut app);
    assert!(
        open_texts.contains("You have unsaved changes. Discard them and continue?"),
        "the Open gate keeps its wording; painted: {open_texts:?}"
    );
}
