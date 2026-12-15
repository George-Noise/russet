//! The Select-mode cycle (the future-modes contract) and the wand region's
//! contains/clip/translate behavior.

use super::super::*;
use crate::tools::SelectMode;
use eframe::egui::pos2;

#[test]
fn the_select_mode_cycles_forward_and_backward() {
    assert_eq!(SelectMode::Rect.next(), SelectMode::Lasso);
    assert_eq!(SelectMode::Lasso.next(), SelectMode::Wand);
    assert_eq!(SelectMode::Wand.next(), SelectMode::Rect);
    assert_eq!(SelectMode::Wand.prev(), SelectMode::Lasso);
    assert_eq!(SelectMode::Lasso.prev(), SelectMode::Rect);
    assert_eq!(SelectMode::Rect.prev(), SelectMode::Wand);
}

#[test]
fn a_wand_region_paints_contains_clips_and_translates() {
    // Sorted (x, y) — the flood_pixels contract the variant documents.
    let region = Region::Wand {
        pixels: vec![(1, 0), (1, 1), (2, 1)],
    };
    assert_eq!(
        region.pixel_rect(),
        Some(IRect {
            x: 1,
            y: 0,
            w: 2,
            h: 2
        }),
        "the tight pixel bounds of the set"
    );
    // contains: the EXACT pixel semantics — the point lands in a selected
    // pixel or not, no center rule.
    assert!(region.contains(pos2(1.4, 0.6)));
    assert!(region.contains(pos2(2.9, 1.9)));
    assert!(!region.contains(pos2(2.4, 0.6)));
    assert!(!region.contains(pos2(0.5, 0.5)));
    // paint: the mask carries exactly the set.
    let mut mask = Mask::new(0, 0, 4, 3);
    region.paint(&mut mask, true);
    assert!(mask.get(1, 0) && mask.get(1, 1) && mask.get(2, 1));
    assert!(!mask.get(0, 0) && !mask.get(2, 0));
    // clip: the pixels outside the canvas drop, the rest re-sort.
    let clipped = region
        .clone()
        .clipped_to(2, 3)
        .expect("pixels survive the clip");
    assert_eq!(
        clipped,
        Region::Wand {
            pixels: vec![(1, 0), (1, 1)]
        }
    );
    // translate: the whole set shifts; the ants re-derive through refresh
    // (the (1,1) shift keeps every pixel on the 4×3 canvas — the same
    // canvas-clamped mask the rect/lasso refresh derives).
    let mut selection = Selection::default();
    selection.replace(Some(region), 4, 3);
    assert_eq!(
        selection.bounds(),
        Some(IRect {
            x: 1,
            y: 0,
            w: 2,
            h: 2
        })
    );
    selection.translate(1, 1, 4, 3);
    assert_eq!(
        selection.bounds(),
        Some(IRect {
            x: 2,
            y: 1,
            w: 2,
            h: 2
        })
    );
    assert!(selection.contains(pos2(2.5, 1.5)));
    // An empty set selects nothing (the degenerate rule).
    assert!(Region::Wand { pixels: Vec::new() }.pixel_rect().is_none());
}
