//! The Line panel's icon tests (owner request 2026-11-20: the word "Mode"
//! radio became icon buttons in the Tools window's style). Owner request
//! 2026-12-05 reshuffled the marks: the Bezier button strokes the LINE
//! TOOL's emblem (the old smooth mark — one geometry, the Shape MODE
//! trio's principle), the Straight button draws it UNBENT, and the
//! polyline (Curve) carries its OWN sharp zigzag so the three read apart.

use super::*;
use crate::app::tool_icons::{LineIcon, line_icon_label};
use crate::tools::Tool;

/// The one-geometry rule, now on the Bezier (owner request 2026-12-05:
/// the polyline's icon belongs to the Bezier): the panel's Bezier button
/// and the Tools window's Line button draw the SAME mark — the rasterized
/// pixmaps are byte-identical.
#[test]
fn the_bezier_button_draws_the_tools_own_mark() {
    let panel = rasterize_line_icon(LineIcon::Bezier, 24, TOOL_INK).expect("px is in 1..=256");
    let tool = rasterize_tool_icon(Tool::Line, 24, TOOL_INK).expect("px is in 1..=256");
    assert_eq!(panel.data(), tool.data());
}

/// The Straight button is the tool's mark UNBENT: the stroke runs STRAIGHT
/// between the emblem curve's endpoints (4.8, 18.6) → (19.2, 4.8) — so it
/// has ink at the straight segment's midpoint (12.0, 11.7) and NONE in the
/// curve's flat bottom run (the box around (8.7, 18.2), where the emblem's
/// first arc passes and a straight line between the same endpoints never
/// can). The Bezier mark hits that box, and the two pixmaps differ.
#[test]
fn the_straight_button_is_the_mark_unbent() {
    let straight = rasterize_line_icon(LineIcon::Straight, 24, TOOL_INK).expect("px is in 1..=256");
    let bezier = rasterize_line_icon(LineIcon::Bezier, 24, TOOL_INK).expect("px is in 1..=256");
    assert!(has_opaque_near(&straight, (12.0, 11.7), 1.5));
    assert_eq!(
        count_opaque_in_box(&straight, (7.5, 17.3, 11.0, 19.5)),
        0,
        "a straight stroke between the endpoints cannot dip into the curve's flat run"
    );
    assert!(count_opaque_in_box(&bezier, (7.5, 17.3, 11.0, 19.5)) > 0);
    assert_ne!(straight.data(), bezier.data());
}

/// The polyline's OWN mark (owner request 2026-12-05): a sharp zigzag that
/// reads apart from BOTH the straight segment and the smooth Bezier
/// emblem — pairwise-distinct bitmaps, and ink where the smooth curve's
/// flat run sits (the zigzag's first segment leaves the bottom-left corner
/// steeply... through the emblem's flat-run box, unlike the straight
/// segment).
#[test]
fn the_polyline_mark_reads_apart() {
    let straight = rasterize_line_icon(LineIcon::Straight, 24, TOOL_INK).expect("px is in 1..=256");
    let curve = rasterize_line_icon(LineIcon::Curve, 24, TOOL_INK).expect("px is in 1..=256");
    let bezier = rasterize_line_icon(LineIcon::Bezier, 24, TOOL_INK).expect("px is in 1..=256");
    assert_ne!(curve.data(), straight.data());
    assert_ne!(curve.data(), bezier.data());
    // The zigzag bends SHARPLY: ink around its first corner (9.2, 8.6) —
    // high above both the straight segment's chord (y ≈ 14 at that x) and
    // the emblem's flat bottom run (y ≈ 18.7) — a box only the zigzag
    // hits.
    assert!(count_opaque_in_box(&curve, (8.2, 7.6, 10.2, 9.6)) > 0);
    assert_eq!(
        count_opaque_in_box(&straight, (8.2, 7.6, 10.2, 9.6)),
        0,
        "the straight chord cannot reach the zigzag's corner box"
    );
    assert_eq!(
        count_opaque_in_box(&bezier, (8.2, 7.6, 10.2, 9.6)),
        0,
        "the smooth emblem's flat run cannot reach it either"
    );
}

/// The two CAP checkbox-buttons' marks (owner request 2026-12-05): each
/// shows a line with ONE rounded end — the START button's round end sits
/// LEFT of the line's middle, the END button's RIGHT of it, and the two
/// pixmaps are mirror-distinct.
#[test]
fn the_cap_marks_show_one_round_end_each() {
    let start = rasterize_line_icon(LineIcon::CapStart, 24, TOOL_INK).expect("px is in 1..=256");
    let end = rasterize_line_icon(LineIcon::CapEnd, 24, TOOL_INK).expect("px is in 1..=256");
    assert_ne!(start.data(), end.data());
    // The START mark's heaviest ink sits left of the line's center...
    let left = count_opaque_in_box(&start, (3.0, 8.0, 11.0, 16.0));
    let right = count_opaque_in_box(&start, (13.0, 8.0, 21.0, 16.0));
    assert!(left > right, "the start cap's round end dominates the left");
    // ...and the END mark mirrors it.
    let left_e = count_opaque_in_box(&end, (3.0, 8.0, 11.0, 16.0));
    let right_e = count_opaque_in_box(&end, (13.0, 8.0, 21.0, 16.0));
    assert!(
        right_e > left_e,
        "the end cap's round end dominates the right"
    );
}

/// The tooltips: the MODE row keeps readable names, the CAP row says what
/// gets rounded (owner request 2026-12-05).
#[test]
fn the_line_icons_label_the_rows() {
    for (icon, label) in [
        (LineIcon::Straight, "Straight"),
        (LineIcon::Bezier, "Bezier (smooth curves)"),
        (LineIcon::Curve, "Polyline (sharp corners)"),
        (
            LineIcon::CapStart,
            "Round start cap — checked = rounded, unchecked = flat",
        ),
        (
            LineIcon::CapEnd,
            "Round end cap — checked = rounded, unchecked = flat",
        ),
    ] {
        assert_eq!(line_icon_label(icon), label, "tooltip of {icon:?}");
    }
}
