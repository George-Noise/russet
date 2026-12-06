//! The OPEN-path stroke contract (owner request 2026-12-05): round JOINS
//! (the screenshots' miter spikes are gone), the per-END caps
//! ([`LineCaps`] — the panel's two checkbox-buttons), the Bezier chain's
//! rasterizer, and the preview scratch's fidelity (the preview is the
//! commit's own raster — same path builders, same stroke painter, canvas
//! crop and selection clip included).

use super::*;
use crate::selection::{Mask, Region, Selection};
use eframe::egui::{Color32, pos2};
use tiny_skia::Pixmap;

/// A mask selecting the rect between two corners (the clip tests' helper).
fn rect_mask(w: u32, h: u32, a: (f32, f32), b: (f32, f32)) -> Mask {
    let mut sel = Selection::default();
    sel.replace(
        Some(Region::Rect {
            a: pos2(a.0, a.1),
            b: pos2(b.0, b.1),
        }),
        w,
        h,
    );
    sel.build_mask(w, h).expect("the rect is never empty")
}

/// A white 64×64 canvas (the New document's initial layer).
fn white(w: u32, h: u32) -> Pixmap {
    let mut pm = Pixmap::new(w, h).expect("the pixmap builds");
    let px = tiny_skia::PremultipliedColorU8::from_rgba(255, 255, 255, 255).expect("opaque white");
    for p in pm.pixels_mut() {
        *p = px;
    }
    pm
}

/// The maximum per-channel difference between two pixmaps (the AA
/// double-rounding tolerance of the scratch route: one rounding step).
fn max_diff(a: &Pixmap, b: &Pixmap) -> i32 {
    assert_eq!(a.width(), b.width());
    assert_eq!(a.height(), b.height());
    a.pixels()
        .iter()
        .zip(b.pixels().iter())
        .map(|(x, y)| {
            (x.red() as i32 - y.red() as i32)
                .abs()
                .max((x.green() as i32 - y.green() as i32).abs())
                .max((x.blue() as i32 - y.blue() as i32).abs())
                .max((x.alpha() as i32 - y.alpha() as i32).abs())
        })
        .max()
        .unwrap_or(0)
}

#[test]
fn a_polyline_corner_joins_round_the_miter_spike_is_gone() {
    // An L-corner at (50, 10): the miter's outer spike used to reach
    // ~(54, 6); the round join keeps the corner inside the radius-4 arc —
    // the spike region (53, 7) sits 4.24 from the corner center, beyond
    // the arc, unreachable by either segment's body.
    // A TRANSPARENT canvas: alpha carries the painted/unpainted probe (a
    // white canvas is alpha-255 everywhere — the pixel lesson the input
    // tests already learned).
    let mut pm = Pixmap::new(64, 64).expect("the pixmap builds");
    let dirty = rasterize_polyline(
        &mut pm,
        &[pos2(20.0, 10.0), pos2(50.0, 10.0), pos2(50.0, 40.0)],
        8.0,
        Color32::BLACK,
        LineCaps::default(),
        None,
    );
    assert!(dirty.is_some(), "the corner line rasterizes");
    // The miter tip's box (x 53..54, y 6..7 — beyond the round join's
    // arc, inside the wedge the old miter filled solid): count the
    // SATURATED pixels — the round join leaves only sub-128 AA fringe
    // there, the miter filled it 255.
    let spike = (6..=7u32)
        .map(|y| {
            (53..=54u32)
                .filter(|&x| pm.pixel(x, y).expect("in bounds").alpha() > 128)
                .count()
        })
        .sum::<usize>();
    assert_eq!(spike, 0, "the round join leaves the miter tip region empty");
    assert!(
        pm.pixel(52, 8).expect("in bounds").alpha() > 0,
        "the corner arc itself paints"
    );
}

#[test]
fn the_end_caps_follow_the_two_checkboxes() {
    // A horizontal line (20,20)→(80,20), width 8: a rounded cap reaches 4
    // beyond its endpoint, a flat butt cut reaches nothing.
    let cases = [
        (true, true, "both rounded — today's look"),
        (false, true, "start flat, end rounded"),
        (true, false, "start rounded, end flat"),
        (false, false, "both flat"),
    ];
    for (start, end, what) in cases {
        let mut pm = Pixmap::new(100, 40).expect("the pixmap builds");
        rasterize_polyline(
            &mut pm,
            &[pos2(20.0, 20.0), pos2(80.0, 20.0)],
            8.0,
            Color32::BLACK,
            LineCaps { start, end },
            None,
        );
        // The line body paints in every combination.
        assert!(
            pm.pixel(50, 20).expect("in bounds").alpha() > 0,
            "{what}: the body paints"
        );
        // 2 px beyond each endpoint: inside a rounded cap's 4-px reach,
        // beyond a flat butt cut.
        assert_eq!(
            pm.pixel(18, 20).expect("in bounds").alpha(),
            if start { 255 } else { 0 },
            "{what}: the start end"
        );
        assert_eq!(
            pm.pixel(82, 20).expect("in bounds").alpha(),
            if end { 255 } else { 0 },
            "{what}: the end end"
        );
    }
}

#[test]
fn a_degenerate_dot_draws_nothing_with_both_caps_off() {
    let mut pm = white(20, 20);
    let dirty = rasterize_polyline(
        &mut pm,
        &[pos2(10.0, 10.0)],
        6.0,
        Color32::BLACK,
        LineCaps {
            start: false,
            end: false,
        },
        None,
    );
    // The no-op gesture rule: a zero-length butt stroke writes nothing.
    assert!(dirty.is_none(), "no write, no dirty rect");
    let dirty = rasterize_polyline(
        &mut pm,
        &[pos2(10.0, 10.0)],
        6.0,
        Color32::BLACK,
        LineCaps::default(),
        None,
    );
    assert!(dirty.is_some(), "a dot with the caps on still draws");
}

#[test]
fn a_bezier_chain_rasterizes_its_cubic_hull() {
    // Two anchors: a plain corner at (10,30) and (50,30) with the incoming
    // handle at (30,50) — the cubic's midpoint lands at (22.5, 37.5)
    // (pulled DOWN below the chord, the handle steers it there).
    let anchors = [
        crate::tools::BezierAnchor::plain(pos2(10.0, 30.0)),
        crate::tools::BezierAnchor {
            pos: pos2(50.0, 30.0),
            handle_in: Some(pos2(30.0, 50.0)),
            handle_out: None,
        },
    ];
    let mut pm = Pixmap::new(64, 64).expect("the pixmap builds");
    let dirty = rasterize_bezier(
        &mut pm,
        &anchors,
        4.0,
        Color32::BLACK,
        LineCaps::default(),
        None,
    );
    assert!(dirty.is_some(), "the curve rasterizes");
    let painted_near = |x: u32, y: u32| {
        (0..4).any(|dy| {
            (0..4).any(|dx| pm.pixel(x + dx, y + dy).map(|p| p.alpha()).unwrap_or(0) > 100)
        })
    };
    assert!(
        painted_near(21, 36),
        "the cubic passes through its computed midpoint (22.5, 37.5)"
    );
    // The straight chord between the anchors stays CLEAR (the curve dips
    // away from it — the same box the handle pulled the curve out of).
    assert!(
        pm.pixel(30, 30).expect("in bounds").alpha() == 0,
        "the chord midpoint is empty: the curve bends toward the handle"
    );
}

#[test]
fn the_preview_scratch_matches_the_commit_within_one_rounding_step() {
    // The fidelity contract (owner request 2026-12-05): the overlay
    // texture IS the commit's rasterizer output — blending the scratch
    // over the white canvas reproduces the committed pixels up to the one
    // 8-bit rounding step the scratch's intermediate quantization costs.
    let points = [
        pos2(12.0, 10.0),
        pos2(40.0, 12.0),
        pos2(30.0, 44.0),
        pos2(8.0, 30.0),
    ];
    let committed = {
        let mut pm = white(64, 64);
        rasterize_polyline(
            &mut pm,
            &points,
            6.0,
            Color32::from_rgb(120, 40, 90),
            LineCaps::default(),
            None,
        )
        .expect("the commit rasterizes");
        pm
    };
    let from_scratch = {
        let mut pm = white(64, 64);
        let scratch = polyline_scratch(
            &points,
            6.0,
            Color32::from_rgb(120, 40, 90),
            LineCaps::default(),
            (64, 64),
            None,
        )
        .expect("the scratch rasterizes");
        // src-over the scratch onto the canvas at its origin (what the
        // egui texture blend does on display).
        let (w, h) = (pm.width() as usize, pm.height() as usize);
        for sy in 0..scratch.pm.height() as usize {
            for sx in 0..scratch.pm.width() as usize {
                let src = scratch.pm.pixels()[sy * scratch.pm.width() as usize + sx];
                let (x, y) = (scratch.x as usize + sx, scratch.y as usize + sy);
                if x >= w || y >= h {
                    continue;
                }
                let dst = pm.pixels_mut()[y * w + x];
                let mix = |s: u8, d: u8| {
                    (s as u16 + ((d as u16 * (255 - src.alpha() as u16)) + 127) / 255) as u8
                };
                let out = tiny_skia::PremultipliedColorU8::from_rgba(
                    mix(src.red(), dst.red()),
                    mix(src.green(), dst.green()),
                    mix(src.blue(), dst.blue()),
                    mix(src.alpha(), dst.alpha()),
                )
                .expect("valid blend");
                pm.pixels_mut()[y * w + x] = out;
            }
        }
        pm
    };
    let diff = max_diff(&committed, &from_scratch);
    assert!(
        diff <= 1,
        "the preview scratch reproduces the commit (one AA rounding step): {diff}"
    );
}

#[test]
fn the_preview_scratch_applies_the_selection_clip() {
    // The commit transfers only masked pixels; the scratch must show the
    // same clip (the preview cannot show paint the commit will never put
    // down).
    let mask = rect_mask(64, 64, (0.0, 0.0), (30.0, 64.0));
    let points = [pos2(10.0, 20.0), pos2(54.0, 20.0)];
    let committed = {
        let mut pm = white(64, 64);
        rasterize_polyline(
            &mut pm,
            &points,
            6.0,
            Color32::BLACK,
            LineCaps::default(),
            Some(&mask),
        )
        .expect("the clipped commit rasterizes");
        pm
    };
    let scratch = polyline_scratch(
        &points,
        6.0,
        Color32::BLACK,
        LineCaps::default(),
        (64, 64),
        Some(&mask),
    )
    .expect("the scratch rasterizes");
    // Beyond the mask's right edge the commit is untouched — and so is
    // the scratch (alpha 0 there).
    let beyond = scratch
        .pm
        .pixel(40 - scratch.x, 20 - scratch.y)
        .expect("in bounds");
    assert_eq!(beyond.alpha(), 0, "the masked-out side stays empty");
    let _ = committed;
}

#[test]
fn the_shape_preview_scratch_matches_the_commit_at_width_100() {
    // The owner's artifact scenario (2026-12-06): an ellipse and a
    // rectangle at SIZE 100 — the egui-drawn preview used to spike (the
    // feathered stroke's shrunk outline inverting inside the oval); the
    // preview now runs the commit's own rasterizer, so blending the
    // scratch over the white canvas reproduces the committed pixels up to
    // the one 8-bit rounding step.
    for (kind, what) in [
        (ShapeKind::Ellipse, "ellipse"),
        (ShapeKind::Rectangle, "rectangle"),
    ] {
        for (outline_pos, what_pos) in [
            (ShapeOutline::Center, "centered"),
            (ShapeOutline::Outside, "outside"),
            (ShapeOutline::Inside, "inside"),
        ] {
            let committed = {
                let mut pm = white(220, 160);
                rasterize_shape(
                    &mut pm,
                    kind,
                    pos2(60.0, 30.0),
                    pos2(160.0, 130.0),
                    100.0,
                    Some(Color32::BLACK),
                    Some(Color32::from_rgb(180, 180, 180)),
                    outline_pos,
                    None,
                )
                .expect("the commit rasterizes");
                pm
            };
            let from_scratch = {
                let mut pm = white(220, 160);
                let scratch = shape_scratch(
                    kind,
                    pos2(60.0, 30.0),
                    pos2(160.0, 130.0),
                    100.0,
                    Some(Color32::BLACK),
                    Some(Color32::from_rgb(180, 180, 180)),
                    outline_pos,
                    (220, 160),
                    None,
                )
                .expect("the scratch rasterizes");
                let (w, h) = (pm.width() as usize, pm.height() as usize);
                for sy in 0..scratch.pm.height() as usize {
                    for sx in 0..scratch.pm.width() as usize {
                        let src = scratch.pm.pixels()[sy * scratch.pm.width() as usize + sx];
                        let (x, y) = (scratch.x as usize + sx, scratch.y as usize + sy);
                        if x >= w || y >= h {
                            continue;
                        }
                        let dst = pm.pixels_mut()[y * w + x];
                        let mix = |s: u8, d: u8| {
                            (s as u16 + ((d as u16 * (255 - src.alpha() as u16)) + 127) / 255) as u8
                        };
                        let out = tiny_skia::PremultipliedColorU8::from_rgba(
                            mix(src.red(), dst.red()),
                            mix(src.green(), dst.green()),
                            mix(src.blue(), dst.blue()),
                            mix(src.alpha(), dst.alpha()),
                        )
                        .expect("valid blend");
                        pm.pixels_mut()[y * w + x] = out;
                    }
                }
                pm
            };
            let diff = max_diff(&committed, &from_scratch);
            // Two quantization steps (the scratch's 8-bit intermediate, then
            // the display blend) — the wide AA fringes of a width-100 band
            // can double-round to 2; the geometry itself is identical.
            assert!(
                diff <= 2,
                "{what} ({what_pos}) preview == commit within the two rounding steps: {diff}"
            );
        }
    }
}

#[test]
fn the_shape_preview_scratch_clips_to_the_selection() {
    let mask = rect_mask(220, 160, (0.0, 0.0), (120.0, 160.0));
    let scratch = shape_scratch(
        ShapeKind::Ellipse,
        pos2(60.0, 30.0),
        pos2(160.0, 130.0),
        100.0,
        Some(Color32::BLACK),
        None,
        ShapeOutline::Center,
        (220, 160),
        Some(&mask),
    )
    .expect("the clipped scratch rasterizes");
    // Beyond the mask's right edge nothing paints (the commit transfers
    // only masked pixels — the preview must not show paint there either).
    let beyond = scratch
        .pm
        .pixel(180 - scratch.x, 80 - scratch.y)
        .expect("in bounds");
    assert_eq!(beyond.alpha(), 0, "the masked-out side stays empty");
}

#[test]
fn the_shape_preview_scratch_mirrors_the_degenerate_commit() {
    // A click (both corners equal) and a colors-less gesture draw nothing
    // — the scratch returns None exactly like the commit.
    let none_click = shape_scratch(
        ShapeKind::Ellipse,
        pos2(10.0, 10.0),
        pos2(10.0, 10.0),
        100.0,
        Some(Color32::BLACK),
        None,
        ShapeOutline::Center,
        (220, 160),
        None,
    );
    assert!(none_click.is_none(), "a degenerate click draws nothing");
    let none_colors = shape_scratch(
        ShapeKind::Ellipse,
        pos2(10.0, 10.0),
        pos2(150.0, 120.0),
        100.0,
        None,
        None,
        ShapeOutline::Center,
        (220, 160),
        None,
    );
    assert!(none_colors.is_none(), "no colors, no paint");
}

#[test]
fn the_small_shape_outline_swallows_the_interior_at_huge_width() {
    // The owner's hole report (2026-12-06): at Size 100 a shape smaller
    // than the band rendered as a ring with a bogus uncovered middle —
    // tiny-skia's folded inner contour excluding the interior the true
    // band covers. The fold-safe silhouette route paints it SOLID.
    let mut pm = white(240, 160);
    rasterize_shape(
        &mut pm,
        ShapeKind::Ellipse,
        pos2(90.0, 50.0),
        pos2(150.0, 110.0), // a d=60 circle, centered at (120, 80)
        100.0,
        Some(Color32::BLACK),
        None,
        ShapeOutline::Center,
        None,
    )
    .expect("rasterizes");
    let center = pm.pixel(120, 80).expect("in bounds");
    assert!(
        center.red() < 40,
        "a d=60 circle at width 100 paints solid, red {}",
        center.red()
    );
    // A d=90 circle — the same swallow (every interior point is within
    // half the width of the path).
    let mut pm = white(240, 160);
    rasterize_shape(
        &mut pm,
        ShapeKind::Ellipse,
        pos2(75.0, 35.0),
        pos2(165.0, 125.0),
        100.0,
        Some(Color32::BLACK),
        None,
        ShapeOutline::Center,
        None,
    )
    .expect("rasterizes");
    let center = pm.pixel(120, 80).expect("in bounds");
    assert!(
        center.red() < 40,
        "a d=90 circle at width 100 paints solid, red {}",
        center.red()
    );
    // A wide ellipse whose smaller dimension fits inside the band — solid
    // (this is the screenshot's shape class).
    let mut pm = white(240, 160);
    rasterize_shape(
        &mut pm,
        ShapeKind::Ellipse,
        pos2(30.0, 40.0),
        pos2(210.0, 120.0), // 180x80: ry=40 <= 50
        100.0,
        Some(Color32::BLACK),
        None,
        ShapeOutline::Center,
        None,
    )
    .expect("rasterizes");
    let center = pm.pixel(120, 80).expect("in bounds");
    assert!(
        center.red() < 40,
        "the 180x80 ellipse at width 100 paints solid, red {}",
        center.red()
    );
    // INSIDE placement: the band lies within the bounds — solid AND nothing
    // beyond the boundary (the old sliver stroke painted past it and left a
    // slit in the middle).
    let mut pm = white(240, 160);
    rasterize_shape(
        &mut pm,
        ShapeKind::Ellipse,
        pos2(30.0, 40.0),
        pos2(210.0, 120.0),
        100.0,
        Some(Color32::BLACK),
        None,
        ShapeOutline::Inside,
        None,
    )
    .expect("rasterizes");
    let center = pm.pixel(120, 80).expect("in bounds");
    let above = pm.pixel(120, 35).expect("in bounds");
    assert!(
        center.red() < 40,
        "the Inside band swallows the interior, red {}",
        center.red()
    );
    assert!(
        above.red() > 220,
        "the Inside band never paints beyond the boundary, red {}",
        above.red()
    );
    // The rectangle at the same width never folded (the stroked rendering
    // handles degenerate inner rects) and stays solid.
    let mut pm = white(240, 160);
    rasterize_shape(
        &mut pm,
        ShapeKind::Rectangle,
        pos2(30.0, 40.0),
        pos2(210.0, 120.0),
        100.0,
        Some(Color32::BLACK),
        None,
        ShapeOutline::Center,
        None,
    )
    .expect("rasterizes");
    let center = pm.pixel(120, 80).expect("in bounds");
    assert!(
        center.red() < 40,
        "the rect at width 100 paints solid, red {}",
        center.red()
    );
}

#[test]
fn the_true_ring_survives_when_the_interior_exceeds_the_band() {
    // The swallow rule must not eat the classic ring: an interior farther
    // than the band's reach from the path keeps its hole — at Size 100
    // (a d=120 circle's true hole) and at the everyday widths the panel
    // ships with (the V53-verified look, unchanged by the silhouette route).
    let mut pm = white(240, 160);
    rasterize_shape(
        &mut pm,
        ShapeKind::Ellipse,
        pos2(60.0, 20.0),
        pos2(180.0, 140.0), // a d=120 circle
        100.0,
        Some(Color32::BLACK),
        None,
        ShapeOutline::Center,
        None,
    )
    .expect("rasterizes");
    let center = pm.pixel(120, 80).expect("in bounds");
    let band = pm.pixel(120, 20).expect("in bounds"); // on the boundary
    assert!(
        center.red() > 220,
        "the d=120 circle keeps its true hole, red {}",
        center.red()
    );
    assert!(
        band.red() < 40,
        "the band paints on the boundary, red {}",
        band.red()
    );
    // The everyday width: no fold, the classic ring, pixel-path unchanged.
    let mut pm = white(240, 160);
    rasterize_shape(
        &mut pm,
        ShapeKind::Ellipse,
        pos2(60.0, 20.0),
        pos2(180.0, 140.0),
        30.0,
        Some(Color32::BLACK),
        None,
        ShapeOutline::Center,
        None,
    )
    .expect("rasterizes");
    let center = pm.pixel(120, 80).expect("in bounds");
    assert!(
        center.red() > 220,
        "the width-30 ring keeps its hole, red {}",
        center.red()
    );
    // A big ellipse under the Inside placement: the interior farther than
    // the width from the boundary keeps its smooth hole.
    let mut pm = white(340, 280);
    rasterize_shape(
        &mut pm,
        ShapeKind::Ellipse,
        pos2(20.0, 20.0),
        pos2(320.0, 260.0), // 300x240
        100.0,
        Some(Color32::BLACK),
        None,
        ShapeOutline::Inside,
        None,
    )
    .expect("rasterizes");
    let center = pm.pixel(170, 140).expect("in bounds");
    assert!(
        center.red() > 220,
        "the big Inside ellipse keeps its hole, red {}",
        center.red()
    );
}
