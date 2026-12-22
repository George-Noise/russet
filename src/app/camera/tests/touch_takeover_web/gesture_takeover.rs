//! The TWO-FINGER takeover regressions on the real staggered pipeline:
//! the second finger's landing reverts EVERYTHING the session painted
//! (no pixels, no node, no fork, no Tool Log row) for both the freehand
//! and the Select tool, and a fresh lone finger paints again afterwards.

use super::App;
use super::common::{canvas_pass, press_at, release_at, touch};
use crate::app::selection::SelectGesture;
use crate::tools::Tool;
use eframe::egui::{self, Color32, Pos2, Rect, TouchPhase, Vec2};

#[test]
fn a_two_finger_gesture_leaves_no_node_at_all() {
    // The owner's exact words: "with the pencil selected a new node is
    // still created, even though undo runs — no new node should happen at
    // all on web smartphones during a two-finger pan/zoom". The whole
    // staggered pipeline: pointerdown pass → touchstart pass → finger 2's
    // pointerdown pass → finger 2's touchstart pass (the takeover) →
    // gesture frames → lifts. Nothing may survive: no pixels, no node, no
    // Tool Log row.
    let mut app = App::new_headless();
    app.tools.tool = Tool::Pencil;
    app.tools.primary = Color32::RED;
    let ctx = egui::Context::default();
    let panel_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(300.0, 300.0));
    let baseline = app.layers.head();
    let baseline_nodes = app
        .layers
        .layer_nodes(app.layers.active_layer())
        .expect("the active layer exists")
        .len();
    let baseline_log = app.action_log.items().len();
    let dot = app.canvas_pos(app.canvas_rect(panel_rect), Pos2::new(100.0, 100.0));
    let (dot_x, dot_y) = (dot.x.floor() as u32, dot.y.floor() as u32);
    let untouched = app.layers.active().pixmap().pixel(dot_x, dot_y);

    canvas_pass(&ctx, vec![], &mut app, panel_rect);
    canvas_pass(&ctx, vec![], &mut app, panel_rect);

    // Finger 1: the browser's real pointerdown pass paints the pencil dot.
    canvas_pass(
        &ctx,
        vec![press_at(Pos2::new(100.0, 100.0))],
        &mut app,
        panel_rect,
    );
    assert!(app.is_stroking, "the first press started the stroke");
    assert_ne!(
        app.layers.active().pixmap().pixel(dot_x, dot_y),
        untouched,
        "the pencil dot painted"
    );

    // The touchstart pass (the emulated press is a duplicate — no double
    // dot, the stroke just continues — the owner's fourth report
    // 2026-11-26: the old dedupe reset the stroke HERE, orphaning the
    // press dot as a phantom mark no node ever recorded).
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
        "the duplicate press pass must not reset the lone finger's stroke"
    );

    // Finger 2's own pointerdown: an app pass while finger 1's touch is
    // down — no tool dispatch (its press is the session's duplicate).
    canvas_pass(
        &ctx,
        vec![press_at(Pos2::new(200.0, 200.0))],
        &mut app,
        panel_rect,
    );

    // Finger 2's touchstart: the takeover fires on the raw 1→2
    // transition — and leaves NOTHING.
    canvas_pass(
        &ctx,
        vec![
            press_at(Pos2::new(100.0, 100.0)),
            touch(2, TouchPhase::Start, Pos2::new(200.0, 200.0)),
        ],
        &mut app,
        panel_rect,
    );
    assert!(!app.is_stroking, "the takeover discarded the stroke");
    assert_eq!(
        app.layers.head(),
        baseline,
        "the history returned to the pre-touch head"
    );
    assert_eq!(
        app.layers
            .layer_nodes(app.layers.active_layer())
            .expect("the active layer exists")
            .len(),
        baseline_nodes,
        "NO node at all — not even an undone fork"
    );
    assert_eq!(
        app.action_log.items().len(),
        baseline_log,
        "no Tool Log row for the gesture attempt"
    );
    assert_eq!(
        app.layers.active().pixmap().pixel(dot_x, dot_y),
        untouched,
        "the pencil dot reverted"
    );

    // The gesture frames paint nothing and pan the view.
    canvas_pass(
        &ctx,
        vec![
            egui::Event::PointerMoved(Pos2::new(110.0, 104.0)),
            touch(1, TouchPhase::Move, Pos2::new(110.0, 104.0)),
            touch(2, TouchPhase::Move, Pos2::new(210.0, 204.0)),
        ],
        &mut app,
        panel_rect,
    );
    assert_eq!(
        app.layers.active().pixmap().pixel(dot_x, dot_y),
        untouched,
        "the gesture frames paint nothing"
    );

    // Both fingers lift (finger 2 first, finger 1 last): the session
    // ends, and a FRESH lone finger paints again.
    canvas_pass(
        &ctx,
        {
            let mut events = release_at(Pos2::new(210.0, 204.0));
            events.push(touch(2, TouchPhase::End, Pos2::new(210.0, 204.0)));
            events
        },
        &mut app,
        panel_rect,
    );
    canvas_pass(
        &ctx,
        {
            let mut events = release_at(Pos2::new(110.0, 104.0));
            events.push(touch(1, TouchPhase::End, Pos2::new(110.0, 104.0)));
            events
        },
        &mut app,
        panel_rect,
    );
    canvas_pass(
        &ctx,
        vec![press_at(Pos2::new(120.0, 120.0))],
        &mut app,
        panel_rect,
    );
    assert!(app.is_stroking, "a fresh lone finger paints again");
}

#[test]
fn a_two_finger_takeover_selects_nothing() {
    // The pan/zoom attempt under the Select tool: the region drag the
    // lone finger started dies at the second finger's landing (the touch
    // session is "panning" from that frame), and NOTHING gets selected —
    // no marquee commit on the leftover finger's release, no Tool Log
    // row. The cancel on a REAL pan/session is the behavior the duplicate
    // press must NOT lose.
    let mut app = App::new_headless();
    app.tools.tool = Tool::Select;
    let ctx = egui::Context::default();
    let panel_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(300.0, 300.0));
    let baseline_log = app.action_log.items().len();

    canvas_pass(&ctx, vec![], &mut app, panel_rect);
    canvas_pass(&ctx, vec![], &mut app, panel_rect);

    // Finger 1's bare press starts the rect drag.
    canvas_pass(
        &ctx,
        vec![press_at(Pos2::new(100.0, 100.0))],
        &mut app,
        panel_rect,
    );
    assert!(matches!(app.select_gesture, SelectGesture::RectDrag { .. }));

    // The touchstart pass: the duplicate press must not cancel (the drag
    // is still a lone-finger drag at this point).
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
        matches!(app.select_gesture, SelectGesture::RectDrag { .. }),
        "the lone-finger drag survives the duplicate press"
    );

    // Finger 2's pointerdown pass, then its touchstart: the takeover
    // fires and the session turns "panning" — the select gesture is
    // cancelled from THIS frame.
    canvas_pass(
        &ctx,
        vec![press_at(Pos2::new(200.0, 200.0))],
        &mut app,
        panel_rect,
    );
    canvas_pass(
        &ctx,
        vec![
            press_at(Pos2::new(100.0, 100.0)),
            touch(2, TouchPhase::Start, Pos2::new(200.0, 200.0)),
        ],
        &mut app,
        panel_rect,
    );
    assert!(
        matches!(app.select_gesture, SelectGesture::None),
        "the takeover cancelled the region gesture"
    );

    // The gesture frames select nothing; the leftover finger's release
    // commits nothing.
    canvas_pass(
        &ctx,
        vec![
            egui::Event::PointerMoved(Pos2::new(180.0, 160.0)),
            touch(1, TouchPhase::Move, Pos2::new(180.0, 160.0)),
            touch(2, TouchPhase::Move, Pos2::new(210.0, 210.0)),
        ],
        &mut app,
        panel_rect,
    );
    canvas_pass(
        &ctx,
        {
            let mut events = release_at(Pos2::new(210.0, 210.0));
            events.push(touch(2, TouchPhase::End, Pos2::new(210.0, 210.0)));
            events
        },
        &mut app,
        panel_rect,
    );
    canvas_pass(
        &ctx,
        {
            let mut events = release_at(Pos2::new(180.0, 160.0));
            events.push(touch(1, TouchPhase::End, Pos2::new(180.0, 160.0)));
            events
        },
        &mut app,
        panel_rect,
    );
    assert!(
        app.selection.bounds().is_none(),
        "a pan/zoom attempt leaves NO selection"
    );
    assert_eq!(
        app.action_log.items().len(),
        baseline_log,
        "no Tool Log row for the gesture attempt"
    );
}
