use super::super::*;
use crate::tools::{ShapeKind, ShapeOutline};
use eframe::egui::pos2;

// -----------------------------------------------------------------------
// The selection-clipped commits (owner request 2026-11-21): the drag
// gesture snapshots the selection mask at start and the commit transfers
// only masked pixels — outside them the canvas stays byte-identical.
// -----------------------------------------------------------------------

/// A half-canvas selection (the left 20 columns) on the default app.
pub(super) fn left_half_clip(app: &App) -> crate::selection::Mask {
    let (w, h) = (app.canvas.width, app.canvas.height);
    let mut sel = crate::selection::Selection::default();
    sel.replace(
        Some(crate::selection::Region::Rect {
            a: pos2(0.0, 0.0),
            b: pos2(20.0, h as f32),
        }),
        w,
        h,
    );
    sel.build_mask(w, h).expect("non-empty selection")
}

#[test]
fn a_line_commit_confines_to_the_selection() {
    let mut app = App::new_headless();
    let mask = left_half_clip(&app);
    let slate = app
        .layers
        .active()
        .pixmap()
        .pixel(30, 20)
        .expect("in bounds");
    app.commit_drag(
        DragKind::Line,
        pos2(6.0, 20.0),
        pos2(34.0, 20.0),
        Some(Color32::BLACK),
        None,
        2.0,
        ShapeOutline::Center,
        false,
        LineCaps::default(),
        Some(&mask),
    );
    for x in [20, 26, 33] {
        assert_eq!(
            app.layers
                .active()
                .pixmap()
                .pixel(x, 20)
                .expect("in bounds"),
            slate,
            "outside the selection the canvas must stay untouched at {x}"
        );
    }
    assert!(
        app.layers
            .active()
            .pixmap()
            .pixel(10, 20)
            .expect("in bounds")
            .alpha()
            > 0,
        "inside the selection the line paints"
    );
}

#[test]
fn a_shape_commit_confines_to_the_selection() {
    let mut app = App::new_headless();
    let mask = left_half_clip(&app);
    let slate = app
        .layers
        .active()
        .pixmap()
        .pixel(30, 4)
        .expect("in bounds");
    app.commit_drag(
        DragKind::Shape(ShapeKind::Rectangle),
        pos2(4.0, 4.0),
        pos2(36.0, 30.0),
        Some(Color32::BLACK),
        None,
        2.0,
        ShapeOutline::Center,
        false,
        LineCaps::default(),
        Some(&mask),
    );
    assert_eq!(
        app.layers
            .active()
            .pixmap()
            .pixel(30, 4)
            .expect("in bounds"),
        slate,
        "the outline's right half must stay untouched"
    );
    assert!(
        app.layers
            .active()
            .pixmap()
            .pixel(10, 4)
            .expect("in bounds")
            .alpha()
            > 0,
        "the outline's left half paints"
    );
}

#[test]
fn a_line_commit_fully_outside_the_canvas_records_no_node() {
    let mut app = App::new_headless();
    let head_before = app.layers.head();
    let log_before = app.action_log.items().len();
    app.commit_drag(
        DragKind::Line,
        pos2(-40.0, -40.0),
        pos2(-10.0, -10.0),
        Some(Color32::BLACK),
        None,
        2.0,
        ShapeOutline::Center,
        false,
        LineCaps::default(),
        None,
    );
    assert_eq!(
        app.layers.head(),
        head_before,
        "nothing written: no node (owner request 2026-12-05)"
    );
    assert_eq!(
        app.action_log.items().len(),
        log_before,
        "no Tool Log row either"
    );
}

#[test]
fn a_line_commit_on_the_canvas_still_records_its_node() {
    let mut app = App::new_headless();
    let head_before = app.layers.head();
    let log_before = app.action_log.items().len();
    app.commit_drag(
        DragKind::Line,
        pos2(6.0, 20.0),
        pos2(34.0, 20.0),
        Some(Color32::BLACK),
        None,
        2.0,
        ShapeOutline::Center,
        false,
        LineCaps::default(),
        None,
    );
    assert_ne!(app.layers.head(), head_before, "the line records its node");
    assert_eq!(
        app.action_log
            .items()
            .last()
            .expect("the commit logs")
            .label,
        "Line",
        "the Tool Log row rides the node"
    );
    assert_eq!(log_before + 1, app.action_log.items().len());
}

#[test]
fn a_shape_commit_fully_masked_out_records_no_node() {
    let mut app = App::new_headless();
    let mask = left_half_clip(&app);
    let head_before = app.layers.head();
    let before = app
        .layers
        .active()
        .pixmap()
        .pixel(40, 10)
        .expect("in bounds");
    app.commit_drag(
        DragKind::Shape(ShapeKind::Rectangle),
        pos2(30.0, 4.0),
        pos2(60.0, 30.0),
        Some(Color32::BLACK),
        None,
        2.0,
        ShapeOutline::Center,
        false,
        LineCaps::default(),
        Some(&mask),
    );
    assert_eq!(
        app.layers.head(),
        head_before,
        "the mask covers none of the shape: no node"
    );
    assert_eq!(
        app.layers
            .active()
            .pixmap()
            .pixel(40, 10)
            .expect("in bounds"),
        before,
        "outside the selection the canvas stays untouched",
    );
}
