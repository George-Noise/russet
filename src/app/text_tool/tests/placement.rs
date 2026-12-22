//! The drag placement (owner request 2026-12-22): a press on the canvas
//! holds the anchor under the pointer until the RELEASE — not only on
//! the press's own frame — so the position can be chosen precisely; the
//! anchor never leaves the canvas rect; a plain click still places at
//! the click point.

use super::super::*;
use super::common::*;
use crate::tools::Tool;
use eframe::egui::Vec2;

#[test]
fn a_held_press_drags_the_anchor_with_the_pointer() {
    let (mut app, panel_rect) = text_session();
    let rect = app.canvas_rect(panel_rect);
    // The press opens the entry and starts the placement drag.
    canvas_pass(
        vec![press_at(Pos2::new(100.0, 100.0), PointerButton::Primary)],
        &mut app,
        panel_rect,
    );
    let placed = app.text_edit.as_ref().expect("the press opens the entry");
    assert!(placed.placing, "the held press owns the anchor");
    assert_eq!(placed.anchor, app.canvas_pos(rect, Pos2::new(100.0, 100.0)));

    // The pointer moves while the button is still held: the anchor follows.
    canvas_pass(
        vec![egui::Event::PointerMoved(Pos2::new(220.0, 180.0))],
        &mut app,
        panel_rect,
    );
    let dragged = app.text_edit.as_ref().expect("the entry survives the drag");
    assert!(
        dragged.placing,
        "the drag continues while the press is held"
    );
    assert_eq!(
        dragged.anchor,
        app.canvas_pos(rect, Pos2::new(220.0, 180.0)),
        "the anchor follows the held pointer"
    );

    // The release ends the gesture: the anchor stays where the drag left it.
    canvas_pass(
        vec![release_at(Pos2::new(220.0, 180.0), PointerButton::Primary)],
        &mut app,
        panel_rect,
    );
    let dropped = app
        .text_edit
        .as_ref()
        .expect("the entry stays open after the release");
    assert!(!dropped.placing, "the release ends the placement");
    assert_eq!(
        dropped.anchor,
        app.canvas_pos(rect, Pos2::new(220.0, 180.0)),
        "the anchor stays at the drop point"
    );
}

#[test]
fn the_drag_anchor_stays_on_the_canvas() {
    // A 900×900 panel leaves canvas room beyond its right/bottom edge:
    // the canvas (800×600 at zoom 100%) spans (50,150)..(850,750) there.
    let mut app = App::new_headless();
    app.tools.tool = Tool::Text;
    let panel_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(900.0, 900.0));
    canvas_pass(vec![], &mut app, panel_rect);
    canvas_pass(vec![], &mut app, panel_rect);
    canvas_pass(
        vec![press_at(Pos2::new(200.0, 200.0), PointerButton::Primary)],
        &mut app,
        panel_rect,
    );
    // Drag past the canvas's right/bottom edge: the anchor clamps into
    // the canvas rect instead of following off-canvas.
    canvas_pass(
        vec![egui::Event::PointerMoved(Pos2::new(870.0, 870.0))],
        &mut app,
        panel_rect,
    );
    let dragged = app.text_edit.as_ref().expect("the drag is live");
    assert_eq!(
        dragged.anchor,
        Pos2::new(800.0, 600.0),
        "the anchor clamps into the canvas rect"
    );
}

#[test]
fn a_plain_click_still_places_the_anchor() {
    let (mut app, panel_rect) = text_session();
    let rect = app.canvas_rect(panel_rect);
    // Press + release in ONE pass — a plain click.
    canvas_pass(
        vec![
            press_at(Pos2::new(100.0, 100.0), PointerButton::Primary),
            release_at(Pos2::new(100.0, 100.0), PointerButton::Primary),
        ],
        &mut app,
        panel_rect,
    );
    let clicked = app.text_edit.as_ref().expect("the click opens the entry");
    assert_eq!(
        clicked.anchor,
        app.canvas_pos(rect, Pos2::new(100.0, 100.0)),
        "the click places the anchor at the click point"
    );
    // The quiet pass ends the (never-moved) placement; the anchor holds.
    canvas_pass(vec![], &mut app, panel_rect);
    let settled = app.text_edit.as_ref().expect("the entry stays open");
    assert!(!settled.placing, "the click does not latch a drag");
    assert_eq!(
        settled.anchor,
        app.canvas_pos(rect, Pos2::new(100.0, 100.0)),
        "the anchor does not drift"
    );
}
