//! The thumbnail machinery: the premultiplied box-average resample, the
//! upscale/downscale paths, the texture size + keying, the checker tones
//! and the checker's AREA (the fitted canvas miniature only — the
//! letterbox margins stay the plain row background, owner request
//! 2026-12-14).

use super::super::thumbnail::{
    CHECKER_SQUARE_PT, checker_alt, checker_shapes, fit_size, thumbnail_image,
};
use super::super::*;
use super::common::layers_pass;

use eframe::egui;

#[test]
fn the_thumbnail_averages_each_source_box_premultiplied() {
    let mut px = tiny_skia::Pixmap::new(2, 2).expect("2x2 pixmap allocates");
    // Top-left: opaque red; the rest: transparent black (premultiplied 0).
    let red = tiny_skia::PremultipliedColorU8::from_rgba(255, 0, 0, 255).expect("opaque red");
    px.pixels_mut()[0] = red;

    let img = thumbnail_image(&px, 1, 1);

    assert_eq!(img.size, [1, 1]);
    // The premultiplied box average: 255/4 on the red and alpha channels,
    // the transparent pixels contributing zeros — no straight-alpha halo.
    assert_eq!(
        img.pixels[0],
        egui::Color32::from_rgba_premultiplied(63, 0, 0, 63)
    );
}

#[test]
fn the_thumbnail_upscale_fills_from_the_single_source_pixel() {
    let mut px = tiny_skia::Pixmap::new(1, 1).expect("1x1 pixmap allocates");
    px.fill(tiny_skia::Color::WHITE);

    let img = thumbnail_image(&px, 2, 2);

    assert_eq!(img.size, [2, 2]);
    assert!(
        img.pixels.iter().all(|c| *c == egui::Color32::WHITE),
        "the single white pixel fills every target pixel"
    );
}

#[test]
fn the_thumbnail_downscale_tiles_the_source_exactly() {
    let mut px = tiny_skia::Pixmap::new(5, 1).expect("5x1 pixmap allocates");
    for (i, cell) in px.pixels_mut().iter_mut().enumerate() {
        let v = (i * 50 + 25) as u8;
        *cell = tiny_skia::PremultipliedColorU8::from_rgba(v, v, v, 255).expect("opaque gray");
    }

    let img = thumbnail_image(&px, 2, 1);

    // 5→2: boxes [0,3) and [3,5) — every source pixel exactly once.
    // Box 0: (25+75+125)/3 = 75; box 1: (175+225)/2 = 200.
    assert_eq!(img.size, [2, 1]);
    assert_eq!(img.pixels[0], egui::Color32::from_rgb(75, 75, 75));
    assert_eq!(img.pixels[1], egui::Color32::from_rgb(200, 200, 200));
}

#[test]
fn the_row_thumbnail_texture_has_the_fitted_size() {
    let mut app = App::new_headless(); // the 800×600 canvas: 4:3 fills the box
    app.add_layer();
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }

    assert_eq!(app.layer_thumbs.len(), 2);
    let (fw, fh) = fit_size(800, 600, THUMB_WIDTH, THUMB_HEIGHT);
    for slot in &app.layer_thumbs {
        let t = slot.as_ref().expect("the thumbnail texture built");
        assert_eq!(t.tex.size(), [fw as usize, fh as usize]);
    }
}

#[test]
fn the_thumbnail_key_is_the_layer_state() {
    let mut app = App::new_headless();
    let ctx = egui::Context::default();

    for _ in 0..2 {
        layers_pass(&ctx, vec![], &mut app);
    }

    let head = app
        .layers
        .layer_head(0)
        .expect("the Start root is the head");
    let t = app.layer_thumbs[0].as_ref().expect("the thumbnail built");
    let (w, h) = {
        let px = app.layers.layer(0).expect("the layer exists").pixmap();
        (px.width(), px.height())
    };
    assert_eq!(t.key, (w, h, Some(head)));
}

#[test]
fn the_checker_steps_toward_the_middle_in_both_themes() {
    // Dark theme: the near-black extreme background steps LIGHTER.
    let dark = egui::Color32::from_gray(24);
    assert_eq!(checker_alt(dark), egui::Color32::from_gray(48));
    // Light theme: the near-white extreme background steps DARKER (the
    // base clamps to 247 first, so the step lands on 223).
    let light = egui::Color32::from_gray(255);
    assert_eq!(checker_alt(light), egui::Color32::from_gray(223));
    // Mid grays pick the darker step (the >= 128 branch).
    assert_eq!(
        checker_alt(egui::Color32::from_gray(128)),
        egui::Color32::from_gray(104)
    );
}

/// Unwraps the checker shapes back into their tile rects (every shape
/// `checker_shapes` builds is one filled rect).
fn tile_rects(shapes: Vec<egui::Shape>) -> Vec<egui::Rect> {
    shapes
        .into_iter()
        .map(|shape| match shape {
            egui::Shape::Rect(rect_shape) => rect_shape.rect,
            other => panic!("a filled-rect checker tile, got: {other:?}"),
        })
        .collect()
}

#[test]
fn the_checker_covers_only_the_fitted_canvas_area() {
    // The owner's report (2026-12-14): a 600×200 canvas letterboxes to a
    // 64×21 miniature inside the 64×48 box — the checker must follow the
    // MINIATURE, leaving the box's vertical margins plain.
    let (fw, fh) = fit_size(600, 200, THUMB_WIDTH, THUMB_HEIGHT);
    assert_eq!((fw, fh), (64.0, 21.0), "the wide canvas fills the width");
    let box_rect = egui::Rect::from_min_size(
        egui::pos2(100.0, 50.0),
        egui::Vec2::new(THUMB_WIDTH, THUMB_HEIGHT),
    );
    let fitted = egui::Rect::from_center_size(box_rect.center(), egui::Vec2::new(fw, fh));

    let tiles = tile_rects(checker_shapes(
        fitted,
        CHECKER_SQUARE_PT,
        egui::Color32::from_gray(24),
        egui::Color32::from_gray(48),
    ));

    assert!(!tiles.is_empty(), "a non-empty area tiles");
    for tile in &tiles {
        assert!(
            fitted.contains_rect(*tile),
            "tile {tile:?} escapes the canvas miniature {fitted:?}"
        );
    }
    // The tiles tile the miniature edge to edge: their union IS it —
    // nothing painted in the box's letterbox margins above or below.
    let union_min_x = tiles.iter().map(|t| t.min.x).fold(f32::MAX, f32::min);
    let union_max_x = tiles.iter().map(|t| t.max.x).fold(f32::MIN, f32::max);
    let union_min_y = tiles.iter().map(|t| t.min.y).fold(f32::MAX, f32::min);
    let union_max_y = tiles.iter().map(|t| t.max.y).fold(f32::MIN, f32::max);
    assert_eq!(union_min_x, fitted.min.x);
    assert_eq!(union_max_x, fitted.max.x);
    assert_eq!(union_min_y, fitted.min.y);
    assert_eq!(union_max_y, fitted.max.y);
}

#[test]
fn the_tall_canvas_checker_fills_only_the_miniature_width() {
    // The 200×600 canvas: a 16×48 miniature centered in the box — the
    // checker paints nowhere along the left/right letterbox margins.
    let (fw, fh) = fit_size(200, 600, THUMB_WIDTH, THUMB_HEIGHT);
    assert_eq!((fw, fh), (16.0, 48.0), "the tall canvas fills the height");
    let box_rect = egui::Rect::from_min_size(
        egui::pos2(100.0, 50.0),
        egui::Vec2::new(THUMB_WIDTH, THUMB_HEIGHT),
    );
    let fitted = egui::Rect::from_center_size(box_rect.center(), egui::Vec2::new(fw, fh));

    let tiles = tile_rects(checker_shapes(
        fitted,
        CHECKER_SQUARE_PT,
        egui::Color32::from_gray(24),
        egui::Color32::from_gray(48),
    ));

    for tile in &tiles {
        assert!(
            fitted.contains_rect(*tile),
            "tile {tile:?} escapes the canvas miniature {fitted:?}"
        );
    }
    let union_max_x = tiles.iter().map(|t| t.max.x).fold(f32::MIN, f32::max);
    let union_min_x = tiles.iter().map(|t| t.min.x).fold(f32::MAX, f32::min);
    assert_eq!(union_max_x - union_min_x, fw);
    assert!(
        union_max_x < box_rect.right(),
        "the checker never reaches the box's right margin"
    );
    assert!(
        union_min_x > box_rect.left(),
        "the checker never reaches the box's left margin"
    );
}

#[test]
fn the_checker_tiles_clip_to_the_area_edges() {
    // 21×48 (the 600×200 miniature): the edge tiles are clipped to the
    // area — the last column is 1 pt wide, no tile crosses the border.
    let area = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::Vec2::new(21.0, 48.0));

    let tiles = tile_rects(checker_shapes(
        area,
        CHECKER_SQUARE_PT,
        egui::Color32::from_gray(24),
        egui::Color32::from_gray(48),
    ));

    // 6 columns (5 full + 1 clipped) × 12 rows.
    assert_eq!(tiles.len(), 72);
    for tile in &tiles {
        assert!(tile.width() <= CHECKER_SQUARE_PT + f32::EPSILON);
        assert!(tile.height() <= CHECKER_SQUARE_PT + f32::EPSILON);
        assert!(area.contains_rect(*tile));
    }
    let clipped: Vec<_> = tiles.iter().filter(|t| t.width() < 4.0).collect();
    assert_eq!(clipped.len(), 12, "the 6th column is clipped to 1 pt");
    assert!(
        clipped
            .iter()
            .all(|t| (t.width() - 1.0).abs() < f32::EPSILON),
        "the clipped column is exactly 1 pt wide"
    );
}

#[test]
fn the_checker_alternates_two_tones_from_the_corner() {
    // A 2×2-square checker: the corner tile takes the base tone, the
    // neighbors the alt one, the diagonal the base again (the parity the
    // box-wide checker always had — kept behavior).
    let base = egui::Color32::from_gray(24);
    let alt = egui::Color32::from_gray(48);
    let area = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::Vec2::splat(8.0));

    let shapes = checker_shapes(area, CHECKER_SQUARE_PT, base, alt);

    let fills: Vec<egui::Color32> = shapes
        .iter()
        .map(|shape| match shape {
            egui::Shape::Rect(rect_shape) => rect_shape.fill,
            other => panic!("a filled-rect checker tile, got: {other:?}"),
        })
        .collect();
    assert_eq!(fills.len(), 4);
    assert_eq!(fills[0], base, "top-left corner");
    assert_eq!(fills[1], alt, "top-right");
    assert_eq!(fills[2], alt, "bottom-left");
    assert_eq!(fills[3], base, "bottom-right diagonal");
}

#[test]
fn an_empty_area_paints_no_checker() {
    let zero = egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::Vec2::ZERO);

    let shapes = checker_shapes(
        zero,
        CHECKER_SQUARE_PT,
        egui::Color32::from_gray(24),
        egui::Color32::from_gray(48),
    );

    assert!(shapes.is_empty(), "a zero-sized miniature paints nothing");
}
