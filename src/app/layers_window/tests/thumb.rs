//! The thumbnail machinery: the premultiplied box-average resample, the
//! upscale/downscale paths, the texture size + keying and the checker
//! tones.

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
