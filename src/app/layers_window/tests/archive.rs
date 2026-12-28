//! The ARCHIVE view's requests and paint (owner request 2026-12-28):
//! the Merge toolbar request's follow-through (the archive populates, the
//! Tool Log row, the survivor's active slot), the toggle's view flip, the
//! row clicks' multi-selection toggling, and the Restore / Delete
//! requests acting on the whole selection. The model's own math lives in
//! `layers/tests/merge.rs`; this topic only drives the window's request
//! path and the painted archive view.

use super::super::*;
use super::common::{collect_texts, layers_pass, layers_pass_output, stack_names};
use eframe::egui;

/// Merges the active layer down TWICE through the toolbar request: the
/// stack ends at the Background + merged buffer, the archive at two
/// named entries ("First" archived before "Second" — chronological).
fn merge_two_named_layers(app: &mut App) {
    app.add_layer(); // [Background, Layer 1, Layer 2]
    app.layers.rename_layer(1, "First".to_string());
    app.apply_layer_request(LayerRequest {
        merge: Some(1),
        ..Default::default()
    });
    // Index 1 is now the (still untouched) former Layer 2.
    app.layers.rename_layer(1, "Second".to_string());
    app.apply_layer_request(LayerRequest {
        merge: Some(1),
        ..Default::default()
    });
}

fn archive_names(app: &App) -> Vec<String> {
    (0..app.layers.archive_len())
        .filter_map(|i| app.layers.archived(i).map(|l| l.name().to_string()))
        .collect()
}

#[test]
fn the_merge_toolbar_request_merges_the_active_layer_down() {
    let mut app = App::new_headless();
    app.add_layer(); // [Background, Layer 1, Layer 2], active 2

    app.apply_layer_request(LayerRequest {
        merge: Some(2),
        ..Default::default()
    });

    assert_eq!(app.layers.count(), 2, "the upper layer left the stack");
    assert_eq!(app.layers.archive_len(), 1, "the upper layer is archived");
    assert_eq!(
        app.layers.active_layer(),
        1,
        "the survivor (the layer below) takes the active slot"
    );
    assert!(app.dirty, "the canvas changed");
    let logged = app
        .action_log
        .items()
        .iter()
        .filter(|e| e.label == "Layers merged")
        .count();
    assert_eq!(logged, 1, "ONE Tool Log row for the merge");

    // The bottom layer's merge is a silent no-op (the button is disabled
    // there; the request never fires from the real UI).
    let archive_before = app.layers.archive_len();
    app.apply_layer_request(LayerRequest {
        merge: Some(0),
        ..Default::default()
    });
    assert_eq!(app.layers.count(), 2);
    assert_eq!(app.layers.archive_len(), archive_before);
}

#[test]
fn the_archive_toggle_flips_the_window_between_the_two_views() {
    let mut app = App::new_headless();
    merge_two_named_layers(&mut app);
    assert!(
        !app.layers_archive_mode,
        "the window starts on the layer list"
    );
    assert_eq!(archive_names(&app), vec!["First", "Second"]);

    app.apply_layer_request(LayerRequest {
        archive_toggle: true,
        ..Default::default()
    });
    assert!(
        app.layers_archive_mode,
        "the window flipped to the archive view"
    );

    // A flip clears the selection (the other view's rows are not it).
    app.layers_archive_selected.insert(0);
    app.apply_layer_request(LayerRequest {
        archive_toggle: true,
        ..Default::default()
    });
    assert!(
        !app.layers_archive_mode,
        "the window flipped back to the layers"
    );
    assert!(
        app.layers_archive_selected.is_empty(),
        "the selection cleared on the flip"
    );
    assert_eq!(
        stack_names(&app),
        vec!["Background"],
        "the layer list is untouched by a view flip"
    );
}

#[test]
fn archive_row_clicks_toggle_the_multi_selection() {
    let mut app = App::new_headless();
    merge_two_named_layers(&mut app);
    app.layers_archive_mode = true;

    // Two clicks: two rows in the selection (the click order is free —
    // the view shows newest first, so a user clicks 0 then 1).
    app.apply_layer_request(LayerRequest {
        archive_select: Some(1),
        ..Default::default()
    });
    app.apply_layer_request(LayerRequest {
        archive_select: Some(0),
        ..Default::default()
    });
    assert_eq!(app.layers_archive_selected.len(), 2);

    // Clicking a selected row again removes it.
    app.apply_layer_request(LayerRequest {
        archive_select: Some(1),
        ..Default::default()
    });
    assert_eq!(
        app.layers_archive_selected,
        [0].into_iter().collect(),
        "the re-click removed only its own row"
    );
}

#[test]
fn the_archive_restore_request_returns_the_selected_layers_to_the_top() {
    let mut app = App::new_headless();
    merge_two_named_layers(&mut app);
    app.layers_archive_mode = true;
    app.apply_layer_request(LayerRequest {
        archive_select: Some(1),
        ..Default::default()
    });
    app.apply_layer_request(LayerRequest {
        archive_select: Some(0),
        ..Default::default()
    });

    app.apply_layer_request(LayerRequest {
        archive_restore: true,
        ..Default::default()
    });

    assert_eq!(
        stack_names(&app),
        vec!["Background", "First", "Second"],
        "chronological restore: the newest archived ends topmost"
    );
    assert_eq!(app.layers.archive_len(), 0, "the archive emptied");
    assert!(
        app.layers_archive_selected.is_empty(),
        "the selection cleared after the restore"
    );
    assert_eq!(
        app.layers.active_layer(),
        2,
        "the last restored takes the slot"
    );
    assert!(app.dirty, "the canvas changed");
    let logged = app
        .action_log
        .items()
        .iter()
        .filter(|e| e.label == "Layer restored")
        .count();
    assert_eq!(logged, 1, "ONE Tool Log row for the whole restore action");
}

#[test]
fn the_archive_delete_request_drops_the_selected_layers_only() {
    let mut app = App::new_headless();
    merge_two_named_layers(&mut app);
    app.layers_archive_mode = true;
    app.apply_layer_request(LayerRequest {
        archive_select: Some(0),
        ..Default::default()
    });

    app.apply_layer_request(LayerRequest {
        archive_delete: true,
        ..Default::default()
    });

    assert_eq!(
        archive_names(&app),
        vec!["Second"],
        "only the selected entry (First) left the archive"
    );
    assert!(
        app.layers_archive_selected.is_empty(),
        "the selection cleared"
    );
    assert_eq!(app.layers.count(), 1, "the stack is untouched");
    let logged = app
        .action_log
        .items()
        .iter()
        .filter(|e| e.label == "Archived layer deleted")
        .count();
    assert_eq!(logged, 1, "ONE Tool Log row for the delete action");
}

#[test]
fn the_archive_view_paints_the_rows_and_its_two_action_buttons() {
    let mut app = App::new_headless();
    merge_two_named_layers(&mut app);
    app.layers_archive_mode = true;
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let output = layers_pass_output(&ctx, vec![], &mut app);
    let mut texts = Vec::new();
    collect_texts(&output.shapes, &mut texts);
    for needle in ["First", "Second", "Back", "Restore", "Delete"] {
        assert!(
            texts.iter().any(|t| t.contains(needle)),
            "the archive view paints {needle}"
        );
    }
    assert!(
        !texts.iter().any(|t| t.contains("Canvas size:")),
        "the canvas-size pseudo-row is the layer list's furniture, not the archive's"
    );

    // Back to the layer list: the canvas row and the layer toolbar return.
    app.apply_layer_request(LayerRequest {
        archive_toggle: true,
        ..Default::default()
    });
    let output = layers_pass_output(&ctx, vec![], &mut app);
    let mut texts = Vec::new();
    collect_texts(&output.shapes, &mut texts);
    assert!(
        texts.iter().any(|t| t.contains("Canvas size:")),
        "the canvas-size pseudo-row is back with the layer list"
    );
    assert!(
        texts.iter().any(|t| t.contains("Archive")),
        "the archive toggle button stays on the layer list's toolbar"
    );
    assert!(
        !texts.iter().any(|t| t.contains("Restore")),
        "the archive's action buttons do not paint in the layer view"
    );
}
