//! Resize half of the layers tests: the crop/pad offsets, the resampling,
//! and the 2026-12-16 size model's pieces — the canvas's own resize-only
//! tree, the size derived from its head, the Image-mode per-layer rescale
//! and the LAZY FIT (the draw gate). The codec tests live in the sibling
//! `snapshot.rs`, the blending in `composite.rs`.

use super::*;

use tiny_skia::Color;

fn filled_pixmap(width: u32, height: u32, color: Color) -> Pixmap {
    let mut pixmap = Pixmap::new(width, height).expect("test pixmap");
    pixmap.fill(color);
    pixmap
}

#[test]
fn fit_copy_at_shifts_the_content_by_the_offset_and_pads_transparent() {
    // A 2×2 opaque red square into a 4×4 buffer at offset (1, 1).
    let src = filled_pixmap(2, 2, Color::from_rgba8(255, 0, 0, 255));

    let out = fit_copy_at(&src, 4, 4, 1, 1);
    assert_eq!(out.width(), 4);
    assert_eq!(out.height(), 4);
    let inside = out.pixel(1, 1).expect("in bounds").demultiply();
    assert_eq!((inside.red(), inside.alpha()), (255, 255));
    let padding = out.pixel(0, 0).expect("in bounds");
    assert_eq!(padding.alpha(), 0, "the padding stays transparent");

    // A NEGATIVE offset crops from the left/top: offset (−1, −1) shows the
    // source pixel (1, 1) at the destination origin.
    let cropped = fit_copy_at(&src, 1, 1, -1, -1);
    let corner = cropped.pixel(0, 0).expect("in bounds").demultiply();
    assert_eq!((corner.red(), corner.alpha()), (255, 255));

    // The zero-offset case is the plain top-left crop/pad.
    let top_left = fit_copy_at(&src, 3, 3, 0, 0);
    let first = top_left.pixel(0, 0).expect("in bounds").demultiply();
    assert_eq!((first.red(), first.alpha()), (255, 255));
    let pad = top_left.pixel(2, 2).expect("in bounds");
    assert_eq!(pad.alpha(), 0);
}

#[test]
fn rescale_nearest_neighbor_duplicates_pixels_exactly() {
    // A 2×2 checkerboard: red / transparent on the first row, swapped on
    // the second. Nearest-neighbor upscale ×2 duplicates each pixel.
    let mut src = Pixmap::new(2, 2).expect("test pixmap");
    src.pixels_mut()[0] = tiny_skia::ColorU8::from_rgba(255, 0, 0, 255).premultiply();
    src.pixels_mut()[1] = tiny_skia::ColorU8::from_rgba(0, 0, 0, 0).premultiply();
    src.pixels_mut()[2] = tiny_skia::ColorU8::from_rgba(0, 0, 0, 0).premultiply();
    src.pixels_mut()[3] = tiny_skia::ColorU8::from_rgba(0, 255, 0, 255).premultiply();

    let out = rescale(&src, ResizeFilter::Nearest, 4, 4);
    assert_eq!(out.width(), 4);
    assert_eq!(out.height(), 4);
    // Row 0 duplicates the source row 0: red red transparent transparent.
    let red = out.pixel(0, 0).expect("in bounds").demultiply();
    assert_eq!((red.red(), red.alpha()), (255, 255));
    let red_again = out.pixel(1, 0).expect("in bounds").demultiply();
    assert_eq!((red_again.red(), red_again.alpha()), (255, 255));
    let clear = out.pixel(2, 0).expect("in bounds");
    assert_eq!(clear.alpha(), 0);
    // Row 3 duplicates the source row 1: transparent until the green pixel.
    let bottom_clear = out.pixel(1, 3).expect("in bounds");
    assert_eq!(bottom_clear.alpha(), 0);
    let green = out.pixel(3, 3).expect("in bounds").demultiply();
    assert_eq!((green.green(), green.alpha()), (255, 255));
}

#[test]
fn rescale_keeps_a_same_size_request_bit_exact() {
    let src = filled_pixmap(7, 5, Color::from_rgba8(10, 200, 30, 128));

    let out = rescale(&src, ResizeFilter::Lanczos3, 7, 5);

    assert_eq!(out.data(), src.data(), "×1.0 rescale is a clone");
}

#[test]
fn scaled_layer_size_rounds_proportionally_and_never_hits_zero() {
    // The canvas doubles: a half-canvas layer doubles too.
    assert_eq!(
        scaled_layer_size(400, 300, 800, 600, 1600, 1200),
        (800, 600)
    );
    // A non-canvas-sized layer follows the same factor.
    assert_eq!(scaled_layer_size(100, 50, 800, 600, 1600, 1200), (200, 100));
    // Asymmetric factor, rounding: 33 × 3/2 = 49.5 → 50.
    assert_eq!(scaled_layer_size(33, 7, 2, 2, 3, 3), (50, 11));
    // A degenerate target never yields a zero dimension.
    assert_eq!(scaled_layer_size(1, 1, 1, 1, 1, 1), (1, 1));
}

#[test]
fn a_canvas_resize_records_one_node_in_the_canvas_tree_only() {
    let mut stack = LayerStack::new(20, 10);
    stack.add_layer(20, 10);

    let (from_w, from_h) =
        stack.record_canvas_resize((30, 15), (0, 0), ResizeMode::Canvas, None, None);

    assert_eq!((from_w, from_h), (20, 10), "the record reads the old size");
    assert_eq!(stack.canvas_size(), (30, 15), "the size IS the head's");
    // The canvas's tree grew by exactly ONE resize node; the canvas's
    // tree is the SIZE's personal history — nothing else landed there
    // and NO layer tree was touched (owner request 2026-12-16).
    assert_eq!(stack.canvas_layout().rows.len(), 2);
    let id = stack.canvas_head().expect("the resize node");
    let node = stack.canvas_node(id).expect("known node");
    assert_eq!(node.kind, ActionKind::Resize);
    let info = node.resize.expect("resize node carries the choices");
    assert_eq!(info.mode, ResizeMode::Canvas);
    assert_eq!(info.filter, None);
    assert_eq!((info.from_w, info.from_h), (20, 10));
    assert_eq!((info.to_w, info.to_h), (30, 15));
    assert_eq!(info.summary(), "canvas 20×10→30×15");
    assert_eq!(stack.layer_nodes(0).map(|nodes| nodes.len()), Some(1));
    assert_eq!(stack.layer_nodes(1).map(|nodes| nodes.len()), Some(1));
    assert_eq!(
        stack
            .layer(0)
            .map(|l| (l.pixmap().width(), l.pixmap().height())),
        Some((20, 10)),
        "a Canvas-mode resize touches no layer buffer"
    );
    assert_eq!(
        stack
            .layer(1)
            .map(|l| (l.pixmap().width(), l.pixmap().height())),
        Some((20, 10))
    );
}

#[test]
fn the_canvas_size_derives_from_the_head_and_a_jump_follows_the_node() {
    let mut stack = LayerStack::new(20, 10);

    stack.record_canvas_resize((30, 15), (0, 0), ResizeMode::Canvas, None, None);
    stack.record_canvas_resize((50, 25), (0, 0), ResizeMode::Canvas, None, None);
    assert_eq!(stack.canvas_size(), (50, 25));

    // Jumping back to the FIRST resize node: the canvas is 30×15 again —
    // and nothing else happened (the layers stay where they are).
    let first_id = stack
        .canvas_layout()
        .rows
        .iter()
        .find(|row| {
            stack.canvas_node(row.id).is_some_and(|n| {
                n.resize
                    .is_some_and(|info| (info.to_w, info.to_h) == (30, 15))
            })
        })
        .map(|row| row.id)
        .expect("the first resize node");
    assert_eq!(stack.canvas_jump_to(first_id), Some((30, 15)));
    assert_eq!(stack.canvas_size(), (30, 15));

    // Jumping to the Start root: the document's INITIAL size.
    assert_eq!(stack.canvas_jump_to(2), Some((20, 10)));
    assert_eq!(stack.canvas_size(), (20, 10));
    assert_eq!(stack.canvas_initial_size(), (20, 10));
    assert!(!stack.canvas_jump_to(999).is_some(), "unknown node refused");
}

#[test]
fn an_image_mode_rescale_scales_every_layer_and_names_the_filter() {
    let mut stack = LayerStack::new(20, 10);
    let added = stack.add_layer(20, 10);

    // The canvas's own node first (the caller's order), then the layers.
    let (old_w, old_h) = stack.record_canvas_resize(
        (40, 20),
        (0, 0),
        ResizeMode::Image,
        Some(ResizeFilter::Nearest),
        None,
    );
    stack.rescale_all_layers(old_w, old_h, 40, 20, ResizeFilter::Nearest);

    // A layer at the canvas size lands exactly on the target.
    assert_eq!(stack.layer(0).map(|l| l.pixmap().width()), Some(40));
    assert_eq!(stack.layer(added).map(|l| l.pixmap().width()), Some(40));
    // The canvas's node carries the Image mode + the filter; each layer's
    // own node carries its own rescale with the same filter.
    let canvas_node = stack
        .canvas_node(stack.canvas_head().expect("the canvas node"))
        .expect("known node");
    assert_eq!(
        canvas_node.resize.expect("recorded").summary(),
        "image 20×10→40×20 (nearest neighbor)"
    );
    let node = stack.layer_nodes(added).expect("nodes")[1].clone();
    assert_eq!(node.kind, ActionKind::Resize);
    let info = node.resize.expect("resize node carries the choices");
    assert_eq!(info.mode, ResizeMode::Image);
    assert_eq!(info.filter, Some(ResizeFilter::Nearest));
    assert_eq!(info.summary(), "image 20×10→40×20 (nearest neighbor)");
}

#[test]
fn a_layer_restore_moves_the_layer_only_the_canvas_stays() {
    // The 2026-12-16 repeal: restoring an old node restores its NATIVE
    // size and the CANVAS is never touched (the former bottom-layer rule
    // is gone). The model's part: undo on the layer's tree moves the head
    // while `canvas_size` stays wherever the canvas's tree says.
    let mut stack = LayerStack::new(20, 10);
    stack
        .record_action(ActionKind::Pencil, Color32::BLACK, None)
        .expect("encoded");
    stack.record_canvas_resize((40, 20), (0, 0), ResizeMode::Canvas, None, None);

    assert!(stack.undo(), "the layer's undo reaches its own Start root");
    assert_eq!(
        stack.canvas_size(),
        (40, 20),
        "the canvas tree is independent"
    );
}

#[test]
fn fit_active_to_canvas_pads_and_crops_top_left_and_records_a_layer_node() {
    let mut stack = LayerStack::new(30, 30);
    // The active layer is SMALLER than the canvas: the fit pads it.
    stack
        .active_mut()
        .set_pixmap(filled_pixmap(10, 8, Color::from_rgba8(255, 0, 0, 255)));

    assert!(stack.fit_active_to_canvas(), "a mismatched layer fits");

    let fitted = stack.active();
    assert_eq!(
        (fitted.pixmap().width(), fitted.pixmap().height()),
        (30, 30)
    );
    let inside = fitted.pixmap().pixel(5, 5).expect("in bounds").demultiply();
    assert_eq!((inside.red(), inside.alpha()), (255, 255));
    let pad = fitted.pixmap().pixel(25, 25).expect("in bounds");
    assert_eq!(pad.alpha(), 0, "top-left anchored: padding right/bottom");
    // The fit belongs to the ACTIVE layer (the initial transparent one —
    // the small buffer was set on it).
    let active = stack.active_layer();
    let node = stack.layer_nodes(active).expect("nodes")[1].clone();
    assert_eq!(
        node.resize.expect("recorded").summary(),
        "canvas 10×8→30×30",
        "the lazy fit carries no filter detail (its top-left geometry is the model's law)"
    );
    // The canvas's own tree did NOT grow — the fit belongs to the LAYER.
    assert_eq!(stack.canvas_layout().rows.len(), 1);

    // A second fit is a no-op: the layer already matches (no double node).
    assert!(!stack.fit_active_to_canvas());
    assert_eq!(stack.layer_nodes(active).map(|nodes| nodes.len()), Some(2));

    // A BIGGER-than-canvas layer crops from the top-left (the padded
    // columns/rows past the canvas were never visible).
    stack
        .active_mut()
        .set_pixmap(filled_pixmap(40, 20, Color::from_rgba8(0, 0, 255, 255)));
    assert!(stack.fit_active_to_canvas());
    let fitted = stack.active();
    assert_eq!(
        (fitted.pixmap().width(), fitted.pixmap().height()),
        (30, 30)
    );
    let node = stack.layer_nodes(active).expect("nodes")[2].clone();
    assert_eq!(
        node.resize.expect("recorded").summary(),
        "canvas 40×20→30×30"
    );
}

#[test]
fn the_lazy_fit_never_changes_a_visible_pixel() {
    // THE OWNER'S RULE (owner request 2026-12-16: "so that visually
    // nothing changes on the canvas"): the composite of the stack before
    // the fit equals the composite after it, byte for byte — the padded
    // area is transparent (what showed through) and the cropped area was
    // clipped anyway (never visible).
    let mut stack = LayerStack::new(20, 10);
    let mut small = Pixmap::new(12, 6).expect("test pixmap");
    small.fill(Color::from_rgba8(200, 30, 40, 255));
    stack.active_mut().set_pixmap(small);
    // The display buffer: the PRE-fit composite.
    let mut before = Pixmap::new(20, 10).expect("test pixmap");
    composite(stack.stack(), &mut before, 0, 0, 20, 10, (0, 0));

    assert!(stack.fit_active_to_canvas());

    let mut after = Pixmap::new(20, 10).expect("test pixmap");
    composite(stack.stack(), &mut after, 0, 0, 20, 10, (0, 0));
    assert_eq!(
        after.data(),
        before.data(),
        "the fit is visually neutral at (0,0)"
    );
}

#[test]
fn a_crop_resizes_the_canvas_and_records_its_own_node() {
    let mut stack = LayerStack::new(30, 30);
    stack.add_layer(30, 30);

    stack.crop_all(5, 5, 10, 8);

    // Every layer cropped to the rect (its own crop nodes), the canvas is
    // the rect's size, and the canvas's tree carries that change as ONE
    // resize node without detail (the geometry lives in the crop nodes).
    assert_eq!(stack.canvas_size(), (10, 8));
    assert_eq!(stack.canvas_layout().rows.len(), 2);
    let node = stack
        .canvas_node(stack.canvas_head().expect("the canvas node"))
        .expect("known node");
    assert_eq!(
        node.resize.expect("recorded").summary(),
        "canvas 30×30→10×8",
        "no filter — no detail suffix"
    );
    assert_eq!(stack.layer_nodes(0).map(|nodes| nodes.len()), Some(2));
}

#[test]
fn canvas_undo_redo_steps_the_resize_only_tree_without_touching_layers() {
    // The canvas-row undo/redo (owner request 2026-12-17): one node back
    // and forward on the CANVAS tree only — the size AND the placement
    // follow the head, no layer's buffer or tree ever moves.
    let mut stack = LayerStack::new(64, 48);
    stack.add_layer(64, 48);

    assert!(
        !stack.canvas_can_undo(),
        "the Start root has nothing to undo"
    );
    assert!(!stack.canvas_can_redo(), "nothing to redo either");

    stack.record_canvas_resize((100, 80), (-18, -16), ResizeMode::Canvas, None, None);
    stack.record_canvas_resize((200, 160), (-68, -56), ResizeMode::Canvas, None, None);
    assert_eq!(stack.canvas_size(), (200, 160));
    assert!(stack.canvas_can_undo());

    assert!(stack.canvas_undo());
    assert_eq!(stack.canvas_size(), (100, 80), "the size follows the head");
    assert_eq!(
        stack.canvas_origin(),
        (-18, -16),
        "the placement follows the head too"
    );
    assert!(stack.canvas_can_undo(), "one more resize below");
    assert!(stack.canvas_can_redo());

    assert!(stack.canvas_undo());
    assert_eq!(stack.canvas_size(), (64, 48), "back at the Start root");
    assert_eq!(stack.canvas_origin(), (0, 0));
    assert!(!stack.canvas_can_undo(), "the Start root again");
    assert!(stack.canvas_can_redo());

    assert!(stack.canvas_redo());
    assert_eq!(stack.canvas_size(), (100, 80), "the last-left-branch redo");
    assert_eq!(stack.canvas_origin(), (-18, -16));

    // The layers were NEVER recalculated: both buffers keep their native
    // size and both trees keep their Start root only.
    for index in 0..stack.count() {
        assert_eq!(
            stack
                .layer(index)
                .map(|l| (l.pixmap().width(), l.pixmap().height())),
            Some((64, 48)),
            "layer {index} keeps its native buffer"
        );
        assert_eq!(stack.layer_nodes(index).map(|nodes| nodes.len()), Some(1));
    }
    assert_eq!(
        stack.canvas_layout().rows.len(),
        3,
        "the canvas tree: Start + two resizes"
    );
}
