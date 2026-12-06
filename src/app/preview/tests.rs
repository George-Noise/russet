//! Unit tests of the Shape-tool gesture wells ([`super::shape_gesture_wells`]):
//! the right-button inverted-wells rule (owner request 2026-11-15: the
//! colors are used the other way around WITHOUT swapping the wells), the
//! Fill/Outline gating (owner request 2026-11-10; the two checkboxes became
//! the THREE-way paint radio 2026-11-20), the recorded-color mapping
//! ([`super::shape_record_colors`] — owner request 2026-11-16: a two-color
//! gesture carries BOTH colors on its history node), the
//! Shift-proportional drag rule ([`super::proportional_current`] — owner
//! request 2026-11-16, Paint.NET style), and the TESTING Shift diameter-circle
//! rule for the Ellipse kind ([`super::diameter_rect`] — owner request
//! 2026-11-21).

use super::*;
use crate::history_tree::ActionKind;
use crate::tools::{LineMode, ShapeKind, ShapeOutline, ShapePaint, rasterize_shape};
use eframe::egui::{Shape, pos2};

/// The EXACT well-decoding the gesture start runs (preview.rs): the radio's
/// `outlines()`/`fills()` halves feed [`shape_gesture_wells`], so each of
/// the three paints lands the right wells — Fill = the secondary well only,
/// Outline = the primary only, Fill + Outline = both (owner request
/// 2026-11-20).
#[test]
fn the_paint_radio_feeds_the_gesture_the_right_wells() {
    for (paint, want_outline, want_fill) in [
        (ShapePaint::Fill, None, Some(Color32::BLUE)),
        (ShapePaint::Outline, Some(Color32::RED), None),
        (
            ShapePaint::FillOutline,
            Some(Color32::RED),
            Some(Color32::BLUE),
        ),
    ] {
        let (outline, fill) = shape_gesture_wells(
            PointerButton::Primary,
            paint.outlines(),
            paint.fills(),
            Color32::RED,
            Color32::BLUE,
        );

        assert_eq!(outline, want_outline, "{paint:?}: outline well");
        assert_eq!(fill, want_fill, "{paint:?}: fill well");
    }
}

#[test]
fn left_button_draws_outline_from_primary_and_fill_from_secondary() {
    let (outline, fill) = shape_gesture_wells(
        PointerButton::Primary,
        true,
        true,
        Color32::RED,
        Color32::BLUE,
    );

    assert_eq!(outline, Some(Color32::RED));
    assert_eq!(fill, Some(Color32::BLUE));
}

#[test]
fn right_button_uses_the_wells_inverted() {
    let (outline, fill) = shape_gesture_wells(
        PointerButton::Secondary,
        true,
        true,
        Color32::RED,
        Color32::BLUE,
    );

    assert_eq!(outline, Some(Color32::BLUE));
    assert_eq!(fill, Some(Color32::RED));
}

#[test]
fn the_fill_outline_checkboxes_gate_the_inverted_wells_too() {
    let (outline, fill) = shape_gesture_wells(
        PointerButton::Secondary,
        true,
        false,
        Color32::RED,
        Color32::BLUE,
    );

    assert_eq!(outline, Some(Color32::BLUE));
    assert_eq!(fill, None);
}

#[test]
fn a_shape_commit_that_used_both_wells_records_both_colors() {
    let (color, color2) =
        shape_record_colors(Some(Color32::RED), Some(Color32::BLUE), Color32::GREEN);

    assert_eq!(color, Color32::RED, "the outline is the node's main color");
    assert_eq!(
        color2,
        Some(Color32::BLUE),
        "the fill rides as the second color"
    );
}

#[test]
fn a_shape_commit_with_the_outline_only_records_one_color() {
    let (color, color2) = shape_record_colors(Some(Color32::RED), None, Color32::GREEN);

    assert_eq!(color, Color32::RED);
    assert_eq!(
        color2, None,
        "a single-color gesture carries no second color"
    );
}

#[test]
fn a_shape_commit_with_the_fill_only_records_the_fill_as_main() {
    let (color, color2) = shape_record_colors(None, Some(Color32::BLUE), Color32::GREEN);

    assert_eq!(color, Color32::BLUE);
    assert_eq!(color2, None);
}

#[test]
fn a_shape_commit_without_wells_falls_back_to_the_primary() {
    let (color, color2) = shape_record_colors(None, None, Color32::GREEN);

    assert_eq!(color, Color32::GREEN);
    assert_eq!(color2, None);
}

#[test]
fn shift_pulls_the_free_corner_onto_the_dominant_axis_square() {
    let pulled = proportional_current(pos2(10.0, 20.0), pos2(110.0, 70.0));

    assert_eq!(
        pulled,
        pos2(110.0, 120.0),
        "dx=100 dominates dy=50; both axes grow by 100 toward the pointer"
    );
}

#[test]
fn shift_grows_the_square_toward_the_pointer_in_every_direction() {
    let up_left = proportional_current(pos2(50.0, 50.0), pos2(30.0, 10.0));
    let down_left = proportional_current(pos2(50.0, 50.0), pos2(10.0, 70.0));

    assert_eq!(
        up_left,
        pos2(10.0, 10.0),
        "dy=-40 dominates dx=-20; the square grows up-left"
    );
    assert_eq!(
        down_left,
        pos2(10.0, 90.0),
        "dx=-40 dominates dy=+20; the square grows down-left"
    );
}

#[test]
fn an_equal_delta_drag_stays_exactly_on_the_pointer() {
    let pulled = proportional_current(pos2(0.0, 0.0), pos2(7.0, 7.0));

    assert_eq!(
        pulled,
        pos2(7.0, 7.0),
        "already proportional: nothing to pull"
    );
}

#[test]
fn a_strictly_one_sided_shift_drag_still_yields_a_square() {
    let pulled = proportional_current(pos2(5.0, 5.0), pos2(25.0, 5.0));

    assert_eq!(
        pulled,
        pos2(25.0, 25.0),
        "dy=0 still grows a 20x20 square (Rust's signum maps +0.0 to +1.0): Paint.NET never draws a degenerate shape"
    );
}

#[test]
fn shift_does_not_move_the_anchor_corner() {
    let start = pos2(3.0, 4.0);
    let pulled = proportional_current(start, pos2(103.0, 54.0));

    assert_eq!(pulled.x - start.x, 100.0);
    assert_eq!(
        pulled.y - start.y,
        100.0,
        "the side equals the dominant delta on both axes"
    );
}

// --- the TESTING Shift diameter-circle rule (owner request 2026-11-21) ---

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

/// A half-canvas selection (the left 20 columns) on the default app.
fn left_half_clip(app: &App) -> crate::selection::Mask {
    let (w, h) = (app.canvas.width, app.canvas.height);
    let mut sel = crate::selection::Selection::default();
    sel.replace(
        Some(crate::selection::Region::Rect {
            a: pos2(0.0, 0.0),
            b: pos2(20.0, h as f32),
        }),
        w,
        h,
    );
    sel.build_mask(w, h).expect("non-empty selection")
}

#[test]
fn a_line_commit_confines_to_the_selection() {
    let mut app = App::new_headless();
    let mask = left_half_clip(&app);
    let slate = app
        .layers
        .active()
        .pixmap()
        .pixel(30, 20)
        .expect("in bounds");
    app.commit_drag(
        DragKind::Line,
        pos2(6.0, 20.0),
        pos2(34.0, 20.0),
        Some(Color32::BLACK),
        None,
        2.0,
        ShapeOutline::Center,
        false,
        LineCaps::default(),
        Some(&mask),
    );
    for x in [20, 26, 33] {
        assert_eq!(
            app.layers
                .active()
                .pixmap()
                .pixel(x, 20)
                .expect("in bounds"),
            slate,
            "outside the selection the canvas must stay untouched at {x}"
        );
    }
    assert!(
        app.layers
            .active()
            .pixmap()
            .pixel(10, 20)
            .expect("in bounds")
            .alpha()
            > 0,
        "inside the selection the line paints"
    );
}

#[test]
fn a_shape_commit_confines_to_the_selection() {
    let mut app = App::new_headless();
    let mask = left_half_clip(&app);
    let slate = app
        .layers
        .active()
        .pixmap()
        .pixel(30, 4)
        .expect("in bounds");
    app.commit_drag(
        DragKind::Shape(ShapeKind::Rectangle),
        pos2(4.0, 4.0),
        pos2(36.0, 30.0),
        Some(Color32::BLACK),
        None,
        2.0,
        ShapeOutline::Center,
        false,
        LineCaps::default(),
        Some(&mask),
    );
    assert_eq!(
        app.layers
            .active()
            .pixmap()
            .pixel(30, 4)
            .expect("in bounds"),
        slate,
        "the outline's right half must stay untouched"
    );
    assert!(
        app.layers
            .active()
            .pixmap()
            .pixel(10, 4)
            .expect("in bounds")
            .alpha()
            > 0,
        "the outline's left half paints"
    );
}

#[test]
fn a_line_commit_fully_outside_the_canvas_records_no_node() {
    let mut app = App::new_headless();
    let head_before = app.layers.head();
    let log_before = app.action_log.items().len();
    app.commit_drag(
        DragKind::Line,
        pos2(-40.0, -40.0),
        pos2(-10.0, -10.0),
        Some(Color32::BLACK),
        None,
        2.0,
        ShapeOutline::Center,
        false,
        LineCaps::default(),
        None,
    );
    assert_eq!(
        app.layers.head(),
        head_before,
        "nothing written: no node (owner request 2026-12-05)"
    );
    assert_eq!(
        app.action_log.items().len(),
        log_before,
        "no Tool Log row either"
    );
}

#[test]
fn a_line_commit_on_the_canvas_still_records_its_node() {
    let mut app = App::new_headless();
    let head_before = app.layers.head();
    let log_before = app.action_log.items().len();
    app.commit_drag(
        DragKind::Line,
        pos2(6.0, 20.0),
        pos2(34.0, 20.0),
        Some(Color32::BLACK),
        None,
        2.0,
        ShapeOutline::Center,
        false,
        LineCaps::default(),
        None,
    );
    assert_ne!(app.layers.head(), head_before, "the line records its node");
    assert_eq!(
        app.action_log
            .items()
            .last()
            .expect("the commit logs")
            .label,
        "Line",
        "the Tool Log row rides the node"
    );
    assert_eq!(log_before + 1, app.action_log.items().len());
}

#[test]
fn a_shape_commit_fully_masked_out_records_no_node() {
    let mut app = App::new_headless();
    let mask = left_half_clip(&app);
    let head_before = app.layers.head();
    let before = app
        .layers
        .active()
        .pixmap()
        .pixel(40, 10)
        .expect("in bounds");
    app.commit_drag(
        DragKind::Shape(ShapeKind::Rectangle),
        pos2(30.0, 4.0),
        pos2(60.0, 30.0),
        Some(Color32::BLACK),
        None,
        2.0,
        ShapeOutline::Center,
        false,
        LineCaps::default(),
        Some(&mask),
    );
    assert_eq!(
        app.layers.head(),
        head_before,
        "the mask covers none of the shape: no node"
    );
    assert_eq!(
        app.layers
            .active()
            .pixmap()
            .pixel(40, 10)
            .expect("in bounds"),
        before,
        "outside the selection the canvas stays untouched",
    );
}

/// The vertex-editing grab (owner request 2026-12-05): a press near an
/// existing piece grabs it instead of adding a point — HANDLES first
/// (they hang off the curve on thin guides), then the nearest ANCHOR,
/// nothing beyond the radius. The pure [`grab_at`] decides.
#[test]
fn a_press_grabs_the_nearest_handle_then_anchor_within_radius() {
    let anchors = [
        BezierAnchor::plain(pos2(10.0, 30.0)),
        BezierAnchor {
            pos: pos2(50.0, 30.0),
            handle_in: Some(pos2(30.0, 50.0)),
            handle_out: Some(pos2(60.0, 10.0)),
        },
    ];
    // Exactly on the second anchor: the VERTEX.
    assert_eq!(
        grab_at(&anchors, pos2(50.0, 30.0), 6.0),
        Some(Grab::Vertex(1))
    );
    // Near the outgoing handle (within the radius, closer than the
    // anchor): the HANDLE wins.
    assert_eq!(
        grab_at(&anchors, pos2(59.0, 11.0), 6.0),
        Some(Grab::HandleOut(1))
    );
    // Near the incoming handle.
    assert_eq!(
        grab_at(&anchors, pos2(31.0, 49.0), 6.0),
        Some(Grab::HandleIn(1))
    );
    // Outside every radius: nothing grabbed — the press adds a point.
    assert_eq!(grab_at(&anchors, pos2(25.0, 20.0), 6.0), None);
    // A plain anchor carries no handles: nothing to grab but the vertex.
    assert_eq!(
        grab_at(&anchors, pos2(11.0, 31.0), 6.0),
        Some(Grab::Vertex(0))
    );
}

/// The straight line's commit rides the CAP snapshot (owner request
/// 2026-12-05): both caps off draws the body only — nothing beyond the
/// endpoints.
#[test]
fn a_straight_commit_follows_the_cap_snapshot() {
    let mut app = App::new_headless();
    let head_before = app.layers.head();
    app.commit_drag(
        DragKind::Line,
        pos2(20.0, 20.0),
        pos2(80.0, 20.0),
        Some(Color32::BLACK),
        None,
        8.0,
        ShapeOutline::Center,
        false,
        LineCaps {
            start: false,
            end: false,
        },
        None,
    );
    assert_ne!(app.layers.head(), head_before, "the line records");
    // The headless canvas is WHITE (alpha 255 everywhere) — the RED
    // channel carries the painted/unpainted probe (black ink paints r 0).
    assert_eq!(
        app.layers
            .active()
            .pixmap()
            .pixel(22, 20)
            .expect("in bounds")
            .red(),
        0,
        "both caps off: the body starts at the endpoint..."
    );
    assert_eq!(
        app.layers
            .active()
            .pixmap()
            .pixel(14, 20)
            .expect("in bounds")
            .red(),
        255,
        "...and nothing lands beyond it (no round cap)"
    );
}

#[test]
fn a_line_commit_records_its_drawn_mode_on_the_history_node() {
    // Owner request 2026-12-06: the history tree row must say WHICH line
    // drew it — the node's payload carries the drawn mode and the row icon
    // reads it (the Line panel's mode-button mark).
    let mut app = App::new_headless();
    app.commit_drag(
        DragKind::Line,
        pos2(6.0, 20.0),
        pos2(34.0, 20.0),
        Some(Color32::BLACK),
        None,
        2.0,
        ShapeOutline::Center,
        false,
        LineCaps::default(),
        None,
    );
    let id = app.layers.head().expect("the drag recorded a node");
    assert_eq!(
        app.layers.node(id).expect("in tree").kind,
        ActionKind::Line(LineMode::Straight),
        "a straight drag's node says Straight"
    );

    // The multi-point lines commit through finish_polyline: the mode rides
    // the gesture state onto the node.
    for (mode, word) in [(LineMode::Curve, "curve"), (LineMode::Bezier, "bezier")] {
        let mut app = App::new_headless();
        app.preview = PreviewState::Polyline {
            points: vec![
                BezierAnchor {
                    pos: pos2(10.0, 20.0),
                    handle_in: None,
                    handle_out: None,
                },
                BezierAnchor {
                    pos: pos2(40.0, 20.0),
                    handle_in: None,
                    handle_out: None,
                },
            ],
            rubber: None,
            drag: None,
            color: Color32::BLACK,
            width: 2.0,
            mode,
            caps: LineCaps::default(),
            clip: None,
        };
        app.finish_polyline();
        let id = app.layers.head().expect("the polyline recorded a node");
        assert_eq!(
            app.layers.node(id).expect("in tree").kind,
            ActionKind::Line(mode),
            "a {word} polyline's node says {word}"
        );
    }
}
