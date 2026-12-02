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
fn fill_is_the_tilted_square_can_with_a_label_band_and_a_hanging_drop() {
    // Owner's fifth-pass feedback 2026-12-02 (four requests, one look —
    // candidate 1 of 3): the rectangle becomes a SQUARE (the side = the
    // rectangle's smaller side, the 11.6 mouth edge); a liquid-blue LABEL
    // band wraps the barrel; the bail handle grows LONGER (7.5, 1.3x the
    // radius) and its root moves further from the lid (2.6 down the axis);
    // the fourth pass's jet + drop are DELETED and a new CLASSIC water
    // drop hangs from where the stream used to start (the pour chord just
    // inside the left lip), 1.5x the old drop (belly radius 4.2), filled
    // LAST over everything — the collision concern is dropped outright.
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
    // The SQUARE: the four corners sit symmetric about (12, 12) — each
    // probe's center-mirror is another corner of the four.
    for pt in [(3.80, 12.0), (12.0, 3.80), (20.20, 12.0), (12.0, 20.20)] {
        assert!(
            has_opaque_near(&pm, pt, 0.7),
            "the square's corner {pt:?} is missing"
        );
    }
    // The CLOSED lid: the mouth edge is one plain ink stroke like the base —
    // probed mid-edge, away from the drop's tip and the handle's root.
    assert!(
        has_color_in_box(&pm, (52, 58, 64), 10, (7.6, 7.6, 8.2, 8.2)),
        "the stroked lid edge missing"
    );
    // The LABEL band: liquid blue across the base half of the barrel, on
    // BOTH facets (the two probe points sit on the band's chord t = 8.6,
    // two units either side of the axis seam: (15.39, 12.57) light,
    // (12.57, 15.39) dark).
    assert!(
        has_color_in_box(&pm, (95, 168, 220), 6, (15.1, 12.3, 15.7, 12.9)),
        "the band's light-facet half missing"
    );
    assert!(
        has_color_in_box(&pm, (95, 168, 220), 6, (12.3, 15.1, 12.9, 15.7)),
        "the band's dark-facet half missing"
    );
    // The band stays INSIDE the silhouette: the rim's ink crosses the
    // band's left end (the left edge at t = 7.5), and no blue paints just
    // above it (t = 7.0, on the dark facet, clear of the drop).
    assert!(
        has_color_in_box(&pm, (52, 58, 64), 10, (8.8, 17.0, 9.4, 17.6)),
        "the rim ink bounding the band's left end missing"
    );
    assert_eq!(
        count_color_in_box(&pm, (95, 168, 220), 6, (11.2, 14.0, 11.7, 14.5)),
        0,
        "the band must start at t 7.5 — no blue nearer the mouth"
    );
    // The bail handle: an ink strip rising up-and-right over the lid...
    assert!(
        has_color_in_box(&pm, (52, 58, 64), 10, (10.7, 2.0, 11.4, 2.7)),
        "the bail handle strip missing"
    );
    // ...rooted ON the visible wall ~2.6 units below the rim: ink where
    // only the root can be (the rim's stroke never reaches y 9.4 at this x,
    // and the drop cannot reach x 9.7).
    assert!(
        has_color_in_box(&pm, (52, 58, 64), 10, (9.4, 9.4, 10.0, 10.0)),
        "the handle's root must sit on the wall below the rim"
    );
    // ...drawn OVER the facets: no facet color survives inside the strip's
    // span (the box straddles the strip a unit above the root — the
    // owner's z-order rule: the handle attaches to the VISIBLE wall).
    assert_eq!(
        count_color_in_box(&pm, (168, 178, 188), 6, (9.65, 8.50, 10.15, 9.00)),
        0,
        "the light facet must be under the handle"
    );
    assert_eq!(
        count_color_in_box(&pm, (134, 144, 154), 6, (9.65, 8.50, 10.15, 9.00)),
        0,
        "the dark facet must be under the handle"
    );
    // ...and its tip stops SHORT of the icon's top edge (the little gap).
    assert_eq!(
        count_color_in_box(&pm, (52, 58, 64), 40, (5.5, 0.15, 11.5, 1.70)),
        0,
        "the handle must stop short of the icon's top"
    );
    // The DROP: the neck hangs from the pour chord at the lip...
    assert!(
        has_color_in_box(&pm, (95, 168, 220), 6, (4.3, 12.7, 5.5, 13.3)),
        "the drop's neck missing at the lip"
    );
    // ...and the round belly fills the lower left...
    assert!(
        has_color_in_box(&pm, (95, 168, 220), 6, (3.0, 14.5, 6.5, 18.5)),
        "the drop's belly missing at the lower left"
    );
    // ...drawn OVER everything: the can's lower-left edge (the flank, x - y
    // = -8.2) passes through the belly at (6.96, 15.16) — the drop's paint
    // must cover the edge's ink there.
    assert_eq!(
        count_color_in_box(&pm, (52, 58, 64), 40, (6.6, 14.8, 7.3, 15.5)),
        0,
        "the flank's ink must be under the drop (the drop paints LAST)"
    );
    assert!(
        has_color_in_box(&pm, (95, 168, 220), 6, (6.6, 14.8, 7.3, 15.5)),
        "the drop must paint over the flank crossing"
    );
    // ...but its bottom stays ABOVE the can's lowest corner (b1 y 20.20) —
    // the standing rule.
    assert_eq!(
        count_color_in_box(&pm, (95, 168, 220), 6, (0.4, 20.3, 7.0, 23.4)),
        0,
        "the drop's bottom must not pass the can's lowest corner"
    );
    // The OLD stream is gone: no blue where the fourth pass's pour crest
    // used to hang (the old root chord ran (3.41, 10.83) - (4.40, 9.84),
    // above the new rim and clear of the new drop's belly).
    assert_eq!(
        count_color_in_box(&pm, (95, 168, 220), 6, (3.5, 9.6, 4.3, 10.4)),
        0,
        "the old pour crest must be gone above the rim"
    );
    assert_eq!(
        count_color_in_box(&pm, (95, 168, 220), 6, (0.5, 21.5, 10.0, 23.5)),
        0,
        "no puddle below the drop"
    );
    // ...and beyond the band the lower right keeps the bare facets: no
    // paint past the band's chord (x + y > 29.6 there is band-free).
    assert_eq!(
        count_color_in_box(&pm, (95, 168, 220), 6, (16.0, 15.0, 23.5, 23.5)),
        0,
        "no paint at the lower right beyond the band"
    );
    // The lid is closed: no paint surface at the top (the probe area holds
    // only facets and the handle's ink).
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
