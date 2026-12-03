//! The per-tool icon DRAWINGS tests (owner request 2026-11-18; the

//! Shape-panel set lives in [`super::shape_panel`]): colors, geometry and

//! the tooltip labels, judged through the pure rasterization pipeline.

use super::super::{SelectIcon, label, rasterize_select_icon, rasterize_tool_icon};
use super::*;
use crate::tools::Tool;
use eframe::egui::Color32;

#[test]
fn pencil_is_the_classic_yellow_wood_graphite_eraser_pencil() {
    let pm = rasterize_tool_icon(Tool::Pencil, 48, Color32::WHITE).expect("px is in 1..=256");
    assert!(has_color(&pm, (253, 194, 92), 6), "yellow body missing");
    assert!(
        has_color(&pm, (236, 159, 43), 6),
        "darker body facet missing"
    );
    assert!(has_color(&pm, (231, 196, 151), 6), "wood cone missing");
    assert!(has_color(&pm, (60, 60, 60), 6), "black graphite missing");
    assert!(has_color(&pm, (240, 144, 138), 6), "eraser end missing");
    assert!(has_color(&pm, (175, 180, 189), 6), "metal ferrule missing");
}

#[test]
fn brush_is_wood_handle_metal_ferrule_and_bristles() {
    let pm = rasterize_tool_icon(Tool::Brush, 48, Color32::WHITE).expect("px is in 1..=256");
    assert!(
        has_color(&pm, (180, 113, 60), 6),
        "varnished-wood handle missing"
    );
    assert!(has_color(&pm, (185, 190, 198), 6), "metal ferrule missing");
    assert!(has_color(&pm, (216, 169, 107), 6), "bristles missing");
    assert!(has_color(&pm, (110, 74, 40), 6), "loaded tip missing");
}

#[test]
fn eraser_is_the_classic_pink_slab() {
    let pm = rasterize_tool_icon(Tool::Eraser, 48, Color32::WHITE).expect("px is in 1..=256");
    assert!(
        has_color(&pm, (249, 183, 196), 6),
        "light pink face missing"
    );
    assert!(has_color(&pm, (239, 140, 164), 6), "main pink face missing");
}

#[test]
fn pipette_has_rubber_bulb_glass_and_liquid() {
    let pm = rasterize_tool_icon(Tool::Eyedropper, 48, Color32::WHITE).expect("px is in 1..=256");
    assert!(has_color(&pm, (217, 87, 68), 6), "rubber bulb missing");
    assert!(has_color(&pm, (95, 168, 220), 6), "liquid stripe missing");
    assert!(has_color(&pm, (213, 223, 231), 6), "glass barrel missing");
    assert!(
        has_color(&pm, (94, 103, 112), 6),
        "the wide metal collar missing"
    );
}

#[test]
fn monochrome_icons_follow_the_given_text_color() {
    // The SAME pipeline, the color comes from the theme (owner request:
    // no duplicated draw code for colored vs monochrome icons). The pixels
    // come back PREMULTIPLIED, so the comparison runs on the
    // demultiplied (straight) color; a thin AA stroke may never reach full
    // pixel coverage, which premultiplication would otherwise scale.
    for tool in [Tool::Line, Tool::Shape, Tool::Text] {
        for text in [Color32::BLACK, Color32::WHITE] {
            let pm = rasterize_tool_icon(tool, 32, text).expect("px is in 1..=256");
            let opaque: Vec<_> = pm
                .pixels()
                .iter()
                .filter(|p| p.alpha() > 220)
                .map(|p| p.demultiply())
                .collect();
            assert!(!opaque.is_empty(), "{tool:?} must draw opaque pixels");
            for p in &opaque {
                assert!(
                    p.red().abs_diff(text.r()) <= 10
                        && p.green().abs_diff(text.g()) <= 10
                        && p.blue().abs_diff(text.b()) <= 10,
                    "{tool:?} must be monochrome in the given text color"
                );
            }
        }
    }
}

#[test]
fn labels_carry_the_name_and_the_keyboard_key() {
    let keys = [
        (Tool::Pencil, "P", "Pencil"),
        (Tool::Brush, "B", "Brush"),
        (Tool::Eraser, "E", "Eraser"),
        (Tool::Eyedropper, "I", "Eyedropper"),
        (Tool::Line, "L", "Line"),
        (Tool::Shape, "U", "Shape"),
        (Tool::Text, "T", "Text"),
    ];
    for (tool, key, name) in keys {
        let label = label(tool);
        assert_eq!(
            label,
            &format!("{name} ({key})"),
            "tooltip label of {tool:?}"
        );
    }
}

/// The v2 refinements (owner request 2026-11-18 after the V35 pass).
#[test]
fn line_icon_is_a_curve_bulging_off_the_chord() {
    let pm = rasterize_tool_icon(Tool::Line, 48, Color32::BLACK).expect("px is in 1..=256");
    // The S of two quadratic arcs deviates from the straight chord on BOTH
    // sides: the first arc dips to ≈(11.6, 16.9) — the chord passes y ≈ 12.1
    // there — and the second rises to ≈(15.9, 6.2) against a chord y ≈ 8.0.
    assert!(
        has_opaque_near(&pm, (11.6, 16.9), 1.0) && has_opaque_near(&pm, (15.9, 6.2), 1.0),
        "the S-curve's bends are missing — the icon reads as a straight line"
    );
    assert!(
        has_opaque_near(&pm, (4.8, 18.6), 1.0) && has_opaque_near(&pm, (19.2, 4.8), 1.0),
        "the curve must span the icon's diagonal"
    );
}

#[test]
fn shape_icon_is_a_rectangle_and_a_circle_not_a_diamond() {
    let pm = rasterize_tool_icon(Tool::Shape, 48, Color32::BLACK).expect("px is in 1..=256");
    // On the circle's 45° diagonal the diamond HAD ink (its edge band ran
    // through Manhattan distance 4.05..5.95; the point below sits at
    // Manhattan 4.24 — on the old edge — but at Euclidean 3.0, deep inside
    // the circle's empty hole).
    assert!(
        has_opaque_near(&pm, (19.1, 14.1), 0.8),
        "the circle's 45° arc is missing"
    );
    assert!(
        !has_opaque_near(&pm, (17.72, 8.48), 0.4),
        "the diamond's edge is still there — the circle did not replace it"
    );
    assert!(
        has_opaque_near(&pm, (3.6, 9.2), 0.5) && has_opaque_near(&pm, (13.8, 19.4), 0.5),
        "the rectangle half is missing"
    );
}

#[test]
fn text_icon_is_a_serif_curved_t_with_a_small_t() {
    let pm = rasterize_tool_icon(Tool::Text, 48, Color32::BLACK).expect("px is in 1..=256");
    // The serif hooks dip BELOW the bar line (the old plain bar had nothing
    // there outside the stem).
    assert!(
        has_opaque_near(&pm, (4.0, 9.8), 0.8),
        "the left serif hook is missing"
    );
    assert!(
        has_opaque_near(&pm, (14.2, 9.8), 0.8),
        "the right serif hook is missing"
    );
    // The small lowercase t: ink on its stem and its crossbar.
    assert!(
        has_opaque_near(&pm, (17.2, 11.0), 0.7) && has_opaque_near(&pm, (16.6, 13.0), 0.9),
        "the small lowercase t is missing"
    );
}

/// The Shape panel's icons (owner request 2026-11-20): every one draws a
/// substantial mark for BOTH kinds, the tooltips carry EXACTLY the old
/// labels, and the KIND buttons are the neutral gray previews.

#[test]
fn colored_outlines_are_dark_in_both_themes() {
    // Owner v3 (after the V36 pass): ONE dark rim in BOTH themes — the tool
    // buttons carry the light-theme background in the dark theme
    // (windows.rs::tool_button), so the rim never needs to follow the theme.
    // The Pencil's silhouette carries the rim; the raster color (which
    // tracks the theme for the monochrome icons) must not change it.
    for raster in [Color32::WHITE, Color32::BLACK] {
        let pm = rasterize_tool_icon(Tool::Pencil, 48, raster).expect("px is in 1..=256");
        assert!(
            has_color(&pm, (75, 58, 40), 10),
            "the dark rim is missing (raster {raster:?})"
        );
        assert!(
            !has_color(&pm, (216, 222, 228), 10),
            "the v2 light rim is gone — no theme-aware rims anymore"
        );
    }
    // The Eraser's rim joins the family (owner v4: it carried a light pink
    // outline that blended with its faces and broke the set's style).
    let eraser = rasterize_tool_icon(Tool::Eraser, 48, Color32::WHITE).expect("px is in 1..=256");
    assert!(
        has_color(&eraser, (92, 52, 66), 10),
        "the eraser needs the dark plum rim"
    );
    assert!(
        !has_color(&eraser, (180, 90, 116), 10),
        "the old pink rim is gone"
    );
}

#[test]
fn fill_is_the_tilted_square_can_with_a_two_tone_band_and_a_corner_drop() {
    // Owner's FINAL pass 2026-12-02 (the pick out of the sixth round's
    // three candidates — no more clones): the can+handle ride CANDIDATE 2
    // — the clockwise tilt eased back 12 -> 10 deg (the axis 55 deg off
    // horizontal, the handle lean 20 deg, carried along rigidly) — and the
    // drop rides CANDIDATE 1 (the textbook teardrop, height 8.0,
    // unchanged). The label band grows the requested 1.5x (2.9 -> 4.35: t
    // 3.625..7.975, still centered about the axis midpoint 5.8); the
    // band's exact parallelism to the lid and the base is pinned by the
    // geometry test in draw/tools/tests.rs (the button-size skew the owner
    // spotted is rasterization AA, not geometry).
    // The SEVENTH pass (owner request 2026-12-03): the band's shadow half
    // (over the dark metal facet) goes DARKER blue; the drop hangs from
    // the mouth's LEFT CORNER (left and a touch lower vs the old pour
    // chord — the tip aimed at the outline's center at the corner); the
    // handle grows 7.5 -> 8.25.
    // Rasterized at 96 px, not the 48 px convention: the drop's neck and
    // the handle strip are thin, and the probes need the pure palette
    // colors at full alpha to find.
    let pm = rasterize_tool_icon(Tool::Fill, 96, Color32::WHITE).expect("px is in 1..=256");
    assert!(
        has_color(&pm, (168, 178, 188), 6),
        "the light metal facet missing"
    );
    assert!(
        has_color(&pm, (134, 144, 154), 6),
        "the dark metal facet missing"
    );
    assert!(has_color(&pm, (95, 168, 220), 6), "the paint blue missing");
    assert!(has_color(&pm, (52, 58, 64), 6), "the ink outline missing");
    // The ROTATED square: the four corners sit symmetric about (12, 12) —
    // each probe's center-mirror is another corner of the four (the axis
    // leans 55 deg off horizontal, the mouth edge -35 deg).
    for pt in [
        (3.92, 10.58),  // the left lip m1
        (13.42, 3.92),  // the right lip m2
        (20.08, 13.42), // the base's right corner b2
        (10.58, 20.08), // the base's left corner b1
    ] {
        assert!(
            has_opaque_near(&pm, pt, 0.7),
            "the rotated square's corner {pt:?} is missing"
        );
    }
    // The CLOSED lid: the mouth edge is one plain ink stroke like the base —
    // probed at the mouth's midpoint (8.67, 7.25), away from the drop's
    // tip and the handle's rim crossing at (11.71, 5.12).
    assert!(
        has_color_in_box(&pm, (52, 58, 64), 10, (8.45, 7.03, 8.90, 7.48)),
        "the stroked lid edge missing"
    );
    // The LABEL band, 1.5x thick and centered (t 3.625..7.975), TWO-TONE
    // since the seventh pass (s measured along the mouth edge from the
    // left lip: the seam sits at s 5.8, the axis midpoint): the light
    // liquid blue on the light facet (s 7.8, two units right of the
    // seam)...
    assert!(
        has_color_in_box(&pm, (95, 168, 220), 6, (13.43, 10.64, 13.85, 11.06)),
        "the band's light-facet half missing"
    );
    // ...and the darker shadow blue on the dark facet (s 3.8, left of the
    // seam) — the owner's "darker on the shadow side".
    assert!(
        has_color_in_box(&pm, (76, 136, 180), 6, (10.15, 12.94, 10.57, 13.36)),
        "the band's shadow-facet half missing"
    );
    // The split is TOTAL: no light blue survives on the shadow half, and
    // no shadow blue leaks onto the light one (the same two boxes).
    assert_eq!(
        count_color_in_box(&pm, (95, 168, 220), 6, (10.15, 12.94, 10.57, 13.36)),
        0,
        "the light blue must not survive on the shadow half"
    );
    assert_eq!(
        count_color_in_box(&pm, (76, 136, 180), 6, (13.43, 10.64, 13.85, 11.06)),
        0,
        "the shadow blue must not leak onto the light half"
    );
    // The 1.5x thickness: band color just inside BOTH chords — t 4.0 on
    // the light half and t 7.5 on the shadow one (the old 2.9 band
    // stopped at t 4.35..7.25, so both probes would fail there).
    assert!(
        has_color_in_box(&pm, (95, 168, 220), 6, (12.40, 9.17, 12.82, 9.59)),
        "the band must reach t 4.0 - the 1.5x thickness"
    );
    assert!(
        has_color_in_box(&pm, (76, 136, 180), 6, (11.13, 14.33, 11.55, 14.75)),
        "the band must reach t 7.5 - the 1.5x thickness"
    );
    // The band stays INSIDE its chords — BOTH blues checked in BOTH
    // bound boxes. No blue nearer the mouth than the upper one (t =
    // 3.625; the probe sits at t = 3.15 on the light half, clear of the
    // drop and the handle)...
    assert_eq!(
        count_color_in_box(&pm, (95, 168, 220), 6, (13.30, 7.50, 13.72, 7.92))
            + count_color_in_box(&pm, (76, 136, 180), 6, (13.30, 7.50, 13.72, 7.92)),
        0,
        "the band must start at t 3.625 - no blue nearer the mouth"
    );
    // ...and none nearer the base than the lower one (t = 7.975; the
    // probe sits at t = 8.45 on the shadow half, clear of the drop's
    // belly).
    assert_eq!(
        count_color_in_box(&pm, (95, 168, 220), 6, (11.67, 15.11, 12.09, 15.53))
            + count_color_in_box(&pm, (76, 136, 180), 6, (11.67, 15.11, 12.09, 15.53)),
        0,
        "the band must end at t 7.975 - no blue nearer the base"
    );
    // The bail handle: an ink strip rising up-and-right over the lid...
    assert!(
        has_color_in_box(&pm, (52, 58, 64), 10, (11.25, 5.65, 11.70, 6.10)),
        "the bail handle strip missing"
    );
    // ...rooted ON the visible wall ~2.6 units below the rim: ink where
    // only the root can be (the rim never reaches this far down at this x,
    // and the drop cannot reach x 10).
    assert!(
        has_color_in_box(&pm, (52, 58, 64), 10, (9.95, 9.17, 10.37, 9.59)),
        "the handle's root must sit on the wall below the rim"
    );
    // ...drawn OVER the facets: no facet color survives inside the strip's
    // span (the box straddles the strip a unit above the root — the
    // owner's z-order rule: the handle attaches to the VISIBLE wall).
    assert_eq!(
        count_color_in_box(&pm, (168, 178, 188), 6, (10.30, 8.24, 10.72, 8.66)),
        0,
        "the light facet must be under the handle"
    );
    assert_eq!(
        count_color_in_box(&pm, (134, 144, 154), 6, (10.30, 8.24, 10.72, 8.66)),
        0,
        "the dark facet must be under the handle"
    );
    // ...and its tip stops SHORT of the icon's top edge (the little gap;
    // the seventh pass grew the handle 7.5 -> 8.25 — the top ink reaches
    // only to y ~1.05, still clear of y 0.90).
    assert_eq!(
        count_color_in_box(&pm, (52, 58, 64), 40, (6.0, 0.20, 14.40, 0.90)),
        0,
        "the handle must stop short of the icon's top"
    );
    // The growth is REAL: ink near the new top — a box the old 7.5
    // handle's ink (top ~1.76) never reached.
    assert!(
        has_color_in_box(&pm, (52, 58, 64), 10, (12.80, 1.15, 13.20, 1.45)),
        "the longer handle must reach y ~1.1..1.5"
    );
    // THE DROP (CANDIDATE 1's textbook teardrop): the neck hangs from the
    // mouth's LEFT CORNER — the seventh pass moved it there (left and a
    // touch lower vs the old pour chord; the tip aimed at the outline's
    // center at the corner, so it tucks into the rim ink by
    // construction)...
    assert!(
        has_color_in_box(&pm, (95, 168, 220), 6, (3.75, 10.72, 4.10, 11.15)),
        "the drop's neck missing at the corner"
    );
    // ...and the round belly fills the lower left...
    assert!(
        has_color_in_box(&pm, (95, 168, 220), 6, (3.20, 14.60, 4.80, 16.40)),
        "the drop's belly missing at the lower left"
    );
    // ...drawn OVER everything: the flank's ink runs under the belly's
    // right flank around (5.9..6.1, 14.1..14.5) — the drop's paint must
    // cover the ink there.
    assert_eq!(
        count_color_in_box(&pm, (52, 58, 64), 40, (5.85, 14.10, 6.15, 14.45)),
        0,
        "the flank's ink must be under the drop (the drop paints LAST)"
    );
    assert!(
        has_color_in_box(&pm, (95, 168, 220), 6, (5.85, 14.10, 6.15, 14.45)),
        "the drop must paint over the flank ink"
    );
    // ...but its bottom stays ABOVE the can's lowest corner (b1 y 20.08) —
    // the standing rule (the drop bottoms out at y 18.58).
    assert_eq!(
        count_color_in_box(&pm, (95, 168, 220), 6, (2.0, 18.75, 8.2, 19.95)),
        0,
        "the drop's bottom must not pass the can's lowest corner"
    );
    // The seventh pass moved the drop LEFT: the belly's left edge now
    // sits at x ~1.02 — blue is EXPECTED just right of x 0.80, but never
    // across it (the icon's left-margin guard; the fifth pass's
    // oversized belly reached x 0.27).
    assert_eq!(
        count_color_in_box(&pm, (95, 168, 220), 6, (0.0, 13.0, 0.80, 17.5)),
        0,
        "the drop must keep the icon's left margin"
    );
    assert_eq!(
        count_color_in_box(&pm, (95, 168, 220), 6, (0.5, 20.3, 11.0, 23.5)),
        0,
        "no puddle below the drop"
    );
    // ...and beyond the band the lower right keeps the bare facets: no
    // paint past the band's right end (its corner tops out at
    // (18.00, 10.45)).
    assert_eq!(
        count_color_in_box(&pm, (95, 168, 220), 6, (18.25, 10.70, 23.30, 16.00)),
        0,
        "no paint at the lower right beyond the band"
    );
    // The lid is closed: no paint surface at the top (the probe area holds
    // only facets and the handle's ink; its lower right stays shy of the
    // band's raised top chord — that one has its own absence probe).
    assert_eq!(
        count_color_in_box(&pm, (95, 168, 220), 6, (11.50, 5.30, 13.90, 7.30)),
        0,
        "the lid is closed - no paint surface at the top"
    );
}

#[test]
fn the_wand_mark_is_a_rod_with_a_four_point_sparkle() {
    // The wand's panel row + the Select button's mode-aware mark —
    // monochrome ink like the rest of the Select family.
    let ink = Color32::from_gray(64);
    let pm = rasterize_select_icon(SelectIcon::Wand, 48, ink).expect("px is in 1..=256");
    assert!(
        has_color(&pm, (64, 64, 64), 8),
        "the ink rod/sparkle missing"
    );
}
