//! The miniature's corner cutters and border ring (owner bug report
//! 2026-12-14, rebuilt as HARD-EDGED meshes on the owner's follow-up
//! 2026-12-15 — the stray pixels were still visible because the feathered
//! shapes left the border band partially covered): the checker/picture
//! tips between the rounded border's arc and the square corner are cut
//! back with the row's own background color, the ring covers its band at
//! full alpha, both in every theme and on every row state (selected,
//! dragged, plain).

use super::super::thumbnail::{miniature_border_ring, miniature_corner_cutters};
use super::super::*;
use super::common::layers_pass_output;

use eframe::egui::{self, Color32};

/// The cutter mesh's per-corner vertex groups (the fan layout: the first
/// vertex is the outside point, then the edge points and the arc samples).
fn cutter_fan_points(mesh: &egui::Mesh) -> Vec<Vec<egui::Pos2>> {
    let per_corner = 3 + MINIATURE_ARC_SAMPLES + 1; // outside + edge + arc + edge
    (0..mesh.vertices.len() / per_corner)
        .map(|corner| {
            (0..per_corner)
                .map(|i| mesh.vertices[corner * per_corner + i].pos)
                .collect()
        })
        .collect()
}

#[test]
fn every_corner_gets_one_cutter_in_the_row_color() {
    let fitted = egui::Rect::from_min_size(egui::pos2(100.0, 200.0), egui::Vec2::new(64.0, 21.0));
    let color = Color32::from_rgb(10, 20, 30);

    let mesh = miniature_corner_cutters(fitted, MINIATURE_CORNER_RADIUS, color);

    assert_eq!(
        mesh.vertices.len() % (3 + MINIATURE_ARC_SAMPLES + 1),
        0,
        "whole fan groups — one per corner"
    );
    for vertex in &mesh.vertices {
        assert_eq!(vertex.color, color, "the cutter blends into the row fill");
    }
    assert!(!mesh.indices.is_empty(), "the cutter fan carries triangles");
}

#[test]
fn the_cutter_hugs_the_border_arc_and_stays_in_the_corner() {
    let fitted = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::Vec2::new(64.0, 48.0));
    let r = MINIATURE_CORNER_RADIUS;
    let tl_center = egui::pos2(r, r); // the border arc's center at the top-left corner

    let mesh = miniature_corner_cutters(fitted, r, Color32::RED);

    // The first corner group is the top-left one: its arc samples ride
    // the border's arc (radius from the arc center), and the whole group
    // stays near its corner (inside the rect expanded by the pad).
    let groups = cutter_fan_points(&mesh);
    let group = &groups[0];
    // The arc samples sit after the two outside/edge points.
    let arc_samples = &group[2..2 + MINIATURE_ARC_SAMPLES + 1];
    for point in arc_samples.iter().copied() {
        let d = (point - tl_center).length();
        assert!(
            (d - r).abs() < 0.05,
            "the sample {point:?} rides the radius-{r} arc (measured {d})"
        );
    }
    for point in group.iter() {
        assert!(
            fitted.expand(CUTTER_PAD_PT + 0.1).contains(*point),
            "the cutter stays at its corner: {point:?}"
        );
    }
}

#[test]
fn the_cutter_polygon_extends_past_the_rect_to_seal_the_tip() {
    // The straight edges sit CUTTER_PAD_PT outside the fitted rect, so
    // the hard-edged mesh covers the square corner tip completely.
    let fitted = egui::Rect::from_min_size(egui::pos2(50.0, 60.0), egui::Vec2::new(64.0, 48.0));

    let mesh = miniature_corner_cutters(fitted, MINIATURE_CORNER_RADIUS, Color32::RED);

    let groups = cutter_fan_points(&mesh);
    let first = groups[0][0];
    assert_eq!(
        first,
        egui::pos2(fitted.left() - CUTTER_PAD_PT, fitted.top() - CUTTER_PAD_PT),
        "the top-left cutter starts outside the corner"
    );
}

#[test]
fn a_miniature_narrower_than_the_radius_clamps_the_arc() {
    // A 2×48 miniature: the border's radius clamps to half the width
    // (1 pt) — the cutters follow the CLAMPED arc, not the requested one
    // (egui clamps the border stroke the same way).
    let fitted = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::Vec2::new(2.0, 48.0));

    let mesh = miniature_corner_cutters(fitted, MINIATURE_CORNER_RADIUS, Color32::RED);

    let groups = cutter_fan_points(&mesh);
    assert_eq!(groups.len(), 4, "still one polygon per corner");
    let tl_center = egui::pos2(1.0, 1.0); // the clamped arc's center
    let arc_samples = &groups[0][2..2 + MINIATURE_ARC_SAMPLES + 1];
    for point in arc_samples.iter().copied() {
        let d = (point - tl_center).length();
        assert!(
            (d - 1.0).abs() < 0.05,
            "the sample {point:?} rides the clamped 1 pt arc (measured {d})"
        );
    }
}

#[test]
fn the_border_ring_covers_its_band_at_full_alpha() {
    // The ring is a concentric annulus: every vertex rides either the
    // outer rounded outline (radius r) or the inner one (radius r −
    // width) around the SAME arc centers, and every vertex carries the
    // border color at FULL alpha (the former anti-aliased stroke's arc
    // peaked at ~50 % and the content bled through).
    let fitted = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::Vec2::new(64.0, 48.0));
    let r = MINIATURE_CORNER_RADIUS;
    let width = 1.0;
    let color = Color32::from_rgb(200, 10, 10);

    let mesh = miniature_border_ring(fitted, r, width, color);

    let outer_count = 4 * (MINIATURE_ARC_SAMPLES + 1);
    assert_eq!(mesh.vertices.len(), 2 * outer_count, "outer + inner loops");
    for (i, vertex) in mesh.vertices.iter().enumerate() {
        assert_eq!(
            vertex.color, color,
            "the ring vertex {i} is the border color"
        );
        // The loops walk the corners in the same order: TL, TR, BR, BL —
        // the inner loop repeats it.
        let corner_index = (i % outer_count) / (MINIATURE_ARC_SAMPLES + 1);
        let center = match corner_index {
            0 => egui::pos2(fitted.left() + r, fitted.top() + r),
            1 => egui::pos2(fitted.right() - r, fitted.top() + r),
            2 => egui::pos2(fitted.right() - r, fitted.bottom() - r),
            _ => egui::pos2(fitted.left() + r, fitted.bottom() - r),
        };
        let expected_radius = if i < outer_count { r } else { r - width };
        let d = (vertex.pos - center).length();
        assert!(
            (d - expected_radius).abs() < 0.05,
            "the ring vertex {i} rides the radius-{expected_radius} outline (measured {d})"
        );
    }
}

#[test]
fn the_ring_and_the_cutters_share_the_outer_arc_samples() {
    // The two meshes tile without a seam: the ring's outer loop and the
    // cutters' arc samples are the same points (the same sampler).
    let fitted = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::Vec2::new(64.0, 48.0));
    let r = MINIATURE_CORNER_RADIUS;

    let ring = miniature_border_ring(fitted, r, 1.0, Color32::BLUE);
    let cutters = miniature_corner_cutters(fitted, r, Color32::RED);

    let ring_outer = &ring.vertices[..4 * (MINIATURE_ARC_SAMPLES + 1)];
    let cutter_arc = &cutter_fan_points(&cutters)[0][2..2 + MINIATURE_ARC_SAMPLES + 1];
    // The TL arc of the ring = the first corner group of the outline.
    for (ring_vertex, cutter_vertex) in ring_outer.iter().zip(cutter_arc.iter()) {
        assert_eq!(
            ring_vertex.pos, *cutter_vertex,
            "the ring's outer TL arc and the cutter's arc share the samples"
        );
    }
}

#[test]
fn the_selected_row_cuts_its_miniature_with_the_selection_fill() {
    // End to end: the ACTIVE row's thumbnail cutters carry the theme's
    // selection fill (the exact color the specks used to contrast
    // against), a plain row's carry the window fill.
    let mut app = App::new_headless();
    app.add_layer(); // one active row + one plain row
    let ctx = egui::Context::default();
    // Advancing wall-clock time: the window's fade-in animation completes,
    // so the painted colors carry FULL opacity (a fresh headless context
    // never advances time on its own — the openness stalls mid-fade and
    // every fill arrives alpha-halved).
    for seconds in [0.0, 0.25, 0.5, 2.0] {
        let input = egui::RawInput {
            time: Some(seconds),
            ..Default::default()
        };
        let mut output = ctx.run_pass(input, |ctx| app.layers_window(ctx));
        output.textures_delta.clear();
    }
    let theme = ctx.theme();
    let selection_fill = ctx.style_of(theme).visuals.selection.bg_fill;
    let window_fill = ctx.style_of(theme).visuals.window_fill;

    let output = layers_pass_output(&ctx, vec![], &mut app);
    let mut cutter_fills = Vec::new();
    collect_cutter_fills(&output.shapes, &mut cutter_fills);

    assert!(
        cutter_fills.contains(&selection_fill),
        "the selected row's cutters blend into the selection fill"
    );
    assert!(
        cutter_fills.contains(&window_fill),
        "the plain rows' cutters blend into the window fill"
    );
}

/// Flattens every cutter mesh's vertex colors out of the pass shapes.
fn collect_cutter_fills(shapes: &[egui::epaint::ClippedShape], out: &mut Vec<Color32>) {
    for clipped in shapes {
        walk(&clipped.shape, out);
    }
}

fn walk(shape: &egui::Shape, out: &mut Vec<Color32>) {
    match shape {
        egui::Shape::Vec(nested) => {
            for nested in nested {
                walk(nested, out);
            }
        }
        egui::Shape::Mesh(mesh) => {
            for vertex in &mesh.vertices {
                out.push(vertex.color);
            }
        }
        _ => {}
    }
}
