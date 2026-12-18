//! Composite half of the layers tests: the region src-over blending the
//! display buffer is fed by. The layer-stack tests live in the parent
//! `tests.rs`, the snapshot-codec tests in the sibling `snapshot.rs`.

use super::*;

use tiny_skia::Color;

fn pixmap(width: u32, height: u32) -> Pixmap {
    Pixmap::new(width, height).expect("test pixmap")
}

fn filled_pixmap(width: u32, height: u32, color: Color) -> Pixmap {
    let mut pixmap = pixmap(width, height);
    pixmap.fill(color);
    pixmap
}

fn layer(name: &str, pixmap: Pixmap) -> Layer {
    Layer {
        name: name.to_string(),
        visible: true,
        opacity: 100,
        pixmap,
        pos: (0, 0),
        tree: LayerTree::new(1, Vec::new()),
    }
}

#[test]
fn composite_blends_visible_layers_bottom_up() {
    // Bottom: opaque red. Top: 50%-alpha blue (premultiplied (0, 0, 128, 128)).
    let mut layers = vec![
        layer(
            "bottom",
            filled_pixmap(8, 8, Color::from_rgba8(255, 0, 0, 255)),
        ),
        layer(
            "top",
            filled_pixmap(8, 8, Color::from_rgba8(0, 0, 255, 128)),
        ),
    ];

    let mut dst = pixmap(8, 8);
    composite(&layers, &mut dst, 0, 0, 8, 8, (0, 0));
    let pixel = dst.pixel(4, 4).expect("in bounds").demultiply();
    // src-over: blue stays (128 premultiplied), red is dimmed to
    // 255 * (255-128) / 255 ≈ 127, alpha reaches 255.
    assert_eq!(
        (pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()),
        (127, 0, 128, 255)
    );

    // Hiding the top layer reveals the bottom unchanged.
    layers[1].visible = false;
    let mut dst = pixmap(8, 8);
    composite(&layers, &mut dst, 0, 0, 8, 8, (0, 0));
    let pixel = dst.pixel(4, 4).expect("in bounds").demultiply();
    assert_eq!((pixel.red(), pixel.green(), pixel.blue()), (255, 0, 0));

    // The composite is local: a region outside the drawn area stays empty.
    let mut dst = pixmap(8, 8);
    composite(&layers, &mut dst, 4, 4, 4, 4, (0, 0));
    assert!(dst.pixel(0, 0).is_some_and(|p| p.alpha() == 0));
}

#[test]
fn composite_applies_the_layer_opacity() {
    // Bottom: opaque white. Top: opaque BLACK, at a set opacity — the
    // premultiplied black pixel (0, 0, 0, 255) scales its alpha by
    // opacity/100, so the composite is the gray the ratio promises.
    let mut layers = vec![
        layer(
            "bottom",
            filled_pixmap(8, 8, Color::from_rgba8(255, 255, 255, 255)),
        ),
        layer("top", filled_pixmap(8, 8, Color::from_rgba8(0, 0, 0, 255))),
    ];

    // 100: the identity — full black.
    let mut dst = pixmap(8, 8);
    composite(&layers, &mut dst, 0, 0, 8, 8, (0, 0));
    let pixel = dst.pixel(4, 4).expect("in bounds").demultiply();
    assert_eq!(
        (pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()),
        (0, 0, 0, 255)
    );

    // 50: alpha 255 → (255·50 + 50)/100 = 128; src-over onto white keeps
    // (255·127 + 127)/255 = 127 of it — mid gray.
    layers[1].opacity = 50;
    let mut dst = pixmap(8, 8);
    composite(&layers, &mut dst, 0, 0, 8, 8, (0, 0));
    let pixel = dst.pixel(4, 4).expect("in bounds").demultiply();
    assert_eq!(
        (pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()),
        (127, 127, 127, 255)
    );

    // 0: the layer contributes nothing — the bottom shows unchanged.
    layers[1].opacity = 0;
    let mut dst = pixmap(8, 8);
    composite(&layers, &mut dst, 0, 0, 8, 8, (0, 0));
    let pixel = dst.pixel(4, 4).expect("in bounds").demultiply();
    assert_eq!(
        (pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()),
        (255, 255, 255, 255)
    );
}

#[test]
fn composite_opacity_scales_a_translucent_source_consistently() {
    // Bottom: opaque red. Top: 50%-alpha blue (premultiplied (0, 0, 128,
    // 128)) at opacity 50 — every premultiplied byte scales by the SAME
    // rounding factor ((128·50 + 50)/100 = 64), the src-over then reads
    // the scaled pixel like any other: the blue halves, the red holds
    // (255·191 + 127)/255 = 191 of itself, alpha reaches 255.
    let layers = vec![
        layer(
            "bottom",
            filled_pixmap(8, 8, Color::from_rgba8(255, 0, 0, 255)),
        ),
        layer(
            "top",
            filled_pixmap(8, 8, Color::from_rgba8(0, 0, 255, 128)),
        ),
    ];
    let mut layers = layers;
    layers[1].opacity = 50;

    let mut dst = pixmap(8, 8);
    composite(&layers, &mut dst, 0, 0, 8, 8, (0, 0));
    let pixel = dst.pixel(4, 4).expect("in bounds").demultiply();
    assert_eq!(
        (pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()),
        (191, 0, 64, 255)
    );
}

// The identity law (opacity 100 = the unscaled blend, byte for byte) is
// pinned by `composite_blends_visible_layers_bottom_up` above: its layers
// run at the default 100 and its expected numbers are the PRE-feature
// blend values.

#[test]
fn composite_fills_the_cleared_region_only() {
    let layer = layer(
        "single",
        filled_pixmap(16, 16, Color::from_rgba8(10, 20, 30, 255)),
    );
    let mut dst = pixmap(16, 16);
    dst.data_mut().fill(0x11);

    composite(std::slice::from_ref(&layer), &mut dst, 4, 4, 8, 8, (0, 0));

    let inside = dst.pixel(8, 8).expect("in bounds").demultiply();
    assert_eq!((inside.red(), inside.green(), inside.blue()), (10, 20, 30));
    let outside = dst.pixel(0, 0).expect("in bounds");
    assert_eq!(
        [
            outside.red(),
            outside.green(),
            outside.blue(),
            outside.alpha()
        ],
        [0x11; 4],
        "the untouched region keeps the buffer's prefill"
    );
}

#[test]
fn display_alpha_matches_the_composites_opaque_pixel_alpha() {
    // The preview overlay tints its pending paint by `display_alpha` —
    // the byte the composite gives an OPAQUE pixel's alpha at that
    // opacity (owner request 2026-12-18: the in-flight ink shows the
    // layer's transparency). Pin the law against the composite itself:
    // an opaque white layer displays its alpha at exactly that byte.
    for opacity in [0u8, 1, 13, 50, 99, 100] {
        let mut layers = vec![layer(
            "solo",
            filled_pixmap(4, 4, Color::from_rgba8(255, 255, 255, 255)),
        )];
        layers[0].opacity = opacity;

        let mut dst = pixmap(4, 4);
        composite(&layers, &mut dst, 0, 0, 4, 4, (0, 0));

        let displayed = dst.pixel(2, 2).expect("in bounds");
        assert_eq!(
            displayed.alpha(),
            display_alpha(opacity),
            "an opaque pixel's displayed alpha at opacity {opacity} is display_alpha"
        );
    }

    assert_eq!(
        display_alpha(100),
        255,
        "opacity 100 is the identity tint (the former WHITE)"
    );
    assert_eq!(
        display_alpha(0),
        0,
        "opacity 0 hides the pending paint like the layer"
    );
}
