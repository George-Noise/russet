//! The masked transfer primitives (owner request 2026-11-21): the stroke
//! rasterizes into a transparent scratch, these transfer it onto the layer
//! through the mask. The tool-level behavior is pinned in
//! `tools/tests/clip.rs`.

use super::super::*;
use super::common::rect;
use crate::tools::DirtyRect;
use eframe::egui::pos2;
use tiny_skia::{Pixmap, PremultipliedColorU8};

#[test]
fn translate_shifts_the_bounds_and_the_hit_test() {
    let mut sel = Selection::default();
    sel.replace(Some(rect((10.0, 10.0), (20.0, 20.0))), 100, 100);
    sel.translate(5, 7, 100, 100);

    assert_eq!(
        sel.bounds(),
        Some(IRect {
            x: 15,
            y: 17,
            w: 10,
            h: 10
        })
    );
    assert!(sel.contains(pos2(15.5, 17.5)));
    assert!(!sel.contains(pos2(10.5, 10.5)));
}

#[test]
fn extract_masked_and_erase_masked_round_trip_the_pixels() {
    let mut src = Pixmap::new(40, 40).expect("40x40 pixmap");
    src.fill(tiny_skia::Color::BLACK);
    let mut sel = Selection::default();
    sel.replace(Some(rect((5.0, 5.0), (15.0, 15.0))), 40, 40);
    let mask = sel.build_mask(40, 40).expect("non-empty selection");

    let clip = extract_masked(&src, &mask).expect("extracts");
    assert_eq!((clip.width(), clip.height()), (10, 10));
    // The clip IS the mask bbox: every pixel selected — (0,0) and (9,9)
    // carry the source's black.
    assert!(clip.pixel(0, 0).expect("in bounds").alpha() == 255);
    assert!(clip.pixel(9, 9).expect("in bounds").alpha() == 255);

    erase_masked(&mut src, &mask);
    assert!(src.pixel(10, 10).expect("in bounds").alpha() == 0, "erased");
    assert!(
        src.pixel(3, 3).expect("in bounds").alpha() == 255,
        "outside"
    );
    assert!(
        src.pixel(9, 9).expect("in bounds").alpha() == 0,
        "inside the mask"
    );
}

#[test]
fn restore_region_writes_the_backup_bytes_back() {
    let mut dst = Pixmap::new(10, 10).expect("10x10 pixmap");
    dst.fill(tiny_skia::Color::BLACK);
    let mut backup = Pixmap::new(10, 10).expect("10x10 pixmap");
    backup.fill(tiny_skia::Color::WHITE);
    // Simulate the moved-stamp mess: the whole canvas transparent.
    dst.fill(tiny_skia::Color::from_rgba8(0, 0, 0, 0));

    restore_region(
        &mut dst,
        &backup,
        IRect {
            x: 0,
            y: 0,
            w: 10,
            h: 10,
        },
    );
    assert!(
        dst.pixel(5, 5).expect("in bounds").alpha() == 255,
        "restored"
    );
    assert!(
        dst.pixel(5, 5).expect("in bounds").red() == 255,
        "the backup's white, not the pre-restore black"
    );
}

#[test]
fn stamp_blends_the_clip_at_the_integer_position() {
    let mut dst = Pixmap::new(20, 20).expect("20x20 pixmap");
    let mut clip = Pixmap::new(5, 5).expect("5x5 pixmap");
    clip.fill(tiny_skia::Color::BLACK);

    stamp(&mut dst, &clip, 3, 4);
    assert!(dst.pixel(3, 4).expect("in bounds").alpha() == 255);
    assert!(dst.pixel(2, 4).expect("in bounds").alpha() == 0);
    assert!(
        dst.pixel(8, 4).expect("in bounds").alpha() == 0,
        "3+5=8 exclusive"
    );
    assert!(dst.pixel(7, 8).expect("in bounds").alpha() == 255);
}

// -----------------------------------------------------------------------
// The selection-clipped commit's transfer primitives (owner request
// 2026-11-21): the stroke rasterizes into a transparent scratch, these
// transfer it onto the layer through the mask. The tool-level behavior is
// pinned in `tools/tests/clip.rs`.
// -----------------------------------------------------------------------

/// An opaque scratch pixel (premultiplied red).
fn red() -> PremultipliedColorU8 {
    PremultipliedColorU8::from_rgba(180, 0, 0, 255).expect("opaque")
}

#[test]
fn stamp_masked_blends_scratch_pixels_only_where_masked() {
    let mut sel = Selection::default();
    sel.replace(Some(rect((5.0, 5.0), (15.0, 15.0))), 20, 20);
    let mask = sel.build_mask(20, 20).expect("non-empty selection");

    // The scratch paints the 10×10 block at (2..12, 2..12); only the part
    // the mask selects (5..12 on both axes) may reach the layer.
    let mut scratch = Pixmap::new(20, 20).expect("the pixmap builds");
    for y in 2..12 {
        for x in 2..12 {
            scratch.pixels_mut()[y * 20 + x] = red();
        }
    }
    let mut dst = Pixmap::new(20, 20).expect("the pixmap builds");
    let region = stamp_masked(
        &mut dst,
        &scratch,
        DirtyRect {
            x: 0,
            y: 0,
            w: 20,
            h: 20,
        },
        (0, 0),
        &mask,
    )
    .expect("the mask intersects the scratch");
    // The contract: the REGION ∩ the mask's tight bounds (the rect the
    // caller composites/syncs — it may exceed the actually-painted part of
    // the scratch).
    assert_eq!((region.x, region.y, region.w, region.h), (5, 5, 10, 10));

    for y in 0..20 {
        for x in 0..20 {
            let px = dst.pixel(x, y).expect("in bounds");
            let inside = (5..12).contains(&x) && (5..12).contains(&y);
            assert_eq!(
                px.alpha() > 0,
                inside,
                "pixel ({x}, {y}) must be {inside} painted"
            );
        }
    }
}

#[test]
fn erase_masked_by_fades_only_masked_pixels_by_scratch_alpha() {
    let mut sel = Selection::default();
    sel.replace(Some(rect((0.0, 0.0), (10.0, 20.0))), 20, 20);
    let mask = sel.build_mask(20, 20).expect("non-empty selection");

    // The layer is fully opaque black; the scratch holds a full-alpha mark
    // on rows 0..5 and a half-alpha mark on rows 10..15 (both columns
    // 0..10, inside the mask) — the masked pixels fade, everything else
    // keeps alpha 255.
    let black = PremultipliedColorU8::from_rgba(0, 0, 0, 255).expect("opaque");
    let mut dst = Pixmap::new(20, 20).expect("the pixmap builds");
    for p in dst.pixels_mut() {
        *p = black;
    }
    let mut scratch = Pixmap::new(20, 20).expect("the pixmap builds");
    for y in 0..5 {
        for x in 0..10 {
            scratch.pixels_mut()[y * 20 + x] = black;
        }
    }
    let half = PremultipliedColorU8::from_rgba(0, 0, 0, 128).expect("half");
    for y in 10..15 {
        for x in 0..10 {
            scratch.pixels_mut()[y * 20 + x] = half;
        }
    }
    erase_masked_by(
        &mut dst,
        &scratch,
        DirtyRect {
            x: 0,
            y: 0,
            w: 20,
            h: 20,
        },
        (0, 0),
        &mask,
    )
    .expect("the mask intersects");

    for y in 0..5 {
        assert_eq!(dst.pixel(5, y).expect("in bounds").alpha(), 0, "full erase");
        assert_eq!(
            dst.pixel(15, y).expect("in bounds").alpha(),
            255,
            "outside the scratch"
        );
    }
    for y in 10..15 {
        // Destination-out by alpha 128: 255 × (255−128)/255 = 127 exactly
        // (premultiplied black stays black).
        assert_eq!(
            dst.pixel(5, y).expect("in bounds").alpha(),
            127,
            "half erase"
        );
    }
    assert_eq!(
        dst.pixel(5, 18).expect("in bounds").alpha(),
        255,
        "outside the scratch's mark"
    );
    assert_eq!(
        dst.pixel(15, 2).expect("in bounds").alpha(),
        255,
        "outside the mask"
    );
}

#[test]
fn masked_transfer_is_none_when_the_mask_misses_the_region() {
    let mut sel = Selection::default();
    sel.replace(Some(rect((10.0, 10.0), (15.0, 15.0))), 20, 20);
    let mask = sel.build_mask(20, 20).expect("non-empty selection");
    let mut scratch = Pixmap::new(20, 20).expect("the pixmap builds");
    scratch.pixels_mut()[0] = red();
    let mut dst = Pixmap::new(20, 20).expect("the pixmap builds");
    // A region in the top-left corner does not overlap the mask at all.
    assert!(
        stamp_masked(
            &mut dst,
            &scratch,
            DirtyRect {
                x: 0,
                y: 0,
                w: 5,
                h: 5
            },
            (0, 0),
            &mask,
        )
        .is_none()
    );
    assert!(
        erase_masked_by(
            &mut dst,
            &scratch,
            DirtyRect {
                x: 0,
                y: 0,
                w: 5,
                h: 5
            },
            (0, 0),
            &mask,
        )
        .is_none()
    );
}

// The flood-fill core (owner request 2026-11-23): the magic wand and the
