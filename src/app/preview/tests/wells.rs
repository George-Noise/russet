use super::super::*;
use crate::tools::ShapePaint;

/// The EXACT well-decoding the gesture start runs (preview.rs): the radio's
/// `outlines()`/`fills()` halves feed [`shape_gesture_wells`], so each of
/// the three paints lands the right wells — Fill = the secondary well only,
/// Outline = the primary only, Fill + Outline = both (owner request
/// 2026-11-20).
#[test]
fn the_paint_radio_feeds_the_gesture_the_right_wells() {
    for (paint, want_outline, want_fill) in [
        (ShapePaint::Fill, None, Some(Color32::BLUE)),
        (ShapePaint::Outline, Some(Color32::RED), None),
        (
            ShapePaint::FillOutline,
            Some(Color32::RED),
            Some(Color32::BLUE),
        ),
    ] {
        let (outline, fill) = shape_gesture_wells(
            PointerButton::Primary,
            paint.outlines(),
            paint.fills(),
            Color32::RED,
            Color32::BLUE,
        );

        assert_eq!(outline, want_outline, "{paint:?}: outline well");
        assert_eq!(fill, want_fill, "{paint:?}: fill well");
    }
}

#[test]
fn left_button_draws_outline_from_primary_and_fill_from_secondary() {
    let (outline, fill) = shape_gesture_wells(
        PointerButton::Primary,
        true,
        true,
        Color32::RED,
        Color32::BLUE,
    );

    assert_eq!(outline, Some(Color32::RED));
    assert_eq!(fill, Some(Color32::BLUE));
}

#[test]
fn right_button_uses_the_wells_inverted() {
    let (outline, fill) = shape_gesture_wells(
        PointerButton::Secondary,
        true,
        true,
        Color32::RED,
        Color32::BLUE,
    );

    assert_eq!(outline, Some(Color32::BLUE));
    assert_eq!(fill, Some(Color32::RED));
}

#[test]
fn the_fill_outline_checkboxes_gate_the_inverted_wells_too() {
    let (outline, fill) = shape_gesture_wells(
        PointerButton::Secondary,
        true,
        false,
        Color32::RED,
        Color32::BLUE,
    );

    assert_eq!(outline, Some(Color32::BLUE));
    assert_eq!(fill, None);
}
