//! The lone-finger MOVE drag on the real staggered pipeline: a press
//! INSIDE the selection lifts the pixels on the bare press pass, the
//! duplicate press pass must not restore the lift mid-gesture, and the
//! release stamps the pixels and records ONE move node.

use super::App;
use super::common::{canvas_pass, pointer_up, press_at, release_at, touch};
use crate::app::selection::SelectGesture;
use crate::history_tree::ActionKind;
use crate::selection::{IRect, Region};
use crate::tools::Tool;
use eframe::egui::{self, Pos2, Rect, TouchPhase};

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
    let panel_rect = Rect::from_min_size(Pos2::ZERO, egui::Vec2::new(300.0, 300.0));
    let baseline_nodes = app
        .layers
        .layer_nodes(app.layers.active_layer())
        .expect("the active layer exists")
        .len();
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
        app.layers
            .layer_nodes(app.layers.active_layer())
            .expect("the active layer exists")
            .len(),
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
