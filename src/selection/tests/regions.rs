//! The test-pinned pixel semantics, the add/subtract algebra and the canvas clipping.

use super::super::*;
use super::common::{lasso, rect};
use eframe::egui::pos2;

#[test]
fn rect_region_selects_whole_pixels_between_the_corners() {
    let mut sel = Selection::default();
    sel.replace(Some(rect((10.3, 5.7), (40.6, 30.2))), 100, 100);

    let mask = sel.build_mask(100, 100).expect("non-empty selection");
    assert_eq!(
        sel.bounds(),
        Some(IRect {
            x: 10,
            y: 5,
            w: 31,
            h: 26
        })
    );
    assert!(mask.get(10, 5));
    assert!(mask.get(40, 30));
    assert!(!mask.get(9, 5));
    assert!(!mask.get(41, 5));
    assert!(!mask.get(10, 4));
}

#[test]
fn lasso_selects_pixels_whose_center_is_inside_the_polygon() {
    let mut sel = Selection::default();
    sel.replace(
        Some(lasso(&[
            (10.0, 10.0),
            (30.0, 10.0),
            (30.0, 30.0),
            (10.0, 30.0),
        ])),
        100,
        100,
    );

    let mask = sel.build_mask(100, 100).expect("non-empty selection");
    assert!(mask.get(10, 10), "the center (10.5, 10.5) is inside");
    assert!(mask.get(29, 29), "the center (29.5, 29.5) is inside");
    assert!(!mask.get(30, 10), "the center (30.5, 10.5) is outside");
    assert!(!mask.get(9, 9), "the center (9.5, 9.5) is outside");
}

#[test]
fn a_degenerate_lasso_selects_nothing() {
    let mut sel = Selection::default();
    sel.replace(Some(lasso(&[(10.0, 10.0), (12.0, 12.0)])), 100, 100);

    assert!(sel.bounds().is_none(), "fewer than 3 points = deselect");
}

#[test]
fn add_unions_and_subtract_cuts_holes() {
    let mut sel = Selection::default();
    sel.replace(Some(rect((10.0, 10.0), (30.0, 30.0))), 100, 100);
    sel.add(rect((25.0, 25.0), (40.0, 40.0)), 100, 100);

    assert!(sel.contains(pos2(35.0, 35.0)), "only in the added region");
    assert!(sel.contains(pos2(12.0, 12.0)), "in the base rect");

    sel.subtract(rect((10.0, 10.0), (20.0, 20.0)), 100, 100);

    let mask = sel.build_mask(100, 100).expect("the selection survives");
    assert!(!mask.get(12, 12), "inside the cut hole");
    assert!(mask.get(25, 12), "outside the hole but in the base rect");
    assert!(!sel.contains(pos2(12.0, 12.0)));
}

#[test]
fn subtracting_everything_empties_the_selection() {
    let mut sel = Selection::default();
    sel.replace(Some(rect((10.0, 10.0), (20.0, 20.0))), 100, 100);
    sel.subtract(rect((10.0, 10.0), (20.0, 20.0)), 100, 100);

    assert!(sel.bounds().is_none());
    assert!(sel.ants().is_empty());
}

#[test]
fn clipping_a_rect_region_to_the_canvas_shrinks_it() {
    // Owner bug report 2026-11-20: a move that lands partially off-canvas
    // must shrink the region with the pixels.
    let region = Region::Rect {
        a: pos2(85.0, 85.0),
        b: pos2(105.0, 105.0),
    };
    let clipped = region.clipped_to(100, 100).expect("partially inside");
    assert_eq!(
        clipped.pixel_rect(),
        Some(IRect {
            x: 85,
            y: 85,
            w: 15,
            h: 15
        }),
        "the 5px overflow past both edges is cut"
    );
}

#[test]
fn a_region_fully_off_canvas_clips_to_none() {
    let region = Region::Rect {
        a: pos2(120.0, 120.0),
        b: pos2(140.0, 140.0),
    };
    assert!(region.clone().clipped_to(100, 100).is_none());

    // A lasso fully outside one axis clips to nothing as well.
    let lasso = Region::Lasso {
        points: vec![pos2(120.0, 10.0), pos2(140.0, 10.0), pos2(140.0, 30.0)],
    };
    assert!(lasso.clipped_to(100, 100).is_none());
}

#[test]
fn clipping_a_lasso_cuts_the_polygon_at_the_edge() {
    // A triangle straddling the right edge: the clipped polygon keeps only
    // the on-canvas part, with the cut corners ON the edge.
    let lasso = Region::Lasso {
        points: vec![pos2(90.0, 10.0), pos2(110.0, 30.0), pos2(90.0, 50.0)],
    };
    let clipped = lasso.clipped_to(100, 100).expect("partially inside");
    let Region::Lasso { points } = clipped else {
        panic!("a lasso stays a lasso");
    };
    assert!(
        points
            .iter()
            .all(|p| p.x <= 100.0 && p.x >= 0.0 && p.y >= 0.0 && p.y <= 100.0),
        "every clipped vertex sits on the canvas"
    );
    assert!(
        points.len() > 3,
        "the cut introduced new vertices at the crossings"
    );
    // The clipped polygon still selects pixels (the mask builds non-empty).
    let mut selection = Selection::default();
    selection.add(Region::Lasso { points }, 100, 100);
    let mask = selection
        .build_mask(100, 100)
        .expect("pixels inside the canvas");
    assert!(
        mask.tight_bounds().is_some(),
        "the clipped lasso selects pixels"
    );
}
