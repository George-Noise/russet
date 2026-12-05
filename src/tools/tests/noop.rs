//! The no-op paint contract (owner request 2026-12-05): a paint primitive
//! that writes NO pixel returns `None`, so the gesture commits can tell
//! "nothing happened" from "painted" and record no history node — the
//! Fill tool's zero-written-bbox guard (the 2026-11-23 precedent)
//! generalized to every gesture tool. A click or stroke entirely outside
//! the canvas, or entirely masked out by the selection, writes nothing.

use super::*;
use crate::selection::{Mask, Region, Selection};
use eframe::egui::pos2;

/// A mask selecting the rect between two corners (the clip tests' helper).
fn rect_mask(w: u32, h: u32, a: (f32, f32), b: (f32, f32)) -> Mask {
    let mut sel = Selection::default();
    sel.replace(
        Some(Region::Rect {
            a: pos2(a.0, a.1),
            b: pos2(b.0, b.1),
        }),
        w,
        h,
    );
    sel.build_mask(w, h).expect("the rect is never empty")
}

#[test]
fn a_pencil_segment_fully_outside_the_canvas_returns_none() {
    let mut pm = Pixmap::new(64, 64).expect("the pixmap builds");
    let dirty = draw_segment(
        &mut pm,
        Tool::Pencil,
        1.0,
        Color32::BLACK,
        pos2(-30.0, -30.0),
        pos2(-10.0, -10.0),
        None,
    );
    assert!(dirty.is_none(), "an off-canvas segment writes nothing");
}

#[test]
fn a_pencil_segment_fully_masked_out_returns_none() {
    let mut pm = Pixmap::new(64, 64).expect("the pixmap builds");
    // The mask covers the canvas's left strip only; the segment runs
    // entirely to its right — every plot is masked out.
    let mask = rect_mask(64, 64, (0.0, 0.0), (2.0, 64.0));
    let dirty = draw_segment(
        &mut pm,
        Tool::Pencil,
        1.0,
        Color32::BLACK,
        pos2(20.0, 10.0),
        pos2(40.0, 30.0),
        Some(&mask),
    );
    assert!(dirty.is_none(), "every plot masked out: nothing written");
}

#[test]
fn a_pencil_segment_crossing_the_mask_boundary_still_writes_inside_it() {
    let mut pm = Pixmap::new(64, 64).expect("the pixmap builds");
    let mask = rect_mask(64, 64, (0.0, 0.0), (30.0, 64.0));
    let dirty = draw_segment(
        &mut pm,
        Tool::Pencil,
        1.0,
        Color32::BLACK,
        pos2(10.0, 20.0),
        pos2(50.0, 20.0),
        Some(&mask),
    );
    assert!(dirty.is_some(), "the masked-in half writes its pixels");
    assert_eq!(
        pm.pixel(10, 20).expect("in bounds").alpha(),
        255,
        "inside the mask the pencil paints"
    );
    assert_eq!(
        pm.pixel(50, 20).expect("in bounds").alpha(),
        0,
        "outside the mask nothing is written"
    );
}

#[test]
fn a_smooth_pencil_stroke_fully_masked_out_returns_none() {
    let mut pm = Pixmap::new(64, 64).expect("the pixmap builds");
    let mask = rect_mask(64, 64, (0.0, 0.0), (2.0, 64.0));
    let mut trail = PencilTrail::default();
    let dirty = rasterize_smooth_pieces(
        &mut pm,
        Tool::Pencil,
        1.0,
        Color32::BLACK,
        &[SmoothPiece::Line {
            from: pos2(20.0, 10.0),
            to: pos2(50.0, 30.0),
        }],
        &mut trail,
        None,
        Some(&mask),
    );
    assert!(dirty.is_none(), "every plot masked out: nothing written");
}

#[test]
fn a_wet_composite_fully_masked_out_writes_nothing() {
    let mut layer = Pixmap::new(64, 64).expect("the pixmap builds");
    let mut wet = StrokeWet::start(&layer).expect("the wet layer builds");
    // The press dot sits fully outside the mask (its ink never crosses
    // the strip's edge) but its PADDED region still touches the mask's
    // bounds — the composite must not mistake that for a write.
    let dirty = draw_segment(
        wet.scratch_mut(),
        Tool::Brush,
        8.0,
        Color32::BLACK,
        pos2(25.0, 40.0),
        pos2(25.0, 40.0),
        None,
    );
    let dirty = dirty.expect("the dot paints into the scratch");
    let mask = rect_mask(64, 64, (0.0, 0.0), (20.0, 64.0));
    let region = wet.composite_region(&mut layer, dirty, Color32::BLACK, false, Some(&mask));
    assert!(region.is_none(), "every inked pixel is masked out");
}
