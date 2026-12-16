//! The §3.2 first-open placement of the Tools window (the one-shot 40/60
//! free-space split) and the regression tests for the owner bug report
//! 2026-11-17: the FIRST-OPEN positions of the floating windows sit at
//! fixed gaps to the main-window edges, but a never-dragged window used to
//! have FREE axes (anchors were decided only on drag-end), so its
//! first-open gaps scaled with the free space and the windows drifted off
//! their magnet boundaries on the very first main-window resize. The fix
//! gives every first-open position explicit anchors (see
//! `WindowPlacement::with_first_open_anchors`); these tests pin the math
//! the fix relies on.

use super::common::{assert_close, rect};
use crate::app::ZOOM_LABEL_INSET_BOTTOM;
use crate::app::placement::{
    AxisAnchor, FIRST_OPEN_GAP, LAYERS_FIRST_OPEN_LIFT_FALLBACK, WINDOW_SNAP_DISTANCE,
    WindowAnchor, first_open_gap, first_open_ratio_pos, layers_first_open_lift,
    reposition_window_pos, window_anchor,
};
use eframe::egui::pos2;

#[test]
fn smartphone_viewports_go_flush_zero_on_first_open() {
    // Owner request 2026-11-25 (SPEC §3.11's smartphone rule): every
    // floating window's first-open edge gap is FLUSH 0 on a phone-sized
    // web viewport, and the Layers window's zoom-label lift folds to 0
    // with it. On the desktop the lift derives from the label's painted
    // galley rect (owner request 2026-12-16); a frame without one (canvas
    // not drawn yet) falls back to the former static 1.75rem lift.
    let content = rect(0.0, 0.0, 1200.0, 800.0);
    let label = rect(1160.0, 782.0, 32.0, 12.0);
    assert_eq!(first_open_gap(false), FIRST_OPEN_GAP);
    assert_eq!(first_open_gap(true), 0.0);
    assert_eq!(layers_first_open_lift(true, content, None), 0.0);
    assert_eq!(layers_first_open_lift(true, content, Some(label)), 0.0);
    assert_eq!(
        layers_first_open_lift(false, content, None),
        LAYERS_FIRST_OPEN_LIFT_FALLBACK
    );
}

#[test]
fn the_layers_first_open_gap_above_the_zoom_label_equals_its_inset_below() {
    // Owner request 2026-12-16: the distance from the zoom % label's TOP
    // edge UP to the Layers window's bottom edge must equal the label's
    // own distance DOWN to the panel's bottom edge — the same breathing
    // room on both sides, whatever height the label's font renders at.
    let content = rect(0.0, 0.0, 1200.0, 800.0);
    for label_height in [12.0, 13.5, 16.0] {
        // The label as `draw_canvas` paints it: RIGHT_BOTTOM-anchored at
        // the panel's bottom-right corner inset by (8, 6) — the panel's
        // bottom edge IS the content's bottom edge (CentralPanel::no_frame
        // fills everything below the menu bar).
        let label = rect(
            1200.0 - 8.0 - 32.0,
            800.0 - ZOOM_LABEL_INSET_BOTTOM - label_height,
            32.0,
            label_height,
        );
        assert_close(800.0 - label.bottom(), ZOOM_LABEL_INSET_BOTTOM);

        let lift = layers_first_open_lift(false, content, Some(label));
        let window_bottom = 800.0 - FIRST_OPEN_GAP - lift;
        assert_close(label.top() - window_bottom, ZOOM_LABEL_INSET_BOTTOM);
    }
}

#[test]
fn the_smartphone_threshold_covers_phones_not_tablets() {
    // The gate (main.rs): phones sit at ~320-430 pt of viewport width and
    // tablets start at 768 pt — the 600 pt line sits between them. The
    // native builds never trip it (the wasm half is a compile-time false
    // there), so the threshold is all this test can pin on native.
    assert!(crate::viewport_is_phone_narrow(320.0));
    assert!(crate::viewport_is_phone_narrow(430.0));
    assert!(crate::viewport_is_phone_narrow(599.9));
    assert!(!crate::viewport_is_phone_narrow(600.0));
    assert!(!crate::viewport_is_phone_narrow(768.0));
}

#[test]
fn first_open_ratio_splits_the_free_vertical_space() {
    let area = rect(0.0, 0.0, 800.0, 600.0);
    // 50 pt window: free space 550 → 220 above / 330 below = the §3.2
    // 40%/60% first-open split; the left edge stays where it was.
    assert_eq!(
        first_open_ratio_pos(area, rect(8.0, 275.0, 100.0, 50.0), 0.4),
        pos2(8.0, 220.0)
    );
    // A window taller than the main window is clamped flush to the top.
    assert_eq!(
        first_open_ratio_pos(area, rect(8.0, 0.0, 100.0, 700.0), 0.4),
        pos2(8.0, 0.0)
    );
}

#[test]
fn first_open_anchors_keep_first_open_gaps_through_resize() {
    // Layers window first open: 0.5rem from the right edge, the
    // zoom-label-derived lift above the bottom edge (owner request
    // 2026-12-16) — content 1200×800, window 240×300. The sample 28-pt
    // bottom gap is the first-open value with the default fonts (0.5rem
    // + the label-derived lift; see `layers_first_open_lift`).
    let prev_area = rect(0.0, 0.0, 1200.0, 800.0);
    let first_open = rect(1200.0 - 8.0 - 240.0, 800.0 - 28.0 - 300.0, 240.0, 300.0);
    // A drag-end HERE would detect the same anchors (the 28-pt gap is
    // INSIDE the 2rem snap zone — the 2026-11-17 drift bug needed the
    // former 36-pt gap to show): the explicit first-open anchors are what
    // guarantee the anchoring from the very first frame, never a
    // re-detection.
    assert_eq!(
        window_anchor(first_open, prev_area, WINDOW_SNAP_DISTANCE),
        WindowAnchor {
            x: AxisAnchor::Max,
            y: AxisAnchor::Max,
        }
    );
    // With the explicit first-open anchors the gaps survive grow and shrink.
    let anchor = WindowAnchor {
        x: AxisAnchor::Max,
        y: AxisAnchor::Max,
    };
    let grown = reposition_window_pos(first_open, prev_area, rect(0.0, 0.0, 1300.0, 850.0), anchor);
    assert_close(grown.x + 240.0, 1300.0 - 8.0); // right gap 8 kept
    assert_close(grown.y + 300.0, 850.0 - 28.0); // bottom gap 28 kept
    let shrunk =
        reposition_window_pos(first_open, prev_area, rect(0.0, 0.0, 1000.0, 700.0), anchor);
    assert_close(shrunk.x + 240.0, 1000.0 - 8.0);
    assert_close(shrunk.y + 300.0, 700.0 - 28.0);
}

#[test]
fn without_first_open_anchors_the_gaps_drift_with_the_free_space() {
    // The BUG, pinned: the same Layers first-open rect with FREE axes (the
    // old `WindowPlacement::default()`) scales the gaps proportionally to
    // the free space — the window visibly slides off its magnet boundaries
    // on the first resize, which is exactly what the owner reported.
    let prev_area = rect(0.0, 0.0, 1200.0, 800.0);
    let first_open = rect(1200.0 - 8.0 - 240.0, 800.0 - 28.0 - 300.0, 240.0, 300.0);
    let grown = reposition_window_pos(
        first_open,
        prev_area,
        rect(0.0, 0.0, 1300.0, 850.0),
        WindowAnchor::default(),
    );
    // Right gap 8 → 8 × (1300−240)/(1200−240): drifted off the edge.
    assert_close(grown.x + 240.0, 1300.0 - 8.0 * (1060.0 / 960.0));
    // Bottom gap 28 → 28 × (850−300)/(800−300): drifted too.
    assert_close(grown.y + 300.0, 850.0 - 28.0 * (550.0 / 500.0));
}

#[test]
fn tools_first_open_keeps_left_gap_and_free_vertical_ratio() {
    // Tools window (§3.2): 0.5rem from the left edge (an anchored axis);
    // vertically 40% of the free space above / 60% below — a FREE-axis
    // placement that must keep its ratio while the left gap stays fixed.
    let prev_area = rect(0.0, 0.0, 1200.0, 800.0);
    // Window 200×300 at left gap 8: free vertical space 500 → 200 above.
    let first_open = rect(8.0, 200.0, 200.0, 300.0);
    let anchor = WindowAnchor {
        x: AxisAnchor::Min,
        y: AxisAnchor::None,
    };
    let grown = reposition_window_pos(first_open, prev_area, rect(0.0, 0.0, 1300.0, 900.0), anchor);
    assert_close(grown.x, 8.0); // left gap kept
    assert_close(grown.y, 240.0); // 40% of the new free space 600
    let shrunk =
        reposition_window_pos(first_open, prev_area, rect(0.0, 0.0, 1100.0, 700.0), anchor);
    assert_close(shrunk.x, 8.0);
    assert_close(shrunk.y, 160.0); // 40% of the new free space 400
}
