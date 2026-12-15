//! The boundary-loop tracing (the ants): merged runs, hole loops, the checkerboard corner.

use super::super::*;
use super::common::rect;

#[test]
fn boundary_loops_of_a_rect_merge_collinear_runs() {
    let mut sel = Selection::default();
    sel.replace(Some(rect((10.0, 10.0), (30.0, 30.0))), 100, 100);

    let ants = sel.ants();
    assert_eq!(ants.len(), 1, "one closed loop");
    assert_eq!(ants[0].len(), 4, "the corners only — no unit steps");
    let corners: Vec<(i64, i64)> = ants[0]
        .iter()
        .map(|p| (p.x.round() as i64, p.y.round() as i64))
        .collect();
    for expected in [(10, 10), (30, 10), (30, 30), (10, 30)] {
        assert!(
            corners.contains(&expected),
            "corner {expected:?} in {corners:?}"
        );
    }
}

#[test]
fn a_subtracted_hole_traces_a_second_loop() {
    let mut sel = Selection::default();
    sel.replace(Some(rect((10.0, 10.0), (40.0, 40.0))), 100, 100);
    sel.subtract(rect((15.0, 15.0), (25.0, 25.0)), 100, 100);

    let ants = sel.ants();
    assert_eq!(ants.len(), 2, "the outer boundary + the hole's boundary");
    assert!(ants.iter().all(|l| l.len() == 4), "both are rectangles");
}

#[test]
fn a_checkerboard_corner_keeps_two_separate_loops() {
    let mut sel = Selection::default();
    sel.add(rect((10.0, 10.0), (11.0, 11.0)), 100, 100); // the pixel (10,10)
    sel.add(rect((11.0, 11.0), (12.0, 12.0)), 100, 100); // the pixel (11,11)

    let ants = sel.ants();
    assert_eq!(ants.len(), 2, "diagonal-touching pixels: two loops");
    assert!(ants.iter().all(|l| l.len() == 4), "each a unit square");
}
