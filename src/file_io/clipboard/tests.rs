//! Tests of the OS-clipboard bridge's platform-neutral surface: the
//! straight→premultiplied pixmap conversion, and the copied-FILE probe's
//! pure half (the image-extension pick, the decode) — the
//! `any(windows, test)` helpers compile everywhere, so the pick/decode
//! contract is pinned on every platform. The file-list READ is
//! `clipboard-win`'s safe wrapper (the wire format is the wrapper's job,
//! cfg'd out of a deterministic test reach — it is exercised by the
//! owner's Windows pass, V144); the decision tree that consumes the reads
//! is tested in `app/clipboard/tests.rs`.

use super::{
    OsClipContent, OsClipboard, decode_image_file, first_image_file, pixmap_from_rgba_straight,
};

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

#[test]
fn the_first_image_extension_wins_from_a_mixed_copied_file_list() {
    let mixed = vec![
        "C:\\a\\note.txt".to_string(),
        "C:\\b\\photo.PNG".to_string(),
        "C:\\c\\chart.bmp".to_string(),
    ];
    let no_image = vec!["C:\\a\\note.txt".to_string(), "C:\\b\\report".to_string()];

    let picked = first_image_file(&mixed).expect("an image file is in the list");
    assert_eq!(
        picked, "C:\\b\\photo.PNG",
        "the FIRST decodable extension wins, case-insensitive",
    );

    assert!(
        first_image_file(&no_image).is_none(),
        "a list without image files answers None",
    );
    assert!(
        first_image_file(&[]).is_none(),
        "an empty list answers None",
    );

    let webp_first = vec![
        "C:\\a\\shot.webp".to_string(),
        "C:\\b\\photo.PNG".to_string(),
    ];
    assert_eq!(
        first_image_file(&webp_first).as_deref(),
        Some("C:\\a\\shot.webp"),
        "a copied .webp is a decodable file too (the webp codecs)",
    );
}

#[test]
fn decode_image_file_answers_an_image_for_png_bytes() {
    // A fully-opaque 2×1 strip (red, green): the encode side's straight
    // RGBA survives the round trip byte for byte (opaque premultiply is
    // the identity — the bridge contract's straight layout).
    let img = image::RgbaImage::from_raw(2, 1, vec![255, 0, 0, 255, 0, 255, 0, 255])
        .expect("2×1 fits 8 bytes");
    let mut png = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .expect("a valid RgbaImage encodes as PNG");

    let content = decode_image_file(&png).expect("a PNG decodes");

    assert_eq!(
        content,
        OsClipContent::Image {
            width: 2,
            height: 1,
            rgba: vec![255, 0, 0, 255, 0, 255, 0, 255],
        },
        "the decoded file answers the bridge's straight-RGBA Image shape",
    );
}

#[test]
fn decode_image_file_answers_none_for_non_image_bytes() {
    let garbage = b"definitely not an image";

    assert!(
        decode_image_file(garbage).is_none(),
        "non-image bytes decode to None (the rules 3/4 fallback)",
    );
}

#[test]
fn the_copied_file_pipeline_picks_then_decodes_the_first_image() {
    // The probe's pure pipeline end to end, on a wrapper-shaped path list:
    // pick the image entry → decode its bytes. The wrapper read (Explorer's
    // CF_HDROP → Vec<String>) feeds exactly this shape on Windows.
    let paths = vec!["C:\\a\\note.txt".to_string(), "C:\\b\\cat.PNG".to_string()];
    let img = image::RgbaImage::from_raw(2, 1, vec![255, 0, 0, 255, 0, 255, 0, 255])
        .expect("2×1 fits 8 bytes");
    let mut png = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .expect("a valid RgbaImage encodes as PNG");

    let picked = first_image_file(&paths).expect("an image file is in the list");
    // The picked entry's bytes — the real paste reads them from the copied
    // file's location on disk (the probe's `fs::read`); the in-memory PNG
    // stands in for that read's bytes.
    let decoded = decode_image_file(&png);

    assert_eq!(picked, "C:\\b\\cat.PNG");
    assert_eq!(
        decoded,
        Some(OsClipContent::Image {
            width: 2,
            height: 1,
            rgba: vec![255, 0, 0, 255, 0, 255, 0, 255],
        }),
        "the copied image file is picked out of the mixed list and decodes",
    );
}
