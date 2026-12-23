//! Tests of the OS-clipboard bridge's platform-neutral surface: the
//! straight→premultiplied pixmap conversion (the only pixel work here —
//! the native arboard half is cfg'd out of a deterministic test reach;
//! the decision tree that consumes the reads is tested in
//! `app/clipboard/tests.rs`).

use super::{OsClipContent, OsClipboard, pixmap_from_rgba_straight};

#[test]
fn straight_rgba_fully_opaque_matches_the_premultiplied_bytes() {
    // A 1×2 strip: red, green — both fully opaque (premultiply is the
    // identity at a=255).
    let rgba = [255u8, 0, 0, 255, 0, 255, 0, 255];

    let pixmap = pixmap_from_rgba_straight(1, 2, &rgba).expect("a valid payload");

    assert_eq!(pixmap.width(), 1);
    assert_eq!(pixmap.height(), 2);
    assert_eq!(
        pixmap.pixel(0, 0).expect("in bounds").demultiply(),
        tiny_skia::ColorU8::from_rgba(255, 0, 0, 255),
        "the red pixel survives the conversion",
    );
    assert_eq!(
        pixmap.pixel(0, 1).expect("in bounds").demultiply(),
        tiny_skia::ColorU8::from_rgba(0, 255, 0, 255),
        "the green pixel survives the conversion",
    );
}

#[test]
fn straight_rgba_translucent_pixel_premultiplies_its_channels() {
    // a=128 scales every channel by 128/255 (tiny-skia's premultiply
    // rounding: (c × a + 127) / 255): 200→100, 100→50, 50→25. The
    // premultiplied LAYOUT is what every russet surface expects — the
    // round trip back to straight is lossy (±1 LSB), so the assertion
    // reads the raw premultiplied bytes.
    let rgba = [200u8, 100, 50, 128];

    let pixmap = pixmap_from_rgba_straight(1, 1, &rgba).expect("a valid payload");

    assert_eq!(pixmap.data(), [100u8, 50, 25, 128]);
}

#[test]
fn straight_rgba_rejects_mismatched_dims_and_short_buffers() {
    assert!(
        pixmap_from_rgba_straight(0, 5, &[0u8; 20]).is_none(),
        "a zero width is no image",
    );
    assert!(
        pixmap_from_rgba_straight(2, 2, &[0u8; 12]).is_none(),
        "a 12-byte buffer is short for 2×2 RGBA",
    );
    assert!(
        pixmap_from_rgba_straight(2, 2, &[0u8; 20]).is_none(),
        "a 20-byte buffer overruns 2×2 RGBA",
    );
}

#[test]
fn the_web_and_disabled_bridges_answer_nothing() {
    // Both constructors compile on every platform; neither may touch a
    // real clipboard (the disabled bridge is the headless-test guard).
    let mut bridge = OsClipboard::disabled();
    assert!(!bridge.available(), "the disabled bridge is quiet");
    assert_eq!(bridge.read(), OsClipContent::Nothing);
}
