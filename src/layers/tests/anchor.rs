//! The 2026-12-16 ANCHOR RESTORATION's tests (owner request: the 3×3
//! grid is basic resize functionality): the placement math
//! (`reanchored_origin` / `scaled_origin`), the anchored canvas resize
//! (the rect repositions, no layer is touched), the lazy fit at a moved
//! origin (still visually neutral, refires on a placement-only mismatch),
//! the crop's origin landing and the Image-mode plane scaling. The
//! resize/crop/pad pixel tests live in the sibling `resize.rs`.

use super::*;

use tiny_skia::Color;

#[test]
fn reanchored_origin_moves_the_rect_per_the_anchor() {
    // Grow 800×600 → 1000×800: top-left pins the rect's corner, center
    // re-centers it, bottom-right pins the opposite corner.
    let from = (800u32, 600u32);
    let to = (1000u32, 800u32);
    assert_eq!(
        reanchored_origin((0, 0), from, to, ResizeAnchor::TopLeft),
        (0, 0)
    );
    assert_eq!(
        reanchored_origin((0, 0), from, to, ResizeAnchor::Center),
        (-100, -100)
    );
    assert_eq!(
        reanchored_origin((0, 0), from, to, ResizeAnchor::BottomRight),
        (-200, -200)
    );
    assert_eq!(
        reanchored_origin((0, 0), from, to, ResizeAnchor::MiddleLeft),
        (0, -100)
    );

    // Shrink 800×600 → 400×300: the anchor picks the KEPT window.
    let shrink = (400u32, 300u32);
    assert_eq!(
        reanchored_origin((0, 0), from, shrink, ResizeAnchor::Center),
        (200, 150)
    );
    assert_eq!(
        reanchored_origin((0, 0), from, shrink, ResizeAnchor::TopRight),
        (400, 0)
    );
    assert_eq!(
        reanchored_origin((0, 0), from, shrink, ResizeAnchor::BottomCenter),
        (200, 300)
    );

    // An odd delta truncates toward zero (399/2 = 199, 299/2 = 149).
    assert_eq!(
        reanchored_origin((0, 0), from, (401, 301), ResizeAnchor::Center),
        (199, 149)
    );

    // Chained resizes compose: a center grow followed by a center shrink
    // of the same sizes returns the origin to where it started.
    assert_eq!(
        reanchored_origin(
            reanchored_origin((0, 0), from, to, ResizeAnchor::Center),
            to,
            from,
            ResizeAnchor::Center
        ),
        (0, 0)
    );
}

#[test]
fn scaled_origin_scales_the_plane_symmetrically() {
    // ×1.25 / ×1.33…: the same integer rounding as the layer sizes,
    // symmetric for negative plane coordinates.
    assert_eq!(
        scaled_origin((-100, -50), (800, 600), (1000, 800)),
        (-125, -67)
    );
    assert_eq!(scaled_origin((100, 50), (800, 600), (1000, 800)), (125, 67));
    assert_eq!(scaled_origin((0, 0), (800, 600), (1000, 800)), (0, 0));
}

#[test]
fn an_anchored_canvas_resize_repositions_and_touches_no_layer() {
    let mut stack = LayerStack::new(20, 10);
    stack.add_layer(20, 10);

    let origin = reanchored_origin((0, 0), (20, 10), (30, 15), ResizeAnchor::Center);
    stack.record_canvas_resize(
        (30, 15),
        origin,
        ResizeMode::Canvas,
        None,
        Some(ResizeAnchor::Center),
    );

    // The rect moved per the anchor (the odd half-delta truncates).
    assert_eq!(stack.canvas_size(), (30, 15));
    assert_eq!(stack.canvas_origin(), (-5, -2));

    // The node carries the choice AND the resolved placement.
    let node = stack
        .canvas_node(stack.canvas_head().expect("the resize node"))
        .expect("known node");
    let info = node.resize.expect("resize node");
    assert_eq!(info.anchor, Some(ResizeAnchor::Center));
    assert_eq!(node.pos, (-5, -2));
    assert_eq!(info.summary(), "canvas 20×10→30×15 (C)");

    // No layer changed: the pixels stay where they are on the plane.
    assert_eq!(
        stack
            .layer(0)
            .map(|l| (l.pixmap().width(), l.pixmap().height(), l.pos())),
        Some((20, 10, (0, 0)))
    );
}

#[test]
fn the_lazy_fit_repositions_to_a_moved_rect_without_changing_a_pixel() {
    // The anchor moved the canvas rect; the fit must still be visually
    // neutral — the composite before the fit equals the composite after
    // it, byte for byte (THE OWNER'S RULE, now at a moved origin).
    let mut stack = LayerStack::new(20, 10);
    let origin = reanchored_origin((0, 0), (20, 10), (30, 15), ResizeAnchor::Center);
    stack.record_canvas_resize(
        (30, 15),
        origin,
        ResizeMode::Canvas,
        None,
        Some(ResizeAnchor::Center),
    );
    let mut small = Pixmap::new(12, 6).expect("test pixmap");
    small.fill(Color::from_rgba8(200, 30, 40, 255));
    stack.active_mut().set_pixmap(small);
    let (ox, oy) = stack.canvas_origin();
    let mut before = Pixmap::new(30, 15).expect("test pixmap");
    composite(stack.stack(), &mut before, 0, 0, 30, 15, (ox, oy));

    assert!(stack.fit_active_to_canvas());
    assert_eq!(
        stack.active().pos(),
        (-5, -2),
        "the buffer sits on the rect"
    );

    let (ox, oy) = stack.canvas_origin();
    let mut after = Pixmap::new(30, 15).expect("test pixmap");
    composite(stack.stack(), &mut after, 0, 0, 30, 15, (ox, oy));
    assert_eq!(after.data(), before.data(), "the fit is visually neutral");
}

#[test]
fn the_fit_fires_again_when_only_the_placement_changed() {
    // A same-size jump to a node with a DIFFERENT origin: the buffer
    // already matches the canvas size, but it covers the WRONG rect —
    // the fit must still fire and stay visually neutral.
    let mut stack = LayerStack::new(20, 10);
    let first = reanchored_origin((0, 0), (20, 10), (30, 15), ResizeAnchor::Center);
    stack.record_canvas_resize(
        (30, 15),
        first,
        ResizeMode::Canvas,
        None,
        Some(ResizeAnchor::Center),
    );
    assert!(stack.fit_active_to_canvas(), "the first fit happens");

    // Two more resizes land the SAME 30×15 size at a DIFFERENT origin:
    // 30×15 → 25×12 (middle-left) → 30×15 (middle-right).
    let second = reanchored_origin(first, (30, 15), (25, 12), ResizeAnchor::MiddleLeft);
    stack.record_canvas_resize(
        (25, 12),
        second,
        ResizeMode::Canvas,
        None,
        Some(ResizeAnchor::MiddleLeft),
    );
    let third = reanchored_origin(second, (25, 12), (30, 15), ResizeAnchor::MiddleRight);
    stack.record_canvas_resize(
        (30, 15),
        third,
        ResizeMode::Canvas,
        None,
        Some(ResizeAnchor::MiddleRight),
    );
    assert_eq!(stack.canvas_size(), (30, 15));
    assert_ne!(stack.canvas_origin(), first, "same size, moved rect");

    let (ox, oy) = stack.canvas_origin();
    let mut before = Pixmap::new(30, 15).expect("test pixmap");
    composite(stack.stack(), &mut before, 0, 0, 30, 15, (ox, oy));

    assert!(
        stack.fit_active_to_canvas(),
        "the placement mismatch refits"
    );
    assert_eq!(stack.active().pos(), stack.canvas_origin());
    let (ox, oy) = stack.canvas_origin();
    let mut after = Pixmap::new(30, 15).expect("test pixmap");
    composite(stack.stack(), &mut after, 0, 0, 30, 15, (ox, oy));
    assert_eq!(after.data(), before.data(), "the refit is visually neutral");
}

#[test]
fn a_crop_after_an_anchored_resize_keeps_the_selected_plane_pixels() {
    let mut stack = LayerStack::new(20, 10);
    let origin = reanchored_origin((0, 0), (20, 10), (30, 15), ResizeAnchor::Center);
    stack.record_canvas_resize(
        (30, 15),
        origin,
        ResizeMode::Canvas,
        None,
        Some(ResizeAnchor::Center),
    );
    // Top half red, bottom half green.
    let mut pixmap = Pixmap::new(20, 10).expect("test pixmap");
    for y in 0..10u32 {
        for x in 0..20u32 {
            let color = if y < 5 {
                tiny_skia::ColorU8::from_rgba(255, 0, 0, 255)
            } else {
                tiny_skia::ColorU8::from_rgba(0, 200, 0, 255)
            };
            pixmap.pixels_mut()[(y * 20 + x) as usize] = color.premultiply();
        }
    }
    stack.active_mut().set_pixmap(pixmap);

    // The canvas-space rect (5,5)..(15,13) is the plane rect (0,3)..(10,11).
    stack.crop_all(5, 5, 10, 8);

    assert_eq!(stack.canvas_size(), (10, 8));
    assert_eq!(
        stack.canvas_origin(),
        (0, 3),
        "the origin lands on the rect"
    );
    // The painted pixmap was set on the ACTIVE layer (the initial
    // transparent one) — the crop re-anchors every layer identically.
    let active = stack.active_layer();
    let layer = stack.layer(active).expect("the layer");
    assert_eq!((layer.pixmap().width(), layer.pixmap().height()), (10, 8));
    assert_eq!(layer.pos(), (0, 3));
    // New row 0 = plane row 3 (red), new row 2 = plane row 5 (green).
    let top = layer.pixmap().pixel(0, 0).expect("in bounds").demultiply();
    assert_eq!((top.red(), top.green()), (255, 0));
    let bottom = layer.pixmap().pixel(0, 2).expect("in bounds").demultiply();
    assert_eq!((bottom.red(), bottom.green()), (0, 200));
    // The canvas node carries the moved origin (no anchor — a crop).
    let node = stack
        .canvas_node(stack.canvas_head().expect("the canvas node"))
        .expect("known node");
    assert_eq!(node.pos, (0, 3));
    assert_eq!(
        node.resize.expect("recorded").summary(),
        "canvas 30×15→10×8"
    );
}

#[test]
fn an_image_rescale_moves_a_fitted_layer_with_the_plane() {
    let mut stack = LayerStack::new(20, 10);
    let origin = reanchored_origin((0, 0), (20, 10), (30, 15), ResizeAnchor::Center);
    stack.record_canvas_resize(
        (30, 15),
        origin,
        ResizeMode::Canvas,
        None,
        Some(ResizeAnchor::Center),
    );
    assert!(stack.fit_active_to_canvas(), "the layer fits first");

    // The Image resize doubles the canvas; the plane scales with it —
    // the fitted layer stays glued to the canvas rect.
    let new_origin = scaled_origin((-5, -2), (30, 15), (60, 30));
    stack.record_canvas_resize(
        (60, 30),
        new_origin,
        ResizeMode::Image,
        Some(ResizeFilter::Bicubic),
        None,
    );
    stack.rescale_all_layers(30, 15, 60, 30, ResizeFilter::Bicubic);

    // The FITTED layer is the active one (the initial transparent layer
    // took the fit); the Image rescale moved it with the plane.
    let active = stack.active_layer();
    let layer = stack.layer(active).expect("the layer");
    assert_eq!((layer.pixmap().width(), layer.pixmap().height()), (60, 30));
    assert_eq!(layer.pos(), (-10, -4));
    assert_eq!(stack.canvas_origin(), (-10, -4));
    assert_eq!(
        layer.pos(),
        stack.canvas_origin(),
        "a fitted layer stays glued"
    );
    // The layer's resize node carries the moved placement.
    let head = stack.layer_head(active).expect("the layer's head");
    let node = stack
        .layer_nodes(active)
        .expect("nodes")
        .iter()
        .find(|n| n.id == head)
        .expect("node");
    assert_eq!(node.pos, (-10, -4));
}

#[test]
fn record_action_stamps_the_layer_s_current_plane_position() {
    let mut stack = LayerStack::new(20, 10);
    let origin = reanchored_origin((0, 0), (20, 10), (30, 15), ResizeAnchor::Center);
    stack.record_canvas_resize(
        (30, 15),
        origin,
        ResizeMode::Canvas,
        None,
        Some(ResizeAnchor::Center),
    );
    assert!(stack.fit_active_to_canvas());

    stack
        .record_action(ActionKind::Pencil, Color32::BLACK, None)
        .expect("recorded");
    let active = stack.active_layer();
    let head = stack.layer_head(active).expect("the layer's head");
    let node = stack
        .layer_nodes(active)
        .expect("nodes")
        .iter()
        .find(|n| n.id == head)
        .expect("node");
    assert_eq!(
        node.pos,
        (-5, -2),
        "the gesture node carries the fitted placement"
    );
}
