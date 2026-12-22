//! The STATELESS CLICK tools on the real staggered pipeline: the Fill and
//! the Wand fire at PRESS, so the web pipeline's per-tap duplicate press
//! (the browser's real pointerdown pass + the touchstart's emulated
//! press) must answer exactly once per tap, and a takeover must revert
//! even the fill that fired BEFORE any touch existed.

use super::App;
use super::common::{canvas_pass, pointer_up, press_at, release_at, touch};
use crate::tools::{SelectMode, Tool};
use eframe::egui::{self, Color32, Pos2, Rect, TouchPhase, Vec2};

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
    let baseline_nodes = app
        .layers
        .layer_nodes(app.layers.active_layer())
        .expect("the active layer exists")
        .len();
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
        app.layers
            .layer_nodes(app.layers.active_layer())
            .expect("the active layer exists")
            .len(),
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
        app.layers
            .layer_nodes(app.layers.active_layer())
            .expect("the active layer exists")
            .len(),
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
        app.layers
            .layer_nodes(app.layers.active_layer())
            .expect("the active layer exists")
            .len(),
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
        app.layers
            .layer_nodes(app.layers.active_layer())
            .expect("the active layer exists")
            .len(),
        baseline_nodes + 2,
        "the second tap filled once more — still exactly one node per tap"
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
    let baseline_nodes = app
        .layers
        .layer_nodes(app.layers.active_layer())
        .expect("the active layer exists")
        .len();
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
        app.layers
            .layer_nodes(app.layers.active_layer())
            .expect("the active layer exists")
            .len(),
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
        app.layers
            .layer_nodes(app.layers.active_layer())
            .expect("the active layer exists")
            .len(),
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
