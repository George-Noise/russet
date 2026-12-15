use super::super::*;
use crate::tools::{ShapeKind, rasterize_shape};
use eframe::egui::{Shape, pos2};

#[test]
fn the_diameter_circle_centers_on_the_drag_segment_midpoint() {
    let rect = diameter_rect(pos2(40.0, 30.0), pos2(60.0, 50.0));

    assert_eq!(
        rect.center(),
        pos2(50.0, 40.0),
        "the circle's center is the segment between the two points' midpoint"
    );
    assert_eq!(
        rect.width(),
        rect.height(),
        "the bounding square of a circle: the side is the diameter"
    );
    assert_eq!(
        rect.width(),
        (pos2(60.0, 50.0) - pos2(40.0, 30.0)).length(),
        "the square's side equals the drag segment — its diameter"
    );
}

#[test]
fn both_drag_points_lie_on_the_diameter_circle_boundary() {
    let start = pos2(40.0, 30.0);
    let current = pos2(60.0, 50.0);
    let rect = diameter_rect(start, current);
    let radius = (current - start).length() * 0.5;

    let off_boundary = |p: Pos2| ((p - rect.center()).length() - radius).abs();
    assert!(
        off_boundary(start) < 0.001,
        "the press point is on the circle"
    );
    assert!(
        off_boundary(current) < 0.001,
        "the release point is on the circle too"
    );
}

#[test]
fn a_zero_length_diameter_drag_stays_degenerate() {
    let rect = diameter_rect(pos2(12.0, 34.0), pos2(12.0, 34.0));

    assert_eq!(rect.width(), 0.0);
    assert_eq!(
        rect.height(),
        0.0,
        "a click without movement still draws nothing, Shift or not"
    );
}

#[test]
fn the_committed_diameter_circle_passes_through_both_drag_points() {
    // The exact geometry the commit rasterizes (commit_drag): the bounding
    // square of `diameter_rect`, outline-only in the Center placement — the
    // band straddles the boundary, so both drag points (boundary points)
    // must be painted, while the segment's midpoint (the CENTER) stays
    // unpainted with the outline-only paint.
    let start = pos2(40.0, 30.0);
    let current = pos2(60.0, 50.0);
    let rect = diameter_rect(start, current);
    let mut pixmap = tiny_skia::Pixmap::new(100, 100).expect("100x100 pixmap");
    rasterize_shape(
        &mut pixmap,
        ShapeKind::Ellipse,
        rect.min,
        rect.max,
        2.0,
        Some(Color32::BLACK),
        None,
        ShapeOutline::Center,
        None,
    );

    assert!(
        pixmap
            .pixel(40, 30)
            .expect("the press point is in bounds")
            .alpha()
            > 0,
        "the press point lies on the committed circle"
    );
    assert!(
        pixmap
            .pixel(60, 50)
            .expect("the release point is in bounds")
            .alpha()
            > 0,
        "the release point lies on the committed circle"
    );
    assert_eq!(
        pixmap
            .pixel(50, 40)
            .expect("the midpoint is in bounds")
            .alpha(),
        0,
        "the drag segment's midpoint is the circle's CENTER — no paint there"
    );
}

#[test]
fn the_diameter_guides_draw_the_measured_chord_and_center() {
    let a = pos2(100.0, 200.0);
    let b = pos2(300.0, 240.0);
    let shapes = diameter_guides(a, b, Color32::RED);

    // The chord: dashed line segments, every dash ENDPOINT collinear with
    // and between a and b — the dashes lie ON the measured segment.
    let mut chord_dashes = 0usize;
    let mut dot_centers = Vec::new();
    for shape in &shapes {
        match shape {
            Shape::LineSegment { points, .. } => {
                chord_dashes += 1;
                let ab = b - a;
                for &p in points.iter() {
                    let t = (p - a).dot(ab) / ab.dot(ab);
                    assert!(
                        (0.0..=1.0).contains(&t),
                        "a dash endpoint strays past the chord: t={t}"
                    );
                    let projected = a + ab * t;
                    assert!(
                        (p - projected).length() < 0.01,
                        "a dash endpoint strays off the chord line"
                    );
                }
            }
            Shape::Circle(circle) => dot_centers.push(circle.center),
            _ => {}
        }
    }
    assert!(
        chord_dashes > 0,
        "a 200+ px chord must produce dashes, not an empty path"
    );
    assert_eq!(
        dot_centers.len(),
        2,
        "the center dot is the white core + the dark ring"
    );
    let mid = Pos2::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5);
    for center in &dot_centers {
        assert_eq!(
            *center, mid,
            "the dot sits at the segment's midpoint — the circle's center"
        );
    }
}

#[test]
fn the_diameter_guides_survive_a_zero_length_drag() {
    let shapes = diameter_guides(pos2(50.0, 60.0), pos2(50.0, 60.0), Color32::RED);

    let dashes = shapes
        .iter()
        .filter(|s| matches!(s, Shape::LineSegment { .. }))
        .count();
    assert_eq!(
        dashes, 0,
        "a zero-length chord has no room for dashes (the commit draws nothing anyway)"
    );
    let mid = Pos2::new(50.0, 60.0);
    for shape in &shapes {
        if let Shape::Circle(circle) = shape {
            assert_eq!(circle.center, mid, "the dot marks the click point");
        }
    }
}

// -----------------------------------------------------------------------
// The selection-clipped commits (owner request 2026-11-21): the drag
// gesture snapshots the selection mask at start and the commit transfers
// only masked pixels — outside them the canvas stays byte-identical.
// -----------------------------------------------------------------------
