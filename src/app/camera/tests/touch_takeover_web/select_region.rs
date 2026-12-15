//! The lone-finger REGION drags (rectangle + lasso) on the real
//! staggered pipeline: the owner's fifth report (2026-12-02) — the
//! duplicate press pass cancelled the drag the bare press pass had
//! started, so no marquee ever followed the finger. The drags must
//! survive the duplicate, follow the finger and apply on release.

use super::App;
use super::common::{canvas_pass, pointer_up, press_at, release_at, touch};
use crate::app::selection::SelectGesture;
use crate::selection::IRect;
use crate::tools::{SelectMode, Tool};
use eframe::egui::{self, Pos2, Rect, TouchPhase};

/// The rect region's tight pixel bounds for two drag corners (the same
/// floor(min)..ceil(max) rule [`crate::selection`] paints).
fn rect_bounds(a: Pos2, b: Pos2) -> IRect {
    let (min_x, max_x) = (a.x.min(b.x), a.x.max(b.x));
    let (min_y, max_y) = (a.y.min(b.y), a.y.max(b.y));
    IRect {
        x: min_x.floor() as i64,
        y: min_y.floor() as i64,
        w: (max_x.ceil() - min_x.floor()) as u32,
        h: (max_y.ceil() - min_y.floor()) as u32,
    }
}

#[test]
fn a_lone_finger_rect_select_drag_survives_the_duplicate_press_pass() {
    // The owner's fifth report 2026-12-02: on a phone, the RECTANGLE
    // selection drew no marquee and never produced a selection. The same
    // family as the pencil bug: the tap's touchstart pass is a press
    // DUPLICATE, and the Select handler answered it with
    // `cancel_select_gesture` — killing the region drag the browser's
    // real pointerdown pass had legitimately started one pass earlier
    // (the marquee never followed, the release committed nothing; the
    // wand still worked because it applies at press, not on a drag).
    let mut app = App::new_headless();
    app.tools.tool = Tool::Select;
    let ctx = egui::Context::default();
    let panel_rect = Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(300.0, 300.0));
    let baseline_log = app.action_log.items().len();
    let canvas_rect = app.canvas_rect(panel_rect);
    let a = app.canvas_pos(canvas_rect, Pos2::new(100.0, 100.0));
    let b = app.canvas_pos(canvas_rect, Pos2::new(180.0, 160.0));

    canvas_pass(&ctx, vec![], &mut app, panel_rect);
    canvas_pass(&ctx, vec![], &mut app, panel_rect);

    // The browser's REAL pointerdown: the region drag starts — its own
    // pass, before any touch evidence exists.
    canvas_pass(
        &ctx,
        vec![press_at(Pos2::new(100.0, 100.0))],
        &mut app,
        panel_rect,
    );
    assert!(
        matches!(app.select_gesture, SelectGesture::RectDrag { .. }),
        "the bare press pass started the rect drag"
    );

    // The touchstart pass: the emulated press is a duplicate — the drag
    // must SURVIVE it (pre-fix it was cancelled HERE, so the marquee
    // never followed the finger and no selection ever appeared).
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
        "the duplicate press pass must not cancel the region drag"
    );

    // The finger drags to the opposite corner; the marquee follows.
    canvas_pass(
        &ctx,
        vec![
            egui::Event::PointerMoved(Pos2::new(180.0, 160.0)),
            touch(1, TouchPhase::Move, Pos2::new(180.0, 160.0)),
        ],
        &mut app,
        panel_rect,
    );
    assert!(
        matches!(
            app.select_gesture,
            SelectGesture::RectDrag { current, .. } if current == b
        ),
        "the drag follows the finger"
    );

    // The lift: the pointerup pass applies the region, the touchend pass
    // (the emulated release) must not re-apply or deselect.
    canvas_pass(
        &ctx,
        vec![pointer_up(Pos2::new(180.0, 160.0))],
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
        matches!(app.select_gesture, SelectGesture::None),
        "the release ended the gesture"
    );
    assert_eq!(
        app.selection.bounds(),
        Some(rect_bounds(a, b)),
        "the dragged rect became the selection"
    );
    assert_eq!(
        app.action_log.items().len() - baseline_log,
        1,
        "exactly ONE Selection-replaced row per tap"
    );
}

#[test]
fn a_lone_finger_lasso_select_drag_survives_the_duplicate_press_pass() {
    // The fifth report's other broken mode: the LASSO selection on a
    // phone died the same death — the duplicate press pass cancelled the
    // freeform drag before it could collect a single point. The path
    // must survive, grow with the finger and apply on release.
    let mut app = App::new_headless();
    app.tools.tool = Tool::Select;
    app.tools.select_mode = SelectMode::Lasso;
    let ctx = egui::Context::default();
    let panel_rect = Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(300.0, 300.0));
    let baseline_log = app.action_log.items().len();

    canvas_pass(&ctx, vec![], &mut app, panel_rect);
    canvas_pass(&ctx, vec![], &mut app, panel_rect);

    // The bare press pass starts the lasso.
    canvas_pass(
        &ctx,
        vec![press_at(Pos2::new(60.0, 80.0))],
        &mut app,
        panel_rect,
    );
    assert!(
        matches!(app.select_gesture, SelectGesture::LassoDrag { .. }),
        "the bare press pass started the lasso drag"
    );

    // The duplicate press pass must not cancel it.
    canvas_pass(
        &ctx,
        vec![
            press_at(Pos2::new(60.0, 80.0)),
            touch(1, TouchPhase::Start, Pos2::new(60.0, 80.0)),
        ],
        &mut app,
        panel_rect,
    );
    assert!(
        matches!(app.select_gesture, SelectGesture::LassoDrag { .. }),
        "the duplicate press pass must not cancel the lasso drag"
    );

    // The finger sweeps a triangle; every frame's move feeds the path.
    let corners = [
        Pos2::new(160.0, 90.0),
        Pos2::new(150.0, 190.0),
        Pos2::new(70.0, 170.0),
    ];
    for corner in corners {
        canvas_pass(
            &ctx,
            vec![
                egui::Event::PointerMoved(corner),
                touch(1, TouchPhase::Move, corner),
            ],
            &mut app,
            panel_rect,
        );
    }
    assert!(
        matches!(
            app.select_gesture,
            SelectGesture::LassoDrag { ref points, .. } if points.len() >= 4
        ),
        "the path collected the drag points"
    );

    // The release closes the polygon and applies it; the emulated release
    // of the touchend must not deselect afterwards.
    canvas_pass(&ctx, vec![pointer_up(corners[2])], &mut app, panel_rect);
    canvas_pass(
        &ctx,
        {
            let mut events = release_at(corners[2]);
            events.push(touch(1, TouchPhase::End, corners[2]));
            events
        },
        &mut app,
        panel_rect,
    );
    assert!(
        matches!(app.select_gesture, SelectGesture::None),
        "the release ended the gesture"
    );
    assert!(
        app.selection.bounds().is_some(),
        "the closed lasso became a selection"
    );
    assert_eq!(
        app.action_log.items().len() - baseline_log,
        1,
        "exactly ONE Selection-replaced row per tap"
    );
}
