//! Merge-down half of the layers tests (owner request 2026-12-28): the
//! pair's joint premultiplied blend ([`merged_pair`]), the ONE `merge`
//! node in the LOWER layer's tree, the upper layer's move into the
//! archive (whole — pixels, tree, display state), the restore/delete
//! archive ops and the refusals. The layer-stack basics live in the
//! parent `tests.rs`, the composite math in the sibling `composite.rs`.

use super::*;

use tiny_skia::Color;

fn pixmap(width: u32, height: u32) -> Pixmap {
    Pixmap::new(width, height).expect("test pixmap")
}

fn filled(width: u32, height: u32, color: Color) -> Pixmap {
    let mut pixmap = pixmap(width, height);
    pixmap.fill(color);
    pixmap
}

#[test]
fn a_merge_blends_the_pair_exactly_as_the_composite_renders_it() {
    let mut stack = LayerStack::new(64, 48);
    stack.add_layer(64, 48);

    // Two DISTINCT contributions INSIDE the merged pair: a four-fifths
    // opaque blue "Layer 1" (index 1) under a three-fifths opaque green
    // "Layer 2" (index 2) — a real two-layer blend. The red Background
    // (index 0, 70 %) stays OUT of the pair and proves no pollution.
    stack.set_active_layer(0);
    stack
        .active_mut()
        .pixmap_mut()
        .fill(Color::from_rgba8(255, 0, 0, 255));
    stack.set_opacity(0, 70);
    stack.set_active_layer(1);
    stack
        .active_mut()
        .pixmap_mut()
        .fill(Color::from_rgba8(0, 0, 255, 255));
    stack.set_opacity(1, 80);
    stack.set_active_layer(2);
    stack
        .active_mut()
        .pixmap_mut()
        .fill(Color::from_rgba8(0, 255, 0, 255));
    stack.set_opacity(2, 60);

    // The pair's composite BEFORE the merge — the bytes the canvas showed.
    let mut pair_view = Pixmap::new(64, 48).expect("pair pixmap");
    composite(&stack.stack()[1..3], &mut pair_view, 0, 0, 64, 48, (0, 0));

    stack.merge_down(2).expect("merged");

    let survivor = stack.layer(1).expect("the survivor exists");
    assert_eq!(
        survivor.pixmap().data(),
        pair_view.data(),
        "the merged buffer IS the pair's joint premultiplied contribution"
    );
    assert_eq!(survivor.opacity(), 100, "both opacities are baked in");
    assert!(
        survivor.visible(),
        "the pair showed pixels — the slot stays visible"
    );
    assert!(stack.layer(2).is_none(), "the upper layer left the stack");
    assert_eq!(stack.count(), 2, "Background + the merged layer");
    assert_eq!(
        stack.layer(0).expect("the Background").pixmap().data()[..4],
        [255, 0, 0, 255],
        "the Background's own buffer is untouched (its opacity scales at blend time only)"
    );
}

#[test]
fn a_merge_records_one_merge_node_and_undo_restores_the_pre_merge_state() {
    let mut stack = LayerStack::new(64, 48);

    // A two-layer stack: the transparent "Layer 1" merges INTO the
    // Background — the LOWER layer's tree is the one that grows.
    stack.set_active_layer(1);
    stack
        .active_mut()
        .pixmap_mut()
        .fill(Color::from_rgba8(0, 128, 255, 255));
    let pre_merge_nodes = stack.layer_nodes(0).expect("Background tree").len();
    let pre_merge_head = stack.layer_head(0).expect("Background head");
    let pre_merge_snapshot = stack.layer_nodes(0).expect("Background tree")[0]
        .snapshot
        .clone();

    stack.merge_down(1).expect("merged");

    // The LOWER layer's tree grew by exactly ONE node of the Merge kind,
    // carrying the post-merge snapshot and placement.
    let nodes = stack.layer_nodes(0).expect("Background tree");
    assert_eq!(nodes.len(), pre_merge_nodes + 1);
    let merge_node = &nodes[nodes.len() - 1];
    assert_eq!(merge_node.kind, ActionKind::Merge);
    assert_eq!(merge_node.pos, (0, 0));
    let merged = decode_snapshot(&merge_node.snapshot).expect("decodes");
    assert_eq!(
        merged.data(),
        stack.layer(0).expect("the survivor").pixmap().data(),
        "the node's snapshot IS the merged buffer"
    );
    assert_eq!(
        stack.layer_head(0),
        Some(merge_node.id),
        "the merge node is the survivor's head"
    );

    // Undo steps the survivor's head back onto the Start root — the
    // snapshot there IS the pre-merge state (the app restores it through
    // the ordinary snapshot-restore path).
    assert!(stack.undo());
    assert_eq!(stack.layer_head(0), Some(pre_merge_head));
    let restored = decode_snapshot(&stack.node(pre_merge_head).expect("the Start root").snapshot)
        .expect("decodes");
    let original = decode_snapshot(&pre_merge_snapshot).expect("decodes");
    assert_eq!(
        restored.data(),
        original.data(),
        "the pre-merge pixels return"
    );
}

#[test]
fn a_merge_moves_the_upper_layer_to_the_archive_whole() {
    let mut stack = LayerStack::new(64, 48);
    stack.add_layer(64, 48);
    stack.set_active_layer(2);
    stack
        .active_mut()
        .pixmap_mut()
        .fill(Color::from_rgba8(255, 0, 255, 255));
    stack.set_opacity(2, 42);
    stack.set_visible(2, false);
    stack.rename_layer(2, "Sketch".to_string());
    stack
        .record_action(ActionKind::Pencil, Color32::BLACK, None)
        .expect("encoded");
    let archived_head = stack.layer_head(2).expect("the upper layer's head");
    let archived_pixels = stack
        .layer(2)
        .expect("the upper layer")
        .pixmap()
        .data()
        .to_vec();
    assert_eq!(
        stack.layer_nodes(2).expect("the upper tree").len(),
        2,
        "Start + the pencil node — a tree worth preserving"
    );

    stack.merge_down(2).expect("merged");

    assert_eq!(stack.archive_len(), 1, "the upper layer survives archived");
    let archived = stack.archived(0).expect("the archived layer");
    assert_eq!(archived.name(), "Sketch", "the name is carried");
    assert_eq!(archived.opacity(), 42, "the display state is carried");
    assert!(!archived.visible(), "the display state is carried");
    assert_eq!(
        archived.pixmap().data(),
        archived_pixels,
        "the pixels survive"
    );
    assert_eq!(
        stack.archived_head(0),
        Some(archived_head),
        "the history tree survives whole"
    );
    assert!(
        stack.layer_nodes(usize::MAX).is_none(),
        "no stack index reaches the archive"
    );
    assert_eq!(
        stack.restore_from_archive(&[0]),
        (1, Some(stack.count() - 1)),
        "restoring puts the layer back on top"
    );
    let restored = stack.layer(stack.count() - 1).expect("restored");
    assert_eq!(restored.pixmap().data(), archived_pixels);
    assert_eq!(restored.opacity(), 42);
    assert_eq!(
        stack.layer_head(stack.count() - 1),
        Some(archived_head),
        "the restored tree is the same tree"
    );
}

#[test]
fn a_merge_covers_the_union_of_the_two_plane_rects() {
    let mut stack = LayerStack::new(64, 48);

    // The two-layer stack the document starts with: the lower layer sits
    // at (-10, -5) 40×40; the upper one at (20, 25) 30×30 — the union
    // rect is (-10, -5) 60×60.
    stack.set_active_layer(0);
    stack.active_mut().set_pos((-10, -5));
    stack
        .active_mut()
        .set_pixmap(filled(40, 40, Color::from_rgba8(255, 0, 0, 255)));
    stack.set_active_layer(1);
    stack.active_mut().set_pos((20, 25));
    stack
        .active_mut()
        .set_pixmap(filled(30, 30, Color::from_rgba8(0, 0, 255, 255)));
    stack.set_opacity(1, 50);

    stack.merge_down(1).expect("merged");

    let survivor = stack.layer(0).expect("the survivor");
    assert_eq!(survivor.pos(), (-10, -5), "the union rect's plane corner");
    assert_eq!(survivor.pixmap().width(), 60);
    assert_eq!(survivor.pixmap().height(), 60);

    // A lower-only pixel keeps the lower color (opaque red — the upper
    // layer never reached it).
    let data = survivor.pixmap().data();
    let at = |x: i64, y: i64| -> [u8; 4] {
        let px = (x + 10) as usize;
        let py = (y + 5) as usize;
        let i = (py * 60 + px) * 4;
        [data[i], data[i + 1], data[i + 2], data[i + 3]]
    };
    assert_eq!(
        at(-9, -4),
        [255, 0, 0, 255],
        "the lower-only region survives"
    );
    assert_eq!(
        at(49, 54),
        [0, 0, 128, 128],
        "the upper-only region scales by its opacity (premultiplied)"
    );
    // A plane point the union buffer covers but NEITHER rect does (right
    // of the lower rect's reach, left of the upper one) stays transparent.
    assert_eq!(
        at(0, 45),
        [0, 0, 0, 0],
        "the outside-both area stays transparent"
    );
}

#[test]
fn hidden_layers_contribute_nothing_to_a_merge() {
    let mut stack = LayerStack::new(32, 32);
    stack.add_layer(32, 32);

    // Hidden upper layer: the merge keeps the lower's contribution and
    // the slot stays visible (nothing visibly changed).
    stack.set_active_layer(0);
    stack
        .active_mut()
        .pixmap_mut()
        .fill(Color::from_rgba8(255, 0, 0, 255));
    stack.set_opacity(0, 70);
    stack.set_visible(1, false);

    stack.merge_down(1).expect("merged");

    let survivor = stack.layer(0).expect("the survivor");
    assert!(
        survivor.visible(),
        "the lower showed pixels — the slot stays visible"
    );
    let expected = [
        ((70 * 255 + 50) / 100) as u8,
        0,
        0,
        ((70 * 255 + 50) / 100) as u8,
    ];
    assert_eq!(
        survivor.pixmap().data()[..4],
        expected,
        "the lower's opacity baked in, the hidden upper contributed nothing"
    );

    // A fresh stack, hidden LOWER layer this time: the upper's
    // contribution survives and the slot stays visible.
    let mut stack = LayerStack::new(32, 32);
    stack.add_layer(32, 32);
    stack.set_visible(0, false);
    stack.set_active_layer(1);
    stack
        .active_mut()
        .pixmap_mut()
        .fill(Color::from_rgba8(0, 255, 0, 255));

    stack.merge_down(1).expect("merged");

    let survivor = stack.layer(0).expect("the survivor");
    assert!(
        survivor.visible(),
        "the upper showed pixels — the slot stays visible"
    );
    assert_eq!(
        survivor.pixmap().data()[..4],
        [0, 255, 0, 255],
        "the upper's full-opacity contribution is the whole result"
    );

    // Both hidden: the merged slot is hidden too — the pair showed
    // nothing, the merge must not make it appear.
    let mut stack = LayerStack::new(32, 32);
    stack.add_layer(32, 32);
    stack.set_visible(0, false);
    stack.set_visible(1, false);
    stack.merge_down(1).expect("merged");
    assert!(!stack.layer(0).expect("the survivor").visible());
}

#[test]
fn the_bottom_layer_is_refused_a_merge_and_nothing_changes() {
    let mut stack = LayerStack::new(32, 32);
    stack.add_layer(32, 32);
    stack
        .record_action(ActionKind::Pencil, Color32::BLACK, None)
        .expect("encoded");

    let error = stack
        .merge_down(0)
        .expect_err("the bottom layer is refused");
    assert!(
        error.contains("no layer below"),
        "the refusal names the reason"
    );
    assert_eq!(stack.count(), 3, "nothing left the stack");
    assert_eq!(stack.archive_len(), 0, "nothing entered the archive");
    assert_eq!(
        stack.layer_nodes(0).expect("the Background tree").len(),
        1,
        "no node landed anywhere"
    );

    let error = stack.merge_down(9).expect_err("out of range is refused");
    assert!(
        error.contains("no layer to merge"),
        "the refusal names the reason"
    );
    assert_eq!(stack.count(), 3);
    assert_eq!(stack.archive_len(), 0);
}

#[test]
fn restored_layers_reenter_at_the_top_in_chronological_order() {
    let mut stack = LayerStack::new(32, 32);
    stack.add_layer(32, 32); // the third layer: [Background, Layer 1, Layer 2]
    stack.rename_layer(1, "First".to_string());
    stack.rename_layer(2, "Second".to_string());

    // Merge twice: First goes below Second in the archive (chronological
    // push order — newest at the end).
    stack.merge_down(1).expect("merged First");
    stack.set_active_layer(1);
    stack.merge_down(1).expect("merged Second");
    assert_eq!(stack.count(), 1);
    assert_eq!(stack.archive_len(), 2);

    // Restore BOTH: chronological order pushes First first, so Second
    // (the newest archived) ends topmost; the active index follows it.
    let (restored, last) = stack.restore_from_archive(&[1, 0]);
    assert_eq!(restored, 2);
    assert_eq!(last, Some(stack.count() - 1));
    assert_eq!(stack.count(), 3);
    assert_eq!(
        stack.layer(1).expect("First back").name(),
        "First",
        "the oldest archived lands lower"
    );
    assert_eq!(
        stack.layer(2).expect("Second back").name(),
        "Second",
        "the newest archived ends topmost"
    );
    assert_eq!(
        stack.active_layer(),
        0,
        "the model leaves the active slot to the caller"
    );
    assert_eq!(
        stack.archive_len(),
        0,
        "the archive is empty after the restore"
    );
}

#[test]
fn archive_delete_drops_the_selected_entries_only() {
    let mut stack = LayerStack::new(32, 32);
    stack.add_layer(32, 32); // the third layer: [Background, Layer 1, Layer 2]
    stack.rename_layer(0, "Keep".to_string());
    stack.rename_layer(1, "Gone-A".to_string());
    stack.rename_layer(2, "Gone-B".to_string());

    stack.merge_down(1).expect("merged Gone-A");
    stack.set_active_layer(1);
    stack.merge_down(1).expect("merged Gone-B");
    assert_eq!(stack.archive_len(), 2);

    // Deleting the SELECTED subset (index 0 = "Gone-A") keeps the rest.
    assert_eq!(stack.archive_delete(&[0]), 1);
    assert_eq!(stack.archive_len(), 1);
    assert_eq!(
        stack.archived(0).expect("the survivor archived").name(),
        "Gone-B"
    );

    // Duplicates and out-of-range indices are tolerated (deduped/skipped).
    assert_eq!(stack.archive_delete(&[5, 5]), 0);
    assert_eq!(stack.archive_len(), 1);

    // Deleting the last entry empties the archive; the stack is untouched.
    assert_eq!(stack.archive_delete(&[0]), 1);
    assert_eq!(stack.archive_len(), 0);
    assert_eq!(stack.count(), 1);
}
