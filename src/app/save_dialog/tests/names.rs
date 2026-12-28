//! The pure-helper tests of the "Save Image" dialog (SPEC §3.7; owner
//! request 2026-11-19): the composed file name (the format choice owns
//! the extension), the prefill base name and the live knob captions. The
//! rendered-dialog tests live in [`super::rows`].

use super::super::{
    FALLBACK_NAME, base_name_of, compose_file_name, jpeg_quality_hint, png_compression_hint,
};
use crate::file_io::SaveFormat;

#[test]
fn the_composed_name_carries_the_chosen_formats_extension() {
    assert_eq!(compose_file_name("photo", SaveFormat::Png), "photo.png");
    assert_eq!(compose_file_name("photo", SaveFormat::Jpeg), "photo.jpg");
    assert_eq!(compose_file_name("photo", SaveFormat::Bmp), "photo.bmp");
    assert_eq!(compose_file_name("photo", SaveFormat::Webp), "photo.webp");
}

#[test]
fn a_typed_extension_matching_the_format_survives() {
    assert_eq!(compose_file_name("photo.png", SaveFormat::Png), "photo.png");
    // A matching extension is canonicalized to the format's spelling.
    assert_eq!(
        compose_file_name("photo.jpeg", SaveFormat::Jpeg),
        "photo.jpg"
    );
    assert_eq!(
        compose_file_name("photo.jpg", SaveFormat::Jpeg),
        "photo.jpg"
    );
    assert_eq!(compose_file_name("photo.bmp", SaveFormat::Bmp), "photo.bmp");
    assert_eq!(
        compose_file_name("photo.webp", SaveFormat::Webp),
        "photo.webp"
    );
}

#[test]
fn a_conflicting_typed_extension_is_replaced() {
    // The dropdown owns the format — a stale extension must not win.
    assert_eq!(
        compose_file_name("photo.png", SaveFormat::Jpeg),
        "photo.jpg"
    );
    assert_eq!(compose_file_name("photo.jpg", SaveFormat::Png), "photo.png");
    assert_eq!(compose_file_name("photo.png", SaveFormat::Bmp), "photo.bmp");
    assert_eq!(compose_file_name("photo.bmp", SaveFormat::Png), "photo.png");
    // Only the IMAGE extension is the format's; the rest of the base stays.
    assert_eq!(
        compose_file_name("photo.old.png", SaveFormat::Png),
        "photo.old.png"
    );
    assert_eq!(
        compose_file_name("photo.old.png", SaveFormat::Jpeg),
        "photo.old.jpg"
    );
}

#[test]
fn separators_and_forbidden_characters_never_reach_the_file_system() {
    // A separator would make `Path::join` write outside the chosen folder;
    // the rest is the Windows-forbidden set.
    assert_eq!(compose_file_name("a/b\\c", SaveFormat::Png), "abc.png");
    assert_eq!(compose_file_name("a<b>*c?:d", SaveFormat::Png), "abcd.png");
    assert_eq!(
        compose_file_name("im\"g|1.png", SaveFormat::Png),
        "img1.png"
    );
    assert_eq!(
        compose_file_name("  spaced  ", SaveFormat::Png),
        "spaced.png"
    );
}

#[test]
fn an_empty_or_extension_only_name_falls_back_to_untitled() {
    assert_eq!(compose_file_name("", SaveFormat::Png), "Untitled.png");
    assert_eq!(compose_file_name("   ", SaveFormat::Jpeg), "Untitled.jpg");
    assert_eq!(compose_file_name(".png", SaveFormat::Jpeg), "Untitled.jpg");
    assert_eq!(base_name_of(".png"), FALLBACK_NAME);
    assert_eq!(base_name_of("   "), FALLBACK_NAME);
}

#[test]
fn the_prefill_strips_a_known_extension_only() {
    assert_eq!(base_name_of("photo.png"), "photo");
    assert_eq!(base_name_of("PHOTO.JPG"), "PHOTO");
    assert_eq!(base_name_of("photo.jpeg"), "photo");
    assert_eq!(base_name_of("photo.bmp"), "photo");
    assert_eq!(base_name_of("photo.webp"), "photo");
    assert_eq!(base_name_of("photo.old.png"), "photo.old");
    assert_eq!(base_name_of("photo.txt"), "photo.txt");
    assert_eq!(base_name_of("Untitled"), "Untitled");
    // A multi-byte name: `base_name_of` slices by byte length, and the
    // ASCII-only lowercasing keeps every UTF-8 boundary intact.
    assert_eq!(base_name_of("grüße.png"), "grüße");
}

#[test]
fn the_png_caption_names_every_compression_level() {
    // Each stop lands in the bucket whose sentence names its packing
    // trade, and the caption always names the CURRENT number (the owner's
    // whole point: the bare 0..=9 told nothing).
    assert!(png_compression_hint(0).starts_with("0 — stored raw"));
    assert!(png_compression_hint(2).starts_with("2 — light packing"));
    assert!(png_compression_hint(6).starts_with("6 — balanced packing"));
    assert!(png_compression_hint(9).starts_with("9 — tight packing"));
    for level in 0..=9 {
        assert!(
            png_compression_hint(level).starts_with(&format!("{level} — ")),
            "level {level} is not named in its caption"
        );
    }
}

#[test]
fn the_jpeg_caption_names_every_quality_value() {
    // The four buckets cover the whole 1..=100 scale, and the caption
    // always names the CURRENT number.
    assert!(jpeg_quality_hint(100).starts_with("100 — near-perfect picture"));
    assert!(jpeg_quality_hint(90).starts_with("90 — high quality"));
    assert!(jpeg_quality_hint(60).starts_with("60 — medium quality"));
    assert!(jpeg_quality_hint(30).starts_with("30 — low quality"));
    for quality in 1..=100 {
        assert!(
            jpeg_quality_hint(quality).starts_with(&format!("{quality} — ")),
            "quality {quality} is not named in its caption"
        );
    }
}
