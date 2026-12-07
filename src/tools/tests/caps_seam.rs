//! The per-END caps' contract (owner reports 2026-12-06: the single-cap
//! WEDGE, "когда выбран только один Cap то происходит какой-то белый
//! зазор между Cap и линией", and the returning-segment CUT, "отключение
//! Cap обрезает и то что не следовало бы"). The shape is ONE coverage:
//! both caps on = a `LineCap::Round` stroke, both off = a `LineCap::Butt`
//! stroke, ONE cap = the stroke's own SILHOUETTE filled in one pass — the
//! segments' half-width rectangles plus the joints' and the cap's
//! half-width disks, `FillRule::Winding` unioning the overlaps, so the
//! cap disk and the butt plane add up to a full pixel and the paint runs
//! directly on the layer (no scratch, the owner's speed report
//! 2026-12-07).
//! The detector: an interior pixel whose luminance is neither the ink nor
//! the paper, with BOTH orthogonal probes (2, 4 and 6 px away) at the
//! ink level — a gray seam or a white gap STRADDLED by painted body. An
//! AA edge never matches (outward it fades to the paper), a round join
//! never matches (the coverage is continuous), only a two-paint seam or
//! an unpainted wedge does.

use crate::tools::shapes::rasterize_bezier;
use crate::tools::{BezierAnchor, LineCaps, rasterize_polyline};
use eframe::egui::{Color32, pos2};
use tiny_skia::Pixmap;

/// A white 200×130 canvas (the black ink reads against it).
pub(crate) fn white(w: u32, h: u32) -> Pixmap {
    let mut pm = Pixmap::new(w, h).expect("the pixmap builds");
    let px = tiny_skia::PremultipliedColorU8::from_rgba(255, 255, 255, 255).expect("opaque white");
    for p in pm.pixels_mut() {
        *p = px;
    }
    pm
}

/// The ink level of a pixel: its red channel (the black-on-white rasters
/// here stay neutral; premultiplied gray = the SAME value in every
/// channel, the alpha is already folded in).
pub(crate) fn ink_level(pm: &Pixmap, x: i32, y: i32) -> u8 {
    if x < 0 || y < 0 || x >= pm.width() as i32 || y >= pm.height() as i32 {
        return 255; // off-canvas = the paper
    }
    pm.pixel(x as u32, y as u32).expect("in bounds").red()
}

/// Interior seam/wedge pixels: a pixel between ink and paper with BOTH
/// orthogonal probes (at 2, 4 and 6 px) at the ink level. The distances
/// cover seams of any slope: a shallow seam is left at ±6, a steep one at
/// ±2. An AA edge always has the paper within the probe on ONE side —
/// only a two-paint seam or an unpainted wedge is straddled by ink.
pub(crate) fn interior_seam_pixels(pm: &Pixmap) -> Vec<(u32, u32, u8)> {
    let w = pm.width() as i32;
    let h = pm.height() as i32;
    let axes = [(2, 0i32), (0, 2), (4, 0), (0, 4), (6, 0), (0, 6)];
    let mut found = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let l = ink_level(pm, x, y);
            // Between ink (0) and paper (255): a gray seam pixel, or a
            // paper-level pixel of an unpainted wedge.
            if l <= 30 {
                continue;
            }
            for &(dx, dy) in &axes {
                if ink_level(pm, x - dx, y - dy) <= 30 && ink_level(pm, x + dx, y + dy) <= 30 {
                    found.push((x as u32, y as u32, l));
                    break;
                }
            }
        }
    }
    found
}

/// One curved Bezier end-cap case (the owner's screenshot geometry): the
/// end derivative and the flattener's last chord steer APART, which is
/// where the old two-paint scheme opened its wedge.
fn curved_bezier() -> Vec<BezierAnchor> {
    vec![
        BezierAnchor {
            pos: pos2(30.0, 90.0),
            handle_in: None,
            handle_out: Some(pos2(60.0, 30.0)),
        },
        BezierAnchor {
            pos: pos2(140.0, 35.0),
            handle_in: Some(pos2(105.0, 90.0)),
            handle_out: None,
        },
    ]
}

#[test]
fn a_bezier_cap_leaves_no_seam() {
    for (caps, what) in [
        (
            LineCaps {
                start: false,
                end: true,
            },
            "end capped, start butt",
        ),
        (
            LineCaps {
                start: true,
                end: false,
            },
            "start capped, end butt",
        ),
    ] {
        let mut pm = white(200, 130);
        rasterize_bezier(&mut pm, &curved_bezier(), 40.0, Color32::BLACK, caps, None)
            .expect("paints");
        let seams = interior_seam_pixels(&pm);
        assert!(
            seams.is_empty(),
            "{what}: the cap and the body must form one coverage, found a seam at {seams:?}"
        );
    }
}

#[test]
fn a_polyline_cap_leaves_no_seam() {
    let cases: [(&str, &[eframe::egui::Pos2]); 4] = [
        ("horizontal", &[pos2(30.0, 60.0), pos2(120.0, 60.0)]),
        ("vertical", &[pos2(80.0, 25.0), pos2(80.0, 95.0)]),
        ("diagonal", &[pos2(40.0, 95.0), pos2(120.0, 30.0)]),
        (
            "kinked",
            &[pos2(30.0, 30.0), pos2(110.0, 40.0), pos2(115.0, 90.0)],
        ),
    ];
    for (name, points) in cases {
        for (caps, what) in [
            (
                LineCaps {
                    start: false,
                    end: true,
                },
                "end capped",
            ),
            (
                LineCaps {
                    start: true,
                    end: false,
                },
                "start capped",
            ),
        ] {
            let mut pm = white(200, 130);
            rasterize_polyline(&mut pm, points, 40.0, Color32::BLACK, caps, None).expect("paints");
            let seams = interior_seam_pixels(&pm);
            assert!(
                seams.is_empty(),
                "{name}, {what}: found a seam at {seams:?}"
            );
        }
    }
}

#[test]
fn both_caps_on_is_the_one_stroke_baseline() {
    // The both-caps look was always a single round stroke — the baseline
    // the fix keeps byte-for-byte in spirit: no interior artifacts.
    let mut pm = white(200, 130);
    rasterize_bezier(
        &mut pm,
        &curved_bezier(),
        40.0,
        Color32::BLACK,
        LineCaps {
            start: true,
            end: true,
        },
        None,
    )
    .expect("paints");
    assert!(
        interior_seam_pixels(&pm).is_empty(),
        "the one-stroke baseline must stay clean"
    );
}

#[test]
fn a_translucent_color_blends_exactly_once_with_one_cap() {
    // The owner's translucent-color law: the old scheme double-blended
    // NOTHING (the half-disk never overlapped the body) — and the clip
    // scheme keeps that: the body's alpha is the color's alpha, and NO
    // pixel anywhere exceeds it (a double blend would push seam pixels to
    // ~75% * 255 = 192).
    let mut pm = white(200, 130);
    rasterize_polyline(
        &mut pm,
        &[pos2(30.0, 60.0), pos2(120.0, 60.0)],
        30.0,
        Color32::from_black_alpha(128),
        LineCaps {
            start: false,
            end: true,
        },
        None,
    )
    .expect("paints");
    // On the opaque white canvas every result is alpha 255 — the blend
    // count reads in LUMINANCE: one blend of the half-opaque black ink
    // lands at ~127; a second blend (the old seam's double paint) would
    // darken the straddling pixels to ~95.
    let lums: Vec<u8> = (0..pm.width())
        .flat_map(|x| (0..pm.height()).map(move |y| (x, y)))
        .map(|(x, y)| pm.pixel(x, y).expect("in bounds").red())
        .collect();
    let center = pm.pixel(70, 60).expect("in bounds").red();
    assert!(
        (122..=132).contains(&center),
        "the body blends once: luminance {center}, expected ~127"
    );
    // The darkest painted pixel: the body itself — nothing (a seam, a
    // wedge of a second paint) is allowed to darken it.
    let min = lums.iter().copied().min().expect("the canvas is not empty");
    assert!(
        min >= 118,
        "a translucent stroke must blend exactly once: darkest pixel {min}, a double blend lands ~95"
    );
}

#[test]
fn the_uncapped_end_stays_a_butt_cut() {
    // The fix must not change the flat look: nothing beyond the uncapped
    // endpoint, full ink just inside it (the old `LineCap::Butt` cut).
    let mut pm = white(200, 130);
    rasterize_polyline(
        &mut pm,
        &[pos2(30.0, 60.0), pos2(120.0, 60.0)],
        30.0,
        Color32::BLACK,
        LineCaps {
            start: false,
            end: true,
        },
        None,
    )
    .expect("paints");
    assert_eq!(
        ink_level(&pm, 27, 60),
        255,
        "the uncapped start stays flat: nothing 3 px beyond it"
    );
    assert_eq!(
        ink_level(&pm, 33, 60),
        0,
        "full ink just inside the uncapped endpoint"
    );
    assert!(
        ink_level(&pm, 133, 60) < 128,
        "the capped end protrudes past its endpoint"
    );
}

/// Pixels the both-caps stroke paints but a partial-caps variant LOSES,
/// farther than the cap radius from every end: the only legal losses are
/// the caps' own half-disks around the endpoints — anything beyond that
/// zone is the BODY the caps must never eat (the owner's loop report:
/// "отключение Cap обрезает и то что не следовало бы" — a kinked line's
/// returning segment used to be cut by the opposite end's plane).
fn eaten_body_pixels(
    base: &Pixmap,
    variant: &Pixmap,
    ends: &[eframe::egui::Pos2],
    keep_zone: f32,
) -> Vec<(u32, u32)> {
    let mut eaten = Vec::new();
    for y in 0..base.height() {
        for x in 0..base.width() {
            if ink_level(base, x as i32, y as i32) <= 30
                && ink_level(variant, x as i32, y as i32) >= 225
                && ends
                    .iter()
                    .all(|e| ((x as f32 - e.x).hypot(y as f32 - e.y)) > keep_zone)
            {
                eaten.push((x, y));
            }
        }
    }
    eaten
}

/// The partial-caps variants only trim the ends themselves: the body the
/// both-caps stroke paints survives on every variant, INCLUDING a kinked
/// polyline whose second segment returns (its far part lies "behind" the
/// flat end's cut plane — the clip attempt ate it, the butt scheme
/// cannot) and the owner's screenshot kink.
#[test]
fn the_caps_never_eat_the_body() {
    let width = 30.0_f32;
    let keep_zone = width * 0.5 + 2.0;
    let cap_variants = [
        (
            LineCaps {
                start: false,
                end: true,
            },
            "end-only",
        ),
        (
            LineCaps {
                start: true,
                end: false,
            },
            "start-only",
        ),
        (
            LineCaps {
                start: false,
                end: false,
            },
            "both-off",
        ),
    ];
    // (name, the polyline's points, the two ENDPOINTS)
    let poly_cases: [(&str, Vec<eframe::egui::Pos2>, Vec<eframe::egui::Pos2>); 2] = [
        (
            "polyline_return",
            vec![pos2(30.0, 30.0), pos2(170.0, 30.0), pos2(100.0, 90.0)],
            vec![pos2(30.0, 30.0), pos2(100.0, 90.0)],
        ),
        (
            "polyline_owners_kink",
            vec![pos2(40.0, 30.0), pos2(180.0, 70.0), pos2(90.0, 110.0)],
            vec![pos2(40.0, 30.0), pos2(90.0, 110.0)],
        ),
    ];
    for (name, points, ends) in &poly_cases {
        let mut base = white(210, 140);
        rasterize_polyline(
            &mut base,
            points,
            width,
            Color32::BLACK,
            LineCaps {
                start: true,
                end: true,
            },
            None,
        )
        .expect("paints");
        for (caps, what) in &cap_variants {
            let mut var = white(210, 140);
            rasterize_polyline(&mut var, points, width, Color32::BLACK, *caps, None)
                .expect("paints");
            let eaten = eaten_body_pixels(&base, &var, ends, keep_zone);
            assert!(
                eaten.is_empty(),
                "{name} [{what}]: the caps ate the body at {eaten:?}"
            );
        }
    }
    // The Bezier twins: the curved chain (the single-cap wedge's
    // geometry) and a chain whose second cubic RETURNS (a handle pulls
    // the end back across the curve's own body).
    let bezier_cases: [(&str, Vec<BezierAnchor>); 2] = [
        ("bezier_curved", curved_bezier()),
        (
            "bezier_return",
            vec![
                BezierAnchor {
                    pos: pos2(30.0, 40.0),
                    handle_in: None,
                    handle_out: Some(pos2(90.0, 30.0)),
                },
                BezierAnchor {
                    pos: pos2(150.0, 60.0),
                    handle_in: Some(pos2(110.0, 70.0)),
                    handle_out: Some(pos2(190.0, 80.0)),
                },
                BezierAnchor {
                    pos: pos2(90.0, 110.0),
                    handle_in: Some(pos2(60.0, 80.0)),
                    handle_out: None,
                },
            ],
        ),
    ];
    for (name, anchors) in &bezier_cases {
        let ends = vec![anchors[0].pos, anchors.last().expect("non-empty").pos];
        let mut base = white(210, 140);
        rasterize_bezier(
            &mut base,
            anchors,
            width,
            Color32::BLACK,
            LineCaps {
                start: true,
                end: true,
            },
            None,
        )
        .expect("paints");
        for (caps, what) in &cap_variants {
            let mut var = white(210, 140);
            rasterize_bezier(&mut var, anchors, width, Color32::BLACK, *caps, None)
                .expect("paints");
            let eaten = eaten_body_pixels(&base, &var, &ends, keep_zone);
            assert!(
                eaten.is_empty(),
                "{name} [{what}]: the caps ate the body at {eaten:?}"
            );
        }
    }
}

/// The one-cap SILHOUETTE is the stroke's own shape: outside BOTH ends'
/// cap zones it matches the all-caps stroke pixel-for-pixel (up to
/// antialias jitter — the cap edges themselves are built by different
/// rasterizer paths, the stroker's arc against the polygonal disk, and
/// may jitter within the zones), so the flat cut replaces the round cap
/// and NOTHING ELSE moves.
#[test]
fn the_one_cap_silhouette_matches_the_all_caps_stroke() {
    let width = 30.0_f32;
    let cases: [(&str, Vec<eframe::egui::Pos2>); 3] = [
        ("straight", vec![pos2(40.0, 70.0), pos2(160.0, 50.0)]),
        (
            "returning_kink",
            vec![pos2(30.0, 30.0), pos2(170.0, 30.0), pos2(100.0, 90.0)],
        ),
        (
            "owners_kink",
            vec![pos2(40.0, 30.0), pos2(180.0, 70.0), pos2(90.0, 110.0)],
        ),
    ];
    for (name, points) in &cases {
        let mut base = white(210, 140);
        rasterize_polyline(
            &mut base,
            points,
            width,
            Color32::BLACK,
            LineCaps {
                start: true,
                end: true,
            },
            None,
        )
        .expect("paints");
        let mut var = white(210, 140);
        rasterize_polyline(
            &mut var,
            points,
            width,
            Color32::BLACK,
            LineCaps {
                start: false,
                end: true,
            },
            None,
        )
        .expect("paints");
        let (start, end) = (points[0], *points.last().expect("non-empty"));
        let zone = width * 0.5 + 2.0;
        // The joints' AA rings: the stroke draws its round joins as
        // stroker arcs, the silhouette as sampled disks — the edges
        // jitter by fractions of a pixel there (same radius, different
        // rasterizer path), so the ring may read differently while the
        // SHAPE is identical.
        let ring_lo = width * 0.5 - 1.5;
        let ring_hi = width * 0.5 + 2.5;
        let vertices = &points[1..points.len().saturating_sub(1)];
        let mut moved_outside = Vec::new();
        for y in 0..140u32 {
            for x in 0..210u32 {
                let lb = ink_level(&base, x as i32, y as i32) as i32;
                let lv = ink_level(&var, x as i32, y as i32) as i32;
                let d_start = (x as f32 - start.x).hypot(y as f32 - start.y);
                let d_end = (x as f32 - end.x).hypot(y as f32 - end.y);
                let near_end = d_start <= zone || d_end <= zone;
                let on_a_joint_ring = vertices.iter().any(|v| {
                    let d = (x as f32 - v.x).hypot(y as f32 - v.y);
                    (ring_lo..=ring_hi).contains(&d)
                });
                if (lb - lv).abs() > 4 && !near_end && !on_a_joint_ring {
                    moved_outside.push((x, y, lb, lv));
                }
            }
        }
        assert!(
            moved_outside.is_empty(),
            "{name}: the silhouette moves pixels outside the ends' cap zones and the joints' AA rings: {moved_outside:?}"
        );
    }
}

/// The Bezier's UNCAPPED end stays an exact butt cut with one cap on: the
/// silhouette's joint coverage must not reach over the end's cap plane (a
/// sample every couple of pixels used to spill its disks over the plane
/// and paint a round cap where the checkbox says butt — the owner's
/// report 2026-12-07).
#[test]
fn the_bezier_uncapped_end_stays_a_butt_cut() {
    let width = 30.0_f32;
    let anchors = vec![
        BezierAnchor {
            pos: pos2(60.0, 110.0),
            handle_in: None,
            handle_out: Some(pos2(140.0, 30.0)),
        },
        BezierAnchor {
            pos: pos2(200.0, 110.0),
            handle_in: Some(pos2(140.0, 190.0)),
            handle_out: None,
        },
    ];

    let mut var = white(260, 220);
    rasterize_bezier(
        &mut var,
        &anchors,
        width,
        Color32::BLACK,
        LineCaps {
            start: false,
            end: true,
        },
        None,
    )
    .expect("paints");
    let mut base = white(260, 220);
    rasterize_bezier(
        &mut base,
        &anchors,
        width,
        Color32::BLACK,
        LineCaps {
            start: true,
            end: true,
        },
        None,
    )
    .expect("paints");

    // The probe points sit just over the START cap plane — the plane ⊥
    // the chain's first chord (it runs toward the first anchor's handle:
    // (80,-80) → unit (0.707,-0.707)), 3..11 px past it, straddled across
    // the stroke width: every probe is BEYOND the plane (white for the
    // butt cut) yet INSIDE the round cap's radius (dark for all caps).
    let start = pos2(60.0, 110.0);
    let u = eframe::egui::vec2(0.707, -0.707);
    let n = eframe::egui::vec2(-u.y, u.x);
    for over in [3.0_f32, 7.0, 11.0] {
        for side in [-10.0_f32, 0.0, 10.0] {
            let p = start - u * over + n * side;
            let lv = ink_level(&var, p.x as i32, p.y as i32);
            assert!(
                lv >= 240,
                "one-cap Bezier paints over the uncapped START plane at ({:.1}, {:.1}): {}",
                p.x,
                p.y,
                lv
            );
            let lb = ink_level(&base, p.x as i32, p.y as i32);
            assert!(
                lb <= 60,
                "all-caps Bezier lost its START cap at ({:.1}, {:.1}): {}",
                p.x,
                p.y,
                lb
            );
        }
    }
}

/// A short first segment ending in a steep kink must not turn the
/// uncapped end into a cap either: the kink's join disk reaches over the
/// plane exactly as the stroker's round join would, but the SILHOUETTE's
/// rectangle ends stay exact (the owner's report on Bezier; the same law
/// must hold for the polyline with a stub segment).
#[test]
fn the_uncapped_end_stays_butt_with_a_short_first_segment() {
    let width = 30.0_f32;
    let points = vec![pos2(30.0, 30.0), pos2(36.0, 42.0), pos2(120.0, 140.0)];
    let mut var = white(210, 200);
    rasterize_polyline(
        &mut var,
        &points,
        width,
        Color32::BLACK,
        LineCaps {
            start: false,
            end: true,
        },
        None,
    )
    .expect("paints");
    // Over the START plane: the endpoint (30,30), the chord is (6,12) →
    // unit (0.447, 0.894); probes 3..11 px past the plane, straddled.
    let u = eframe::egui::vec2(0.447, 0.894);
    let n = eframe::egui::vec2(-u.y, u.x);
    for over in [3.0_f32, 7.0, 11.0] {
        for side in [-10.0_f32, 0.0, 10.0] {
            let p = pos2(30.0, 30.0) - u * over + n * side;
            let lv = ink_level(&var, p.x as i32, p.y as i32);
            assert!(
                lv >= 240,
                "the stub-segment kink paints over the uncapped START plane at ({:.1}, {:.1}): {}",
                p.x,
                p.y,
                lv
            );
        }
    }
}
