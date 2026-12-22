//! The LONE-FINGER freehand strokes on the real staggered pipeline: the
//! owner's fourth report (a phone drew only a phantom dot — the
//! duplicate press pass reset the in-flight stroke). The stroke must
//! survive the duplicate press pass, follow the drag and commit exactly
//! ONE node — pencil (the direct path) and brush (the wet layer).

use super::App;
use super::common::{canvas_pass, press_at, release_at, touch};
use crate::tools::Tool;
use eframe::egui::{self, Color32, Pos2, Rect, TouchPhase, Vec2};

#[test]
fn a_lone_finger_pencil_stroke_survives_the_duplicate_press_pass() {
    // The owner's fourth report 2026-11-26: on a phone, pencil (and
    // brush) drew only a PHANTOM dot where the touch began — the line
    // never followed and no node was ever created; the dot only became
    // real when a LATER tool's node baked it in, and undo+redo wiped it.
    // The cause: the tap's touchstart pass is a press DUPLICATE, and the
    // duplicate folded into `panning`, whose gate RESETS an in-flight
    // stroke — killing the stroke the browser's real pointerdown pass
    // had legitimately started, one pass earlier. The lone finger's full
    // draw must survive the duplicate press pass, follow the drag and
    // commit exactly ONE node.
    let mut app = App::new_headless();
    app.tools.tool = Tool::Pencil;
    app.tools.primary = Color32::RED;
    let ctx = egui::Context::default();
    let panel_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(300.0, 300.0));
    let baseline_nodes = app
        .layers
        .layer_nodes(app.layers.active_layer())
        .expect("the active layer exists")
        .len();
    let baseline_log = app.action_log.items().len();

    canvas_pass(&ctx, vec![], &mut app, panel_rect);
    canvas_pass(&ctx, vec![], &mut app, panel_rect);

    // The browser's REAL pointerdown: the stroke starts and paints its
    // press dot — a legitimate dispatch, its own pass.
    canvas_pass(
        &ctx,
        vec![press_at(Pos2::new(100.0, 100.0))],
        &mut app,
        panel_rect,
    );
    assert!(app.is_stroking, "the bare press pass started the stroke");

    // The touchstart pass: the emulated press rides along with the Touch
    // start — a duplicate of the same tap. The stroke must SURVIVE it.
    canvas_pass(
        &ctx,
        vec![
            press_at(Pos2::new(100.0, 100.0)),
            touch(1, TouchPhase::Start, Pos2::new(100.0, 100.0)),
        ],
        &mut app,
        panel_rect,
    );
    assert!(
        app.is_stroking,
        "the duplicate press pass must not reset the in-flight stroke"
    );

    // The finger drags: the line follows (every frame's coalesced moves
    // feed the smoothing window, exactly like a real draw).
    let mid = app.canvas_pos(app.canvas_rect(panel_rect), Pos2::new(120.0, 110.0));
    let (mid_x, mid_y) = (mid.x.floor() as u32, mid.y.floor() as u32);
    let untouched = app.layers.active().pixmap().pixel(mid_x, mid_y);
    let mut drag = Vec::new();
    for step in 1..=4u32 {
        let pos = Pos2::new(100.0 + 10.0 * step as f32, 100.0 + 5.0 * step as f32);
        drag.push(egui::Event::PointerMoved(pos));
        drag.push(touch(1, TouchPhase::Move, pos));
    }
    canvas_pass(&ctx, drag, &mut app, panel_rect);
    assert!(app.is_stroking, "the drag keeps the stroke in flight");
    let painted = app.layers.active().pixmap().pixel(mid_x, mid_y);
    assert!(
        painted.is_some_and(|p| p.red() > 0),
        "the line followed the drag — the mid-drag pixel is painted"
    );
    assert_ne!(painted, untouched, "the drag really changed the pixel");

    // The tap lifts: the pointerup pass commits the gesture, the touchend
    // pass ends the touch. ONE node, ONE Tool Log row, the line on record.
    canvas_pass(
        &ctx,
        vec![egui::Event::PointerButton {
            pos: Pos2::new(140.0, 120.0),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
        &mut app,
        panel_rect,
    );
    canvas_pass(
        &ctx,
        {
            let mut events = release_at(Pos2::new(140.0, 120.0));
            events.push(touch(1, TouchPhase::End, Pos2::new(140.0, 120.0)));
            events
        },
        &mut app,
        panel_rect,
    );
    assert!(!app.is_stroking, "the release ended the gesture");
    assert_eq!(
        app.layers
            .layer_nodes(app.layers.active_layer())
            .expect("the active layer exists")
            .len(),
        baseline_nodes + 1,
        "the lone finger's draw committed exactly ONE node"
    );
    assert_eq!(
        app.action_log.items().len() - baseline_log,
        1,
        "exactly ONE Pencil stroke row for the gesture"
    );
    assert_ne!(
        app.layers.active().pixmap().pixel(mid_x, mid_y),
        untouched,
        "the committed node's pixels stay — no revert ran"
    );
}

#[test]
fn a_lone_finger_brush_stroke_survives_the_duplicate_press_pass() {
    // The brush variant of the fourth report: the phantom CIRCLE (the
    // wet press dot) at the touch start, the line never following, no
    // node. The brush rides the wet-layer path (`StrokeWet`), so the
    // same pipeline is driven with the brush and a visible width: the
    // stroke must survive the duplicate press pass, cover the drag and
    // commit one node.
    let mut app = App::new_headless();
    app.tools.tool = Tool::Brush;
    app.tools.size = 6.0;
    app.tools.primary = Color32::RED;
    let ctx = egui::Context::default();
    let panel_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(300.0, 300.0));
    let baseline_nodes = app
        .layers
        .layer_nodes(app.layers.active_layer())
        .expect("the active layer exists")
        .len();
    let baseline_log = app.action_log.items().len();

    canvas_pass(&ctx, vec![], &mut app, panel_rect);
    canvas_pass(&ctx, vec![], &mut app, panel_rect);

    canvas_pass(
        &ctx,
        vec![press_at(Pos2::new(100.0, 100.0))],
        &mut app,
        panel_rect,
    );
    assert!(app.is_stroking, "the bare press pass started the stroke");

    canvas_pass(
        &ctx,
        vec![
            press_at(Pos2::new(100.0, 100.0)),
            touch(1, TouchPhase::Start, Pos2::new(100.0, 100.0)),
        ],
        &mut app,
        panel_rect,
    );
    assert!(
        app.is_stroking,
        "the duplicate press pass must not reset the in-flight stroke"
    );

    let mid = app.canvas_pos(app.canvas_rect(panel_rect), Pos2::new(120.0, 110.0));
    let (mid_x, mid_y) = (mid.x.floor() as u32, mid.y.floor() as u32);
    let untouched = app.layers.active().pixmap().pixel(mid_x, mid_y);
    let mut drag = Vec::new();
    for step in 1..=4u32 {
        let pos = Pos2::new(100.0 + 10.0 * step as f32, 100.0 + 5.0 * step as f32);
        drag.push(egui::Event::PointerMoved(pos));
        drag.push(touch(1, TouchPhase::Move, pos));
    }
    canvas_pass(&ctx, drag, &mut app, panel_rect);
    let painted = app.layers.active().pixmap().pixel(mid_x, mid_y);
    assert!(
        painted.is_some_and(|p| p.red() > 0),
        "the wet stroke covered the drag — the mid-drag pixel is painted"
    );
    assert_ne!(painted, untouched, "the drag really changed the pixel");

    canvas_pass(
        &ctx,
        vec![egui::Event::PointerButton {
            pos: Pos2::new(140.0, 120.0),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
        &mut app,
        panel_rect,
    );
    canvas_pass(
        &ctx,
        {
            let mut events = release_at(Pos2::new(140.0, 120.0));
            events.push(touch(1, TouchPhase::End, Pos2::new(140.0, 120.0)));
            events
        },
        &mut app,
        panel_rect,
    );
    assert_eq!(
        app.layers
            .layer_nodes(app.layers.active_layer())
            .expect("the active layer exists")
            .len(),
        baseline_nodes + 1,
        "the brush gesture committed exactly ONE node"
    );
    assert_eq!(
        app.action_log.items().len() - baseline_log,
        1,
        "exactly ONE Brush stroke row for the gesture"
    );
}
