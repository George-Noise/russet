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
fn fill_is_the_big_centered_closed_can_with_a_bail_handle_pouring_a_little() {
    // Owner's fourth-pass feedback 2026-12-02: the third pass RUINED the
    // drop by fusing it with the jet — "the drop must be like the previous
    // iteration, only bigger; leave the stream up to the drop as is, and a
    // collision doesn't matter — draw the drop LAST and it covers the
    // stream's flaws" — and made the handle wrong: "it must not reach the
    // can's top; it is also too short — a touch longer than the can's
    // radius (half the top/bottom edge's length); and it must be drawn
    // over everything, because it attaches to the visible part of the
    // wall". The look pinned here: the BIG can CENTERED (its rotated
    // rectangle symmetric about (12, 12)) with the closed lid; the
    // UNTOUCHED thin jet (right-to-left, cresting just inside the left
    // lip); the SECOND-pass standalone teardrop at the doubled size
    // hanging from the jet's end, FILLED AFTER it (over its bottom), its
    // belly's bottom ABOVE the can's lowest corner; the ink bail strip
    // rooted ON the wall below the rim, a touch longer than the can's
    // radius, rising up-and-right at 10 degrees, drawn LAST over the
    // facets/rim/jet/drop, its tip short of the icon's top. No puddle, no
    // mouth disc.
    // Rasterized at 96 px, not the 48 px convention: the jet is only 0.9
    // logical units wide — 1.8 px at 48, where its anti-aliased core never
    // reaches the pure palette color for the color probes to find.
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
    // The can is CENTERED: the rotated rectangle's four corners sit
    // symmetric about (12, 12) — each probe's center-mirror is another
    // corner of the four (the old pail had nothing near the mirrors).
    for pt in [(3.02, 11.22), (11.22, 3.02), (12.78, 20.98), (20.98, 12.78)] {
        assert!(
            has_opaque_near(&pm, pt, 0.7),
            "the can's rectangle corner {pt:?} is missing"
        );
    }
    // The CLOSED lid: the mouth edge is one plain ink stroke like the base —
    // probed mid-edge, away from the pour's crest and the handle's root.
    assert!(
        has_color_in_box(&pm, (52, 58, 64), 10, (4.9, 8.3, 5.9, 9.3)),
        "the stroked lid edge missing"
    );
    // The pour crests the mouth edge just inside the LEFT lip (right-to-left)...
    assert!(
        has_color_in_box(&pm, (95, 168, 220), 6, (3.2, 9.6, 4.6, 11.0)),
        "the pour's crest missing"
    );
    // ...falls as the thin jet beside the left flank — UNTOUCHED this pass...
    assert!(
        has_color_in_box(&pm, (95, 168, 220), 6, (2.7, 12.0, 4.2, 15.2)),
        "the pour jet missing"
    );
    // ...and the STANDALONE teardrop hangs from its end: the tip reaches
    // BELOW the jet's bottom chord (y 15.7) — only the drop paints there.
    assert!(
        has_color_in_box(&pm, (95, 168, 220), 6, (3.2, 15.9, 3.8, 16.5)),
        "the drop's tip must hang from the jet's end"
    );
    // ...and the round belly fills the lower left...
    assert!(
        has_color_in_box(&pm, (95, 168, 220), 6, (1.2, 17.0, 5.8, 20.4)),
        "the drop's belly missing at the lower left"
    );
    // ...but its bottom stays ABOVE the can's lowest corner (y 20.98) —
    // the owner's fourth-pass rule.
    assert_eq!(
        count_color_in_box(&pm, (95, 168, 220), 6, (0.4, 21.0, 6.6, 23.4)),
        0,
        "the drop's bottom must not pass the can's lowest corner"
    );
    // The bail handle: an ink strip rising up-and-right over the lid...
    assert!(
        has_color_in_box(&pm, (52, 58, 64), 10, (9.0, 3.5, 9.7, 4.1)),
        "the bail handle strip missing"
    );
    // ...rooted ON the visible wall ~2 units below the rim: ink where only
    // the root can be (the rim's stroke never reaches y 7.9 at this x).
    assert!(
        has_color_in_box(&pm, (52, 58, 64), 10, (8.3, 7.9, 8.8, 8.4)),
        "the handle's root must sit on the wall below the rim"
    );
    // ...drawn OVER the facets: no facet color survives inside the strip's
    // root span (the box straddles the two facets' seam — the owner's
    // z-order rule: the handle attaches to the VISIBLE wall).
    assert_eq!(
        count_color_in_box(&pm, (168, 178, 188), 6, (8.45, 8.05, 8.95, 8.55)),
        0,
        "the light facet must be under the handle's root"
    );
    assert_eq!(
        count_color_in_box(&pm, (134, 144, 154), 6, (8.45, 8.05, 8.95, 8.55)),
        0,
        "the dark facet must be under the handle's root"
    );
    // ...and its tip stops SHORT of the icon's top edge (the little gap).
    assert_eq!(
        count_color_in_box(&pm, (52, 58, 64), 40, (5.5, 0.15, 10.0, 1.55)),
        0,
        "the handle must stop short of the icon's top"
    );
    // A LITTLE only: no puddle below the drop, no paint anywhere at the
    // lower right — the pour runs right-to-left — and NO paint surface at
    // the top: the lid is closed.
    assert_eq!(
        count_color_in_box(&pm, (95, 168, 220), 6, (0.5, 23.0, 10.0, 23.5)),
        0,
        "the pour must stay little — no puddle below the drop"
    );
    assert_eq!(
        count_color_in_box(&pm, (95, 168, 220), 6, (12.0, 13.0, 23.5, 23.5)),
        0,
        "no paint at the lower right — the pour runs right-to-left only"
    );
    assert_eq!(
        count_color_in_box(&pm, (95, 168, 220), 6, (6.5, 5.5, 12.5, 11.5)),
        0,
        "the lid is closed — no paint surface at the top"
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
