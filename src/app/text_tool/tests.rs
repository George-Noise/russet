//! The Text tool's tests: the commit's no-op contract (owner request
//! 2026-12-05) here, the 2026-12-22 owner requests split by topic
//! (AGENTS.md "Tests" rule 7 — the file grew past the ~300-line guard):
//! [`common`] carries the shared canvas-pass harness, [`placement`] the
//! drag-placement rules, [`enter`] the Enter keys (bare commits,
//! Ctrl/Shift/Alt break the line).

use super::*;
use crate::selection::Region;
use eframe::egui::{Color32, pos2};

mod common;
mod enter;
mod placement;

/// A pending entry anchored at `anchor` with a one-word buffer.
fn entry(anchor: Pos2) -> TextEditState {
    TextEditState {
        anchor,
        buffer: "hi".into(),
        color: Color32::BLACK,
        reposition: false,
        placing: false,
    }
}

/// The commit runs inside a frame in the real app; the headless test
/// opens one pass so the context's fonts exist (the rasterizer lays the
/// galley out through them).
fn with_frame(app: &mut App) {
    app.ctx.begin_pass(egui::RawInput::default());
}

#[test]
fn a_text_commit_fully_outside_the_canvas_records_no_node() {
    let mut app = App::new_headless();
    let head_before = app.layers.head();
    let log_before = app.action_log.items().len();
    // The anchor was placed outside the canvas (the press routing takes
    // any press on the canvas widget) — every glyph pixel lands out of
    // bounds, nothing is written.
    app.text_edit = Some(entry(pos2(-200.0, -200.0)));
    with_frame(&mut app);
    app.commit_text();
    assert_eq!(app.layers.head(), head_before, "nothing written: no node");
    assert_eq!(
        app.action_log.items().len(),
        log_before,
        "no Tool Log row either"
    );
}

#[test]
fn a_text_commit_fully_masked_out_records_no_node() {
    let mut app = App::new_headless();
    let (width, height) = (app.canvas.width, app.canvas.height);
    app.selection.replace(
        Some(Region::Rect {
            a: pos2(0.0, 0.0),
            b: pos2(20.0, height as f32),
        }),
        width,
        height,
    );
    let head_before = app.layers.head();
    let log_before = app.action_log.items().len();
    // The anchor sits in the unselected half: the mask skips every glyph
    // pixel, so the commit writes nothing.
    app.text_edit = Some(entry(pos2(60.0, 20.0)));
    with_frame(&mut app);
    app.commit_text();
    assert_eq!(
        app.layers.head(),
        head_before,
        "every glyph pixel masked out: no node"
    );
    assert_eq!(
        app.action_log.items().len(),
        log_before,
        "no Tool Log row either"
    );
}

#[test]
fn a_text_commit_on_the_canvas_still_records_its_node() {
    let mut app = App::new_headless();
    let head_before = app.layers.head();
    let log_before = app.action_log.items().len();
    app.text_edit = Some(entry(pos2(10.0, 10.0)));
    with_frame(&mut app);
    app.commit_text();
    assert_ne!(app.layers.head(), head_before, "the text records its node");
    assert_eq!(
        app.action_log
            .items()
            .last()
            .expect("the commit logs")
            .label,
        "Text",
        "the Tool Log row rides the node"
    );
    assert_eq!(log_before + 1, app.action_log.items().len());
}
