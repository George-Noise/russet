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
