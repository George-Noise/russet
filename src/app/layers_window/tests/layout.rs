//! The uniform-row law: one ROW_HEIGHT per row, back-to-back, and the
//! pointer-to-display-row mapping the drag rides.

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
    app.add_layer(); // two layers
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }

    let rects = app.layer_row_rects.clone();
    assert_eq!(rects.len(), 2, "one rect per layer, display order");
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
