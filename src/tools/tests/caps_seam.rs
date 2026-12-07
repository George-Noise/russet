//! The per-END caps' seam contract (owner report 2026-12-06: "когда
//! выбран только один Cap то происходит какой-то белый зазор между Cap и
//! линией, когда выбраны все 2 Cap то нормально всё"): a rounded end
//! whose OTHER end is butt-cut used to leave a WEDGE of unpainted canvas
//! between the stroke body and the cap. The old scheme painted the shape
//! TWICE — a `LineCap::Butt` stroke plus an outward half-disk fill per
//! rounded end — and the two cut planes only coincided for polylines: a
//! Bezier's butt cut follows the FLATTENER's last chord, while the cap
//! tangent follows the curve's END DERIVATIVE, so the planes met at the
//! endpoint and fanned apart across the stroke width. The fix paints ONE
//! `LineCap::Round` stroke and clips every uncapped end with a half-plane
//! sitting exactly on that end's cap plane (`paint_open_stroke` +
//! `end_trim_clip`) — one continuous coverage, no seam, no wedge, and a
//! translucent color still blends exactly once.
//!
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
fn white(w: u32, h: u32) -> Pixmap {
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
fn ink_level(pm: &Pixmap, x: i32, y: i32) -> u8 {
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
fn interior_seam_pixels(pm: &Pixmap) -> Vec<(u32, u32, u8)> {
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
