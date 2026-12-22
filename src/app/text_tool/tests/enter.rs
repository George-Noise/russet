//! The Enter keys of the entry field (owner request 2026-12-22): a bare
//! Enter still commits; Enter under ANY of Ctrl/Shift/Alt breaks the
//! line at the field's cursor instead — the key event's own modifier
//! state decides, so the classification needs no cross-frame tracking.

use super::super::*;
use super::common::*;

fn key_enter(modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key: Key::Enter,
        physical_key: Some(Key::Enter),
        pressed: true,
        repeat: false,
        modifiers,
    }
}

#[test]
fn shift_enter_breaks_the_line_instead_of_committing() {
    let (mut app, panel_rect) = text_session();
    canvas_pass(
        vec![press_at(Pos2::new(100.0, 100.0), PointerButton::Primary)],
        &mut app,
        panel_rect,
    );
    let head_before = app.layers.head();
    // Type one word, then Shift+Enter: the break lands in the buffer,
    // nothing commits, no node.
    canvas_pass(vec![egui::Event::Text("hi".into())], &mut app, panel_rect);
    canvas_pass(
        vec![key_enter(egui::Modifiers::SHIFT)],
        &mut app,
        panel_rect,
    );
    let broken = app
        .text_edit
        .as_ref()
        .expect("a modified Enter keeps the entry open");
    assert_eq!(broken.buffer, "hi\n", "the break lands at the cursor");
    assert_eq!(app.layers.head(), head_before, "no node on a line break");
    // More text after the break, then a bare Enter commits BOTH lines.
    canvas_pass(
        vec![egui::Event::Text("there".into())],
        &mut app,
        panel_rect,
    );
    canvas_pass(vec![key_enter(egui::Modifiers::NONE)], &mut app, panel_rect);
    assert!(app.text_edit.is_none(), "the bare Enter commits");
    assert_ne!(
        app.layers.head(),
        head_before,
        "the commit records its node"
    );
}

#[test]
fn ctrl_and_alt_enter_break_the_line_too() {
    let (mut app, panel_rect) = text_session();
    canvas_pass(
        vec![press_at(Pos2::new(100.0, 100.0), PointerButton::Primary)],
        &mut app,
        panel_rect,
    );
    let head_before = app.layers.head();
    for modifiers in [egui::Modifiers::CTRL, egui::Modifiers::ALT] {
        canvas_pass(vec![egui::Event::Text("x".into())], &mut app, panel_rect);
        canvas_pass(vec![key_enter(modifiers)], &mut app, panel_rect);
    }
    let broken = app
        .text_edit
        .as_ref()
        .expect("a modified Enter keeps the entry open");
    assert_eq!(
        broken.buffer, "x\nx\n",
        "each modified Enter breaks the line at the cursor"
    );
    assert_eq!(app.layers.head(), head_before, "no node on a line break");
}

#[test]
fn a_modified_enter_is_a_break_and_a_bare_one_commits() {
    // The pure classification of the frame's Enter presses.
    let bare = plan_enter(&[key_enter(egui::Modifiers::NONE)]);
    assert!(bare.commit && bare.new_lines == 0, "a bare Enter commits");

    let shift = plan_enter(&[key_enter(egui::Modifiers::SHIFT)]);
    assert!(!shift.commit && shift.new_lines == 1, "Shift+Enter breaks");

    let both = plan_enter(&[
        key_enter(egui::Modifiers::CTRL),
        key_enter(egui::Modifiers::ALT),
    ]);
    assert!(
        !both.commit && both.new_lines == 2,
        "each modified Enter counts"
    );

    let noise = plan_enter(&[egui::Event::Key {
        key: Key::Enter,
        physical_key: None,
        pressed: false,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]);
    assert!(
        !noise.commit && noise.new_lines == 0,
        "releases and other keys are noise"
    );
}

#[test]
fn the_break_inserts_at_the_character_cursor() {
    // The cursor counts CHARACTERS; the insertion maps them into bytes.
    let mut buffer = String::from("ab привет");
    let after = insert_line_break(&mut buffer, 2);
    assert_eq!(after, 3, "the cursor moves right after the break");
    assert_eq!(buffer, "ab\n привет");

    // A cursor past the end clamps to the end (the break appends, the
    // cursor is the new last position).
    let end = insert_line_break(&mut buffer, 999);
    assert_eq!(end, buffer.chars().count());
    assert!(buffer.ends_with('\n'));
}
