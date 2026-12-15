//! Which strokes record a history node (the off-canvas / outside rules).

use super::super::*;
use crate::app::App;
use crate::selection::Region;
use eframe::egui::pos2;

/// Arms a freehand gesture the way `handle_stroke`'s press branch does
/// (the state the release's commit consumes), without the egui frame.
fn arm_stroke(app: &mut App, tool: Tool) {
    app.tools.tool = tool;
    app.stroke_paint = Some(Color32::BLACK);
    app.stroke_tool = Some(tool);
    app.is_stroking = true;
}

#[test]
fn an_off_canvas_pencil_stroke_records_no_node() {
    let mut app = App::new_headless();
    let head_before = app.layers.head();
    let log_before = app.action_log.items().len();
    arm_stroke(&mut app, Tool::Pencil);
    // The stray press outside the canvas (owner request 2026-12-05): the
    // gesture paints, but the rasterizer writes nothing — the release
    // must record no node and no Tool Log row.
    app.paint_segment(pos2(-40.0, -40.0), pos2(-40.0, -40.0));
    app.commit_stroke_gesture();
    assert_eq!(app.layers.head(), head_before, "nothing written: no node");
    assert_eq!(
        app.action_log.items().len(),
        log_before,
        "no Tool Log row either"
    );
}

#[test]
fn an_on_canvas_pencil_still_records_its_node() {
    let mut app = App::new_headless();
    let head_before = app.layers.head();
    arm_stroke(&mut app, Tool::Pencil);
    let before = app
        .layers
        .active()
        .pixmap()
        .pixel(40, 40)
        .expect("in bounds");
    app.paint_segment(pos2(40.0, 40.0), pos2(40.0, 40.0));
    app.commit_stroke_gesture();
    assert_ne!(
        app.layers
            .active()
            .pixmap()
            .pixel(40, 40)
            .expect("in bounds"),
        before,
        "the press dot paints"
    );
    assert_ne!(app.layers.head(), head_before, "the dot records its node");
    assert_eq!(
        app.action_log
            .items()
            .last()
            .expect("the commit logs")
            .label,
        "Pencil stroke",
        "the Tool Log row rides the node"
    );
}

#[test]
fn a_brush_click_outside_the_canvas_records_no_node() {
    let mut app = App::new_headless();
    let head_before = app.layers.head();
    let log_before = app.action_log.items().len();
    arm_stroke(&mut app, Tool::Brush);
    app.paint_segment(pos2(-40.0, -40.0), pos2(-40.0, -40.0));
    app.commit_stroke_gesture();
    assert_eq!(app.layers.head(), head_before, "nothing written: no node");
    assert_eq!(
        app.action_log.items().len(),
        log_before,
        "no Tool Log row either"
    );
}

#[test]
fn a_brush_click_outside_the_selection_records_no_node() {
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
    arm_stroke(&mut app, Tool::Brush);
    app.tools.size = 8.0;
    // The gesture's clip snapshot (the press branch's job).
    app.stroke_clip = app.selection_clip();
    // The dot sits fully outside the selection — its ink never crosses
    // the strip's edge — but its PADDED region still touches the mask's
    // bounds, so the composite sees a non-empty region with nothing to
    // write (owner request 2026-12-05: no write, no node).
    let before = app
        .layers
        .active()
        .pixmap()
        .pixel(25, 40)
        .expect("in bounds");
    app.paint_segment(pos2(25.0, 40.0), pos2(25.0, 40.0));
    app.commit_stroke_gesture();
    assert_eq!(
        app.layers.head(),
        head_before,
        "every inked pixel masked out: no node"
    );
    assert_eq!(
        app.layers
            .active()
            .pixmap()
            .pixel(25, 40)
            .expect("in bounds"),
        before,
        "outside the selection the canvas stays untouched"
    );
}
