use super::*;

use eframe::egui::Color32;
use tiny_skia::Color;

// The snapshot-codec, composite, merge and resize assertions live in
// their own topic files (the ~300-line test guard).
mod anchor;
mod composite;
mod merge;
mod resize;
mod snapshot;

fn pixmap(width: u32, height: u32) -> Pixmap {
    Pixmap::new(width, height).expect("test pixmap")
}

fn filled_pixmap(width: u32, height: u32, color: Color) -> Pixmap {
    let mut pixmap = pixmap(width, height);
    pixmap.fill(color);
    pixmap
}

#[test]
fn a_new_stack_starts_with_a_white_background_and_a_transparent_active_layer() {
    let mut stack = LayerStack::new(64, 48);

    // Two layers (owner request 2026-12-22): the white Background at the
    // bottom, the transparent "Layer 1" above it — and the transparent
    // one is the ACTIVE layer, so the first stroke lands on it.
    assert_eq!(stack.count(), 2);
    let background = stack.layer(0).expect("the Background exists");
    assert_eq!(background.name(), "Background");
    assert!(background.visible());
    assert_eq!(background.opacity(), 100);
    assert_eq!(background.pos(), (0, 0));
    assert_eq!(background.pixmap().width(), 64);
    assert_eq!(background.pixmap().height(), 48);
    assert!(
        background.pixmap().data().iter().all(|&byte| byte == 255),
        "the Background is filled white"
    );
    let layer = stack.layer(1).expect("Layer 1 exists");
    assert_eq!(layer.name(), "Layer 1");
    assert!(layer.visible());
    assert!(
        layer.pixmap().data().iter().all(|&byte| byte == 0),
        "the top layer starts fully transparent"
    );
    assert_eq!(
        stack.active_layer(),
        1,
        "the transparent layer starts selected"
    );
    assert_eq!(stack.head(), Some(3), "the active layer's tree head");
    assert_eq!(
        stack.layer_nodes(0).expect("the Background's tree")[0].kind,
        ActionKind::Start,
        "the Background's Start root took id 1"
    );
    assert_eq!(
        stack.node(3).map(|node| node.kind),
        Some(ActionKind::Start),
        "Layer 1's Start root took id 3"
    );
    assert_eq!(
        stack.next_node_id(),
        4,
        "the Background's, the canvas's and Layer 1's Start roots took ids 1, 2 and 3"
    );
    assert!(!stack.can_undo());
    assert_eq!(
        stack.canvas_size(),
        (64, 48),
        "the canvas starts at the document size"
    );
    assert_eq!(stack.canvas_head(), Some(2), "the canvas tree's Start root");
    assert_eq!(
        stack.canvas_layout().rows.len(),
        1,
        "the canvas tree starts with the Start root only"
    );

    let added = stack.add_layer(64, 48);
    assert_eq!(added, 2, "the added layer lands on top");
    assert!(
        stack
            .layer(added)
            .is_some_and(|layer| layer.pixmap().data().iter().all(|&byte| byte == 0)),
        "a layer added later stays fully transparent"
    );
}

#[test]
fn every_layer_starts_fully_opaque_and_set_opacity_edits_the_state() {
    let mut stack = LayerStack::new(32, 32);
    stack.add_layer(32, 32);

    assert_eq!(
        stack.layer(0).expect("the Background exists").opacity(),
        100,
        "the Background is fully opaque"
    );
    assert_eq!(
        stack.layer(1).expect("the initial top layer").opacity(),
        100,
        "the initial top layer is fully opaque too"
    );

    stack.set_opacity(1, 42);
    assert_eq!(
        stack.layer(1).expect("the initial top layer").opacity(),
        42,
        "set_opacity edits the layer's slider state"
    );
    assert_eq!(
        stack.layer(0).expect("the Background exists").opacity(),
        100,
        "the other layer's opacity is untouched"
    );

    // Out-of-range and unknown indices are silent no-ops (the slider
    // only ever passes valid ones; clamping lives in the widget range).
    stack.set_opacity(9, 0);
    stack.set_opacity(usize::MAX, 0);
    assert_eq!(
        stack.layer(0).expect("the Background exists").opacity(),
        100
    );
    assert_eq!(stack.layer(1).expect("the initial top layer").opacity(), 42);
}

#[test]
fn recorded_ids_stay_unique_across_layers() {
    let mut stack = LayerStack::new(32, 32);

    let first = stack
        .record_action(ActionKind::Pencil, Color32::BLACK, None)
        .expect("encoded");
    let added = stack.add_layer(32, 32);
    let second = stack
        .record_action(ActionKind::Brush, Color32::RED, None)
        .expect("encoded");

    assert_eq!(
        first, 4,
        "the Background's, the canvas's and Layer 1's Start roots took 1, 2 and 3"
    );
    assert_eq!(added, 2, "the new layer becomes active");
    assert_eq!(second, 6, "the new layer's Start root took id 5");
    assert_eq!(stack.layer_nodes(0).map(|nodes| nodes.len()), Some(1));
    assert_eq!(
        stack.layer_nodes(1).map(|nodes| nodes.len()),
        Some(2),
        "the first gesture landed on the active transparent layer"
    );
    assert_eq!(stack.layer_nodes(2).map(|nodes| nodes.len()), Some(2));
    assert_ne!(stack.layer_head(1), stack.layer_head(2));
}

#[test]
fn a_two_color_gesture_stores_both_colors_on_its_node() {
    let mut stack = LayerStack::new(32, 32);

    let shape = stack
        .record_action(
            ActionKind::Shape(crate::tools::ShapeKind::Rectangle),
            Color32::RED,
            Some(Color32::BLUE),
        )
        .expect("encoded");
    let stroke = stack
        .record_action(ActionKind::Pencil, Color32::GREEN, None)
        .expect("encoded");

    let node = stack.node(shape).expect("known node");
    assert_eq!(node.color, Color32::RED, "the outline rides in `color`");
    assert_eq!(
        node.color2,
        Some(Color32::BLUE),
        "the fill rides in `color2`"
    );
    assert_eq!(
        stack.node(stroke).map(|node| node.color2),
        Some(None),
        "a single-color gesture carries no second color"
    );
}

#[test]
fn undo_redo_and_jump_restore_the_snapshotted_pixels() {
    let initial = filled_pixmap(16, 16, Color::from_rgba8(255, 0, 0, 255));
    let mut stack = LayerStack::with_root(initial.clone());
    stack
        .active_mut()
        .pixmap_mut()
        .fill(Color::from_rgba8(0, 0, 255, 255));

    stack
        .record_action(ActionKind::Pencil, Color32::BLACK, None)
        .expect("encoded");

    assert!(stack.undo());
    let head = stack.head().expect("Start root");
    let restored = decode_snapshot(&stack.node(head).expect("known").snapshot).expect("decodes");
    assert_eq!(
        restored.data(),
        initial.data(),
        "undo shows the Start canvas"
    );

    assert!(stack.redo());
    let head = stack.head().expect("stroke node");
    let restored = decode_snapshot(&stack.node(head).expect("known").snapshot).expect("decodes");
    assert!(restored.data().iter().all(|&byte| byte == 0 || byte == 255));

    assert!(!stack.jump_to(999), "unknown node refused");
}

#[test]
fn add_remove_layers_keeps_the_active_layer_sane() {
    let mut stack = LayerStack::new(16, 16);
    stack.add_layer(16, 16);
    stack.add_layer(16, 16);
    assert_eq!(stack.count(), 4);
    assert_eq!(stack.active_layer(), 3);

    // Removing a layer below the active one shifts the index.
    assert!(stack.remove_layer(0));
    assert_eq!(stack.count(), 3);
    assert_eq!(stack.active_layer(), 2);

    // Removing the active layer clamps to the last one.
    assert!(stack.remove_layer(2));
    assert_eq!(stack.count(), 2);
    assert_eq!(stack.active_layer(), 1);

    // The last layer is refused.
    assert!(stack.remove_layer(1));
    assert_eq!(stack.count(), 1);
    assert_eq!(stack.active_layer(), 0);
    assert!(!stack.remove_layer(0));
    assert_eq!(stack.count(), 1);
}

#[test]
fn move_layer_reorders_the_composite_and_follows_the_active() {
    let mut stack = LayerStack::new(16, 16);
    stack.add_layer(16, 16);
    stack.set_active_layer(0);
    let bottom_name = stack.active_layer_name().to_string();

    // "Up" (delta +1) moves the bottom layer one step later in the
    // composite; the active index follows its layer.
    stack.move_layer(0, 1);
    assert_eq!(
        stack.layer(1).map(Layer::name),
        Some(bottom_name.as_str()),
        "the former bottom layer moved up one step"
    );
    assert_eq!(stack.active_layer(), 1, "the active layer follows itself");

    // A second step lands it on top, still followed.
    stack.move_layer(1, 1);
    assert_eq!(
        stack.layer(2).map(Layer::name),
        Some(bottom_name.as_str()),
        "the former bottom layer reached the top"
    );
    assert_eq!(stack.active_layer(), 2);

    // Moving the top layer down again pushes the active one back.
    stack.move_layer(2, -1);
    assert_eq!(stack.active_layer_name(), bottom_name);
    assert_eq!(stack.active_layer(), 1);
}

#[test]
fn a_duplicate_lands_above_its_original_carrying_the_clone_point_state() {
    let mut stack = LayerStack::new(16, 16);
    let original_index = stack.active_layer(); // the initial transparent layer

    // A real clone point: placement, pixels, then ONE recorded gesture —
    // the head node holds the layer's live state from then on.
    stack.active_mut().set_pos((7, -3));
    stack
        .active_mut()
        .pixmap_mut()
        .fill(Color::from_rgba8(0, 0, 255, 255));
    stack
        .record_action(ActionKind::Pencil, Color32::BLACK, None)
        .expect("encoded");
    stack.set_visible(original_index, false);
    stack.set_opacity(original_index, 42);
    let original_head = stack.layer_head(original_index).expect("original head");

    let clone = stack.duplicate_layer(original_index).expect("duplicated");

    assert_eq!(
        clone,
        original_index + 1,
        "the copy lands directly above its original"
    );
    assert_eq!(stack.count(), 3);
    assert_eq!(stack.active_layer(), 2, "the copy becomes active");

    let copy = stack.layer(2).expect("copy exists");
    assert_eq!(copy.name(), "Layer 1 copy");
    assert!(!copy.visible(), "the display state is carried");
    assert_eq!(copy.opacity(), 42, "the display state is carried");
    assert_eq!(copy.pos(), (7, -3), "the clone-point placement is carried");
    assert_eq!(
        copy.pixmap().data(),
        stack
            .layer(original_index)
            .expect("original")
            .pixmap()
            .data(),
        "the copy's pixels are the original's current ones"
    );

    // The clone's history: ONE fresh Start root beginning at the clone
    // point — the original's tree is NOT cloned, nothing is shared.
    let nodes = stack.layer_nodes(2).expect("clone tree");
    assert_eq!(nodes.len(), 1, "the clone starts with its Start root only");
    assert_eq!(nodes[0].kind, ActionKind::Start);
    assert_eq!(nodes[0].pos, (7, -3), "the root carries the clone point");
    assert_ne!(
        nodes[0].id, original_head,
        "the clone's root is its own document-wide node"
    );
    let born = decode_snapshot(&nodes[0].snapshot).expect("decodes");
    assert_eq!(
        born.data(),
        stack
            .layer(original_index)
            .expect("original")
            .pixmap()
            .data(),
        "the Start root holds the clone-point pixels"
    );
    assert_eq!(
        stack.layer_nodes(original_index).map(|nodes| nodes.len()),
        Some(2),
        "the original's tree is untouched"
    );
    assert_eq!(stack.layer_head(original_index), Some(original_head));
}

#[test]
fn a_duplicate_grows_its_own_history_without_touching_the_original() {
    let mut stack = LayerStack::new(16, 16);
    let original_index = stack.active_layer(); // the initial transparent layer
    stack
        .record_action(ActionKind::Pencil, Color32::BLACK, None)
        .expect("encoded");
    stack.duplicate_layer(original_index).expect("duplicated");
    let clone_index = original_index + 1;
    let original_nodes_before = stack.layer_nodes(original_index).map(|nodes| nodes.len());
    let original_head_before = stack.layer_head(original_index);
    let clone_root_id = stack.layer_head(clone_index).expect("clone's Start root");
    let clone_root_snapshot = stack.layer_nodes(clone_index).expect("clone tree")[0]
        .snapshot
        .clone();

    // The clone takes a gesture of its own: its tree grows, the original's
    // stays exactly as it was (own nodes — no shared state).
    stack.set_active_layer(clone_index);
    stack
        .record_action(ActionKind::Brush, Color32::RED, None)
        .expect("encoded");
    assert_eq!(
        stack.layer_nodes(clone_index).map(|nodes| nodes.len()),
        Some(2)
    );
    assert_ne!(stack.layer_head(clone_index), Some(clone_root_id));
    assert_eq!(
        stack.layer_nodes(original_index).map(|nodes| nodes.len()),
        original_nodes_before
    );
    assert_eq!(stack.layer_head(original_index), original_head_before);

    // Undo returns the clone to ITS OWN Start root — the clone-point
    // state it was born with, from its own bytes.
    assert!(stack.undo());
    assert_eq!(stack.layer_head(clone_index), Some(clone_root_id));
    let restored =
        decode_snapshot(&stack.layer_nodes(clone_index).expect("clone tree")[0].snapshot)
            .expect("decodes");
    let born = decode_snapshot(&clone_root_snapshot).expect("decodes");
    assert_eq!(restored.data(), born.data(), "the clone root is intact");

    // The original then jumps back to ITS Start root and takes a gesture:
    // the clone's tree never moves with it.
    stack.set_active_layer(original_index);
    assert!(stack.jump_to(stack.layer_nodes(original_index).expect("original tree")[0].id));
    stack
        .record_action(ActionKind::Eraser, Color32::GREEN, None)
        .expect("encoded");
    assert_eq!(
        stack.layer_nodes(clone_index).map(|nodes| nodes.len()),
        Some(2)
    );
    assert_eq!(stack.layer_head(clone_index), Some(clone_root_id));
    assert_eq!(
        stack.layer_nodes(clone_index).expect("clone tree")[0].snapshot,
        clone_root_snapshot,
        "the clone's Start root never changes with the original"
    );

    // Out-of-range indices are refused, not panicked.
    assert_eq!(stack.duplicate_layer(9), None);
    assert_eq!(stack.count(), 3);
}
