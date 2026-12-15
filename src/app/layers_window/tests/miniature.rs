//! The miniature's corner cutters (owner bug report 2026-12-14): the
//! checker/picture tips between the rounded border's arc and the square
//! corner are cut back with the row's own background color, in both
//! themes and on every row state (selected, dragged, plain).

use super::super::*;
use super::common::layers_pass_output;

use eframe::egui::{self, Color32};

/// The cutter polygons of one helper run, flattened (each cutter is a
/// `Shape::Path`).
fn cutter_paths(shapes: &[egui::Shape]) -> Vec<&egui::epaint::PathShape> {
    shapes
        .iter()
        .filter_map(|shape| match shape {
            egui::Shape::Path(path) => Some(path),
            _ => None,
        })
        .collect()
}

#[test]
fn every_corner_gets_one_cutter_in_the_row_color() {
    let fitted = egui::Rect::from_min_size(egui::pos2(100.0, 200.0), egui::Vec2::new(64.0, 21.0));
    let color = Color32::from_rgb(10, 20, 30);

    let shapes = miniature_corner_cutters(fitted, MINIATURE_CORNER_RADIUS, color);

    let paths = cutter_paths(&shapes);
    assert_eq!(paths.len(), 4, "one polygon per corner");
    for path in &paths {
        assert_eq!(path.fill, color, "the cutter blends into the row fill");
        assert!(path.stroke.is_empty(), "no stroke — the fill only");
        assert!(path.closed, "a filled cutter is a closed polygon");
    }
}

#[test]
fn the_cutter_hugs_the_border_arc_and_stays_in_the_corner() {
    let fitted = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::Vec2::new(64.0, 48.0));
    let r = MINIATURE_CORNER_RADIUS;
    let tl_center = egui::pos2(r, r); // the border arc's center at the top-left corner

    let shapes = miniature_corner_cutters(fitted, r, Color32::RED);

    let paths = cutter_paths(&shapes);
    // The first cutter is the top-left one: every arc sample sits ON the
    // border's arc (radius from the arc center), and the whole polygon
    // stays near its corner (inside the rect expanded by the pad).
    let path = paths[0];
    let arc_samples = &path.points[2..2 + 7]; // after the two outside points
    for point in arc_samples.iter().copied() {
        let d = (point - tl_center).length();
        assert!(
            (d - r).abs() < 0.05,
            "the sample {point:?} rides the radius-{r} arc (measured {d})"
        );
    }
    for point in &path.points {
        assert!(
            fitted.expand(CUTTER_PAD_PT + 0.1).contains(*point),
            "the cutter stays at its corner: {point:?}"
        );
    }
}

#[test]
fn the_cutter_polygon_extends_past_the_rect_to_seal_the_tip() {
    // The straight edges sit CUTTER_PAD_PT outside the fitted rect, so
    // the anti-aliased fill covers the square corner tip completely.
    let fitted = egui::Rect::from_min_size(egui::pos2(50.0, 60.0), egui::Vec2::new(64.0, 48.0));

    let shapes = miniature_corner_cutters(fitted, MINIATURE_CORNER_RADIUS, Color32::RED);

    let path = cutter_paths(&shapes)[0];
    let first = path.points[0];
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

    let shapes = miniature_corner_cutters(fitted, MINIATURE_CORNER_RADIUS, Color32::RED);

    let paths = cutter_paths(&shapes);
    assert_eq!(paths.len(), 4, "still one polygon per corner");
    let tl_center = egui::pos2(1.0, 1.0); // the clamped arc's center
    let arc_samples = &paths[0].points[2..2 + 7];
    for point in arc_samples.iter().copied() {
        let d = (point - tl_center).length();
        assert!(
            (d - 1.0).abs() < 0.05,
            "the sample {point:?} rides the clamped 1 pt arc (measured {d})"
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

/// Flattens every cutter polygon's fill color out of the pass shapes.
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
        egui::Shape::Path(path) => out.push(path.fill),
        _ => {}
    }
}
