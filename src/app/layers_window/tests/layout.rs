//! The uniform-row law: one ROW_HEIGHT per row, back-to-back, the
//! pointer-to-display-row mapping the drag rides, and the scroll
//! viewport's height cap.

use super::super::viewport::{display_row_at, layers_list_max_height};
use super::super::*;
use super::common::layers_pass;

#[test]
fn display_row_at_maps_the_pointer_onto_display_rows() {
    let top = 100.0;

    assert_eq!(display_row_at(top, 99.0, 3), None, "above the list");
    assert_eq!(display_row_at(top, 100.0, 3), Some(0));
    assert_eq!(display_row_at(top, top + ROW_HEIGHT - 1.0, 3), Some(0));
    assert_eq!(display_row_at(top, top + ROW_HEIGHT, 3), Some(1));
    assert_eq!(
        display_row_at(top, top + 2.0 * ROW_HEIGHT + 10.0, 3),
        Some(2)
    );
    assert_eq!(
        display_row_at(top, top + 3.0 * ROW_HEIGHT, 3),
        None,
        "below the list"
    );
}

#[test]
fn every_row_keeps_one_uniform_height_and_pitch() {
    let mut app = App::new_headless();
    app.add_layer(); // three rows: Background, Layer 1, the added one
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }

    let rects = app.layer_row_rects.clone();
    assert_eq!(rects.len(), 3, "one rect per layer, display order");
    for pair in rects.windows(2) {
        assert_eq!(pair[0].height(), pair[1].height(), "uniform row height");
        assert_eq!(pair[1].top(), pair[0].bottom(), "rows sit back-to-back");
    }
    assert_eq!(
        rects[0].height(),
        ROW_HEIGHT,
        "the uniform height is ROW_HEIGHT"
    );
}

#[test]
fn the_list_viewport_is_five_and_a_half_rows_but_never_half_the_screen() {
    // A tall screen: the designed five-and-a-half rows are the cap.
    assert_eq!(layers_list_max_height(1000.0), 5.5 * ROW_HEIGHT);

    // A short screen: half the screen wins.
    assert_eq!(layers_list_max_height(500.0), 250.0);

    // The boundary: both sides agree, so either reading is the answer.
    assert_eq!(
        layers_list_max_height(2.0 * 5.5 * ROW_HEIGHT),
        5.5 * ROW_HEIGHT
    );

    // Below the boundary the half-screen cap binds.
    assert_eq!(
        layers_list_max_height(2.0 * 5.5 * ROW_HEIGHT - 1.0),
        5.5 * ROW_HEIGHT - 0.5
    );
}

#[test]
fn the_list_viewport_cap_never_exceeds_either_limit() {
    for screen_h in [1.0, 100.0, 615.9, 616.0, 616.1, 900.0, 4000.0] {
        let cap = layers_list_max_height(screen_h);
        assert!(
            cap <= 5.5 * ROW_HEIGHT,
            "screen {screen_h}: the cap stays within the row design"
        );
        assert!(
            cap <= 0.5 * screen_h,
            "screen {screen_h}: the cap stays within half the screen"
        );
    }
}
