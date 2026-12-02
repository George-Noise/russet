//! The REAL eframe-web touch pipeline regressions (owner bug report
//! 2026-11-26, third pass: "nothing changed in my manual tests — a new
//! node is still created, the fill applies twice on a single finger's
//! touch"): the browser fires a tap's events STAGGERED — the REAL
//! `pointerdown` first (eframe-web's `install_pointerdown` handler runs
//! `runner.logic()` synchronously, so the press lands in a pass of its
//! own, BEFORE any Touch event exists), then the `touchstart` with its
//! EMULATED press (the web backend's first touch drives the pointer)
//! alongside the Touch events. The earlier takeover rounds tested the
//! single-pass shape (`touch_takeover.rs` — the native-winit pipeline),
//! which is why they stayed green while the phone kept failing: on the
//! real phone the first press paints in its OWN pass and the SECOND
//! (emulated) press re-fired stateless click tools — the double fill —
//! and the takeover's baseline (latched on the touch birth pass) came
//! one pass too late to cover the first press's node. These tests drive
//! the exact staggered stream through `draw_canvas`.

use super::super::App;
use crate::app::selection::SelectGesture;
use crate::history_tree::ActionKind;
use crate::selection::{IRect, Region};
use crate::tools::{SelectMode, Tool};
use eframe::egui::{self, Color32, PointerButton, Pos2, Rect, TouchPhase, Vec2};

/// One Touch event in the eframe-web shape (device 0, the only device the
/// web backend ever reports).
fn touch(id: u64, phase: TouchPhase, pos: Pos2) -> egui::Event {
    egui::Event::Touch {
        device_id: egui::TouchDeviceId(0),
        id: egui::TouchId::from(id),
        phase,
        pos,
        force: None,
    }
}

/// A primary pointer press at `pos` — both the browser's REAL
/// `pointerdown` (its own pass) and the touchstart's EMULATED press use
/// this shape.
fn press_at(pos: Pos2) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    }
}

/// The emulated release of a touchend (eframe-web pushes the release,
/// then `PointerGone`, then the Touch ends).
fn release_at(pos: Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerGone,
    ]
}

/// Runs ONE headless frame in the app's frame order hosting `draw_canvas`
/// in an immovable area — the full gesture → takeover → tool-dispatch
/// pipeline of a real frame.
fn canvas_pass(ctx: &egui::Context, events: Vec<egui::Event>, app: &mut App, panel_rect: Rect) {
    let input = egui::RawInput {
        time: None,
        events,
        ..Default::default()
    };
    let mut output = ctx.run_pass(input, |ctx| {
        egui::Area::new(egui::Id::unique("touch-web-test"))
            .movable(false)
            .fixed_pos(Pos2::ZERO)
            .show(ctx, |ui| app.draw_canvas(ui, panel_rect));
    });
    output.textures_delta.clear();
}

#[test]
fn a_lone_tap_fills_once() {
    // The owner's exact words: "the fill applies twice when touched with
    // one finger". The real web pipeline fires the fill TWICE on one tap —
    // once on the browser's real `pointerdown` (its own pass, no touch
    // evidence yet) and once on the touchstart's emulated press — because
    // a stateless click tool answers every primary-press pass. The dedupe
    // (the press while a touch is down, after a bare press was seen)
    // must leave exactly ONE fill per tap.
    let mut app = App::new_headless();
    app.tools.tool = Tool::Fill;
    app.tools.primary = Color32::RED;
    let ctx = egui::Context::default();
    let panel_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(300.0, 300.0));
    let baseline_nodes = app.layers.layer_nodes(0).expect("layer 0 exists").len();
    let baseline_log = app.action_log.items().len();
    let (probe_x, probe_y) = (100u32, 100u32);
    let untouched = app.layers.active().pixmap().pixel(probe_x, probe_y);

    canvas_pass(&ctx, vec![], &mut app, panel_rect);
    canvas_pass(&ctx, vec![], &mut app, panel_rect);

    // The browser's REAL pointerdown: an app pass with a press and NO
    // touch evidence — the tap's one and only dispatch.
    canvas_pass(
        &ctx,
        vec![press_at(Pos2::new(100.0, 100.0))],
        &mut app,
        panel_rect,
    );
    assert_ne!(
        app.layers.active().pixmap().pixel(probe_x, probe_y),
        untouched,
        "the tap's first press filled"
    );
    assert_eq!(
        app.layers.layer_nodes(0).expect("layer 0 exists").len(),
        baseline_nodes + 1,
        "the first press recorded its node"
    );

    // The touchstart pass: the emulated press rides along with the Touch
    // start — it must NOT fill again.
    canvas_pass(
        &ctx,
        vec![
            press_at(Pos2::new(100.0, 100.0)),
            touch(1, TouchPhase::Start, Pos2::new(100.0, 100.0)),
        ],
        &mut app,
        panel_rect,
    );
    assert_eq!(
        app.layers.layer_nodes(0).expect("layer 0 exists").len(),
        baseline_nodes + 1,
        "the emulated press did not fill a second time"
    );
    assert_eq!(
        app.action_log.items().len() - baseline_log,
        1,
        "exactly ONE Fill row per tap"
    );

    // The tap lifts (pointerup pass, then the touchend's emulated release
    // + PointerGone + the Touch end): the fill of a DELIBERATE lone tap
    // survives — node and log row both.
    canvas_pass(
        &ctx,
        vec![egui::Event::PointerButton {
            pos: Pos2::new(100.0, 100.0),
            button: PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
        &mut app,
        panel_rect,
    );
    canvas_pass(
        &ctx,
        {
            let mut events = release_at(Pos2::new(100.0, 100.0));
            events.push(touch(1, TouchPhase::End, Pos2::new(100.0, 100.0)));
            events
        },
        &mut app,
        panel_rect,
    );
    assert_eq!(
        app.layers.layer_nodes(0).expect("layer 0 exists").len(),
        baseline_nodes + 1,
        "a deliberate tap keeps its node"
    );

    // The NEXT tap fills again exactly once (the dedupe never leaks
    // across taps).
    canvas_pass(
        &ctx,
        vec![press_at(Pos2::new(150.0, 150.0))],
        &mut app,
        panel_rect,
    );
    canvas_pass(
        &ctx,
        vec![
            press_at(Pos2::new(150.0, 150.0)),
            touch(5, TouchPhase::Start, Pos2::new(150.0, 150.0)),
        ],
        &mut app,
        panel_rect,
    );
    assert_eq!(
        app.layers.layer_nodes(0).expect("layer 0 exists").len(),
        baseline_nodes + 2,
        "the second tap filled once more — still exactly one node per tap"
    );
}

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
    let baseline_nodes = app.layers.layer_nodes(0).expect("layer 0 exists").len();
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
        app.layers.layer_nodes(0).expect("layer 0 exists").len(),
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
    let baseline_nodes = app.layers.layer_nodes(0).expect("layer 0 exists").len();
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
            button: PointerButton::Primary,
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
        app.layers.layer_nodes(0).expect("layer 0 exists").len(),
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
    let baseline_nodes = app.layers.layer_nodes(0).expect("layer 0 exists").len();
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
            button: PointerButton::Primary,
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
        app.layers.layer_nodes(0).expect("layer 0 exists").len(),
        baseline_nodes + 1,
        "the brush gesture committed exactly ONE node"
    );
    assert_eq!(
        app.action_log.items().len() - baseline_log,
        1,
        "exactly ONE Brush stroke row for the gesture"
    );
}

#[test]
fn the_fill_of_the_first_press_pass_is_removed_too() {
    // The instant-tool class on the REAL pipeline: the fill fires (and
    // records its node) on the browser's pointerdown pass — BEFORE any
    // touch exists — so the takeover's baseline must be the ROLLING
    // pre-tap latch, not the touch-birth pass, or the node predates the
    // baseline and survives the revert (the owner's "extra nodes"
    // report).
    let mut app = App::new_headless();
    app.tools.tool = Tool::Fill;
    app.tools.primary = Color32::RED;
    let ctx = egui::Context::default();
    let panel_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(300.0, 300.0));
    let baseline = app.layers.head();
    let baseline_nodes = app.layers.layer_nodes(0).expect("layer 0 exists").len();
    let baseline_log = app.action_log.items().len();
    let (probe_x, probe_y) = (100u32, 100u32);
    let untouched = app.layers.active().pixmap().pixel(probe_x, probe_y);

    canvas_pass(&ctx, vec![], &mut app, panel_rect);
    canvas_pass(&ctx, vec![], &mut app, panel_rect);

    // Finger 1: the browser's real pointerdown pass — the fill floods and
    // records its node BEFORE the touch session exists.
    canvas_pass(
        &ctx,
        vec![press_at(Pos2::new(100.0, 100.0))],
        &mut app,
        panel_rect,
    );
    assert_eq!(
        app.layers.layer_nodes(0).expect("layer 0 exists").len(),
        baseline_nodes + 1,
        "the first press recorded its fill node"
    );

    // The touchstart pass (the duplicate press is suppressed — no second
    // fill even here).
    canvas_pass(
        &ctx,
        vec![
            press_at(Pos2::new(100.0, 100.0)),
            touch(1, TouchPhase::Start, Pos2::new(100.0, 100.0)),
        ],
        &mut app,
        panel_rect,
    );

    // Finger 2's pointerdown and touchstart: the takeover — the fill
    // node from BEFORE the touch existed must be REMOVED (the rolling
    // baseline covers it).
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
    assert_eq!(
        app.layers.head(),
        baseline,
        "the history returned to the pre-touch head"
    );
    assert_eq!(
        app.layers.layer_nodes(0).expect("layer 0 exists").len(),
        baseline_nodes,
        "the fill node created before the touch existed is gone — no fork"
    );
    assert_eq!(
        app.action_log.items().len(),
        baseline_log,
        "the fill's Tool Log row is gone too"
    );
    assert_eq!(
        app.layers.active().pixmap().pixel(probe_x, probe_y),
        untouched,
        "the flood is gone — nothing survives the gesture attempt"
    );
}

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

/// Fills a rect of the app's active layer with opaque black (the direct
/// pixel write the raster helpers would produce — the move-drag tests'
/// lift needs real pixels under the selection).
fn fill_layer_rect(app: &mut App, rect: IRect) {
    let black = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 255)
        .expect("opaque black is a valid premultiplied color");
    let layer = app.layers.active_mut().pixmap_mut();
    let stride = layer.width() as usize;
    for y in rect.y..rect.y + rect.h as i64 {
        for x in rect.x..rect.x + rect.w as i64 {
            layer.pixels_mut()[y as usize * stride + x as usize] = black;
        }
    }
}

/// The pointerup pass of a real tap lift (the browser's own pointerup —
/// the emulated touchend release rides `release_at`).
fn pointer_up(pos: Pos2) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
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
    let panel_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(300.0, 300.0));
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
    let panel_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(300.0, 300.0));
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

#[test]
fn a_lone_finger_move_select_drag_survives_the_duplicate_press_pass() {
    // The move drag rides the SAME cancel line: a press INSIDE the
    // selection lifts the pixels on the bare press pass, and the
    // duplicate press pass used to restore them mid-gesture (the move
    // died before it could follow the finger). The lift must survive the
    // duplicate, follow the drag and commit ONE move node.
    let mut app = App::new_headless();
    app.tools.tool = Tool::Select;
    let ctx = egui::Context::default();
    let panel_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(300.0, 300.0));
    let baseline_nodes = app.layers.layer_nodes(0).expect("layer 0 exists").len();
    let baseline_log = app.action_log.items().len();
    let canvas_rect = app.canvas_rect(panel_rect);
    let press = app.canvas_pos(canvas_rect, Pos2::new(100.0, 100.0));
    let to = app.canvas_pos(canvas_rect, Pos2::new(130.0, 120.0));
    let square = IRect {
        x: press.x.floor() as i64 - 10,
        y: press.y.floor() as i64 - 10,
        w: 20,
        h: 20,
    };
    fill_layer_rect(&mut app, square);
    app.selection.replace(
        Some(Region::Rect {
            a: Pos2::new(square.x as f32, square.y as f32),
            b: Pos2::new(
                (square.x + square.w as i64) as f32,
                (square.y + square.h as i64) as f32,
            ),
        }),
        app.canvas.width,
        app.canvas.height,
    );
    let offset = (
        (to.x - press.x).round() as i64,
        (to.y - press.y).round() as i64,
    );

    canvas_pass(&ctx, vec![], &mut app, panel_rect);
    canvas_pass(&ctx, vec![], &mut app, panel_rect);

    // The bare press pass inside the selection lifts the pixels.
    canvas_pass(
        &ctx,
        vec![press_at(Pos2::new(100.0, 100.0))],
        &mut app,
        panel_rect,
    );
    assert!(
        matches!(app.select_gesture, SelectGesture::MoveDrag { .. }),
        "the bare press pass started the move drag"
    );
    let lifted = app
        .layers
        .active()
        .pixmap()
        .pixel((square.x + 5) as u32, (square.y + 5) as u32)
        .expect("in-canvas pixel")
        .alpha();
    assert_eq!(lifted, 0, "the lift erased the selected pixels");

    // The duplicate press pass must not restore the lift.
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
        matches!(app.select_gesture, SelectGesture::MoveDrag { .. }),
        "the duplicate press pass must not cancel the move drag"
    );

    // The finger drags; the floating pixels follow as the overlay offset.
    canvas_pass(
        &ctx,
        vec![
            egui::Event::PointerMoved(Pos2::new(130.0, 120.0)),
            touch(1, TouchPhase::Move, Pos2::new(130.0, 120.0)),
        ],
        &mut app,
        panel_rect,
    );
    assert!(
        matches!(
            app.select_gesture,
            SelectGesture::MoveDrag { offset: o, .. } if o == offset
        ),
        "the drag carries the integer offset"
    );

    // The release stamps the pixels and records ONE move node; the
    // emulated touchend release must not re-commit.
    canvas_pass(
        &ctx,
        vec![pointer_up(Pos2::new(130.0, 120.0))],
        &mut app,
        panel_rect,
    );
    canvas_pass(
        &ctx,
        {
            let mut events = release_at(Pos2::new(130.0, 120.0));
            events.push(touch(1, TouchPhase::End, Pos2::new(130.0, 120.0)));
            events
        },
        &mut app,
        panel_rect,
    );
    assert!(
        matches!(app.select_gesture, SelectGesture::None),
        "the release ended the gesture"
    );
    let head = app.layers.head().expect("a recorded head");
    assert_eq!(
        app.layers.node(head).map(|node| node.kind),
        Some(ActionKind::Move),
        "ONE move node for the gesture"
    );
    assert_eq!(
        app.layers.layer_nodes(0).expect("layer 0 exists").len(),
        baseline_nodes + 1,
        "exactly one node was added"
    );
    assert_eq!(
        app.action_log.items().len() - baseline_log,
        1,
        "exactly ONE Selection-moved row"
    );
    let landed = app
        .layers
        .active()
        .pixmap()
        .pixel(
            (square.x + offset.0 + 5) as u32,
            (square.y + offset.1 + 5) as u32,
        )
        .expect("in-canvas pixel")
        .alpha();
    assert_eq!(landed, 255, "the pixels landed at the drag offset");
}

#[test]
fn a_lone_tap_wands_once() {
    // The Wand applies AT PRESS (no drag): the bare press pass floods,
    // and the duplicate press pass must not re-apply — the same
    // stateless-click rule the Fill tool dedupes (a second flood would
    // push a second Selection-replaced row per tap).
    let mut app = App::new_headless();
    app.tools.tool = Tool::Select;
    app.tools.select_mode = SelectMode::Wand;
    let ctx = egui::Context::default();
    let panel_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(300.0, 300.0));
    let baseline_log = app.action_log.items().len();

    canvas_pass(&ctx, vec![], &mut app, panel_rect);
    canvas_pass(&ctx, vec![], &mut app, panel_rect);

    canvas_pass(
        &ctx,
        vec![press_at(Pos2::new(100.0, 100.0))],
        &mut app,
        panel_rect,
    );
    assert!(
        app.selection.bounds().is_some(),
        "the bare press pass wanded the clicked band"
    );
    assert_eq!(
        app.action_log.items().len() - baseline_log,
        1,
        "ONE wand row"
    );

    // The duplicate press pass: no second flood, no second row.
    canvas_pass(
        &ctx,
        vec![
            press_at(Pos2::new(100.0, 100.0)),
            touch(1, TouchPhase::Start, Pos2::new(100.0, 100.0)),
        ],
        &mut app,
        panel_rect,
    );
    assert_eq!(
        app.action_log.items().len() - baseline_log,
        1,
        "the duplicate press must not re-wand"
    );

    // The lift passes change nothing further.
    canvas_pass(
        &ctx,
        vec![pointer_up(Pos2::new(100.0, 100.0))],
        &mut app,
        panel_rect,
    );
    canvas_pass(
        &ctx,
        {
            let mut events = release_at(Pos2::new(100.0, 100.0));
            events.push(touch(1, TouchPhase::End, Pos2::new(100.0, 100.0)));
            events
        },
        &mut app,
        panel_rect,
    );
    assert_eq!(
        app.action_log.items().len() - baseline_log,
        1,
        "exactly ONE wand row per tap"
    );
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
