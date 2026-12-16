//! The canvas-size pseudo-row's GEOMETRY and LABEL (owner request
//! 2026-12-16): the pinned, text-only row under the bottom layer — its
//! height band, the thumbnail-column alignment, the vertical centering,
//! the live label and its resize-follow, and the strip's place outside
//! the drag's row mapping. The interaction semantics (double-click, RMB
//! menu, no-select/no-drag) live in [`super::canvas_row_menu`].

use super::super::row_paint::canvas_row_label;
use super::super::viewport::display_row_at;
use super::super::*;
use super::common::canvas_row_rect;
use super::common::layers_pass;
use super::common::layers_pass_output;
use crate::history_tree::{ResizeAnchor, ResizeFilter, ResizeMode};

use eframe::egui;

/// The SCREEN rects of every painted text shape whose text contains
/// `needle` (the galley's own rect is galley-local — the paint job
/// places it at `TextShape::pos`).
fn text_rects(output: &egui::FullOutput, needle: &str) -> Vec<egui::Rect> {
    let mut out = Vec::new();
    for clipped in &output.shapes {
        if let egui::Shape::Text(text) = &clipped.shape
            && text.galley.text().contains(needle)
        {
            out.push(text.galley.rect.translate(text.pos.to_vec2()));
        }
    }
    out
}

#[test]
fn the_canvas_row_height_is_about_two_thirds_of_a_layer_row() {
    // The owner's "about one and a half times smaller" band: noticeably
    // smaller than a layer row (no thumbnail to house) but never
    // cramped — a text-only strip needs breathing room. Measured on the
    // PAINTED layout: the label is vertically centered in its strip, so
    // twice the text's distance below the bottom layer's row IS the
    // strip's height; the clip rect itself is screen-clipped in a
    // headless pass and unusable for content-height math.
    let mut app = App::new_headless();
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }

    let last_row = *app
        .layer_row_rects
        .last()
        .expect("the list has at least one layer row");
    let output = layers_pass_output(&ctx, vec![], &mut app);
    let label = canvas_row_label(app.canvas.width, app.canvas.height);
    let mut found = text_rects(&output, &label);
    assert_eq!(found.len(), 1, "the label paints exactly once");
    let galley = found.pop().expect("checked above");

    // The strip's height, read from the painted center of the label.
    let strip_height = 2.0 * (galley.center().y - last_row.bottom());
    assert!(
        (strip_height - CANVAS_ROW_HEIGHT).abs() < 1.0,
        "the painted strip matches the design height: {strip_height}"
    );
    let ratio = ROW_HEIGHT / strip_height;
    assert!(
        (1.4..=1.7).contains(&ratio),
        "the row reads about 1.5× smaller than a layer row, got {ratio}"
    );
    // Never cramped: the label keeps breathing room at BOTH edges.
    let pseudo_bottom = last_row.bottom() + strip_height;
    assert!(
        galley.top() - last_row.bottom() >= 6.0 && pseudo_bottom - galley.bottom() >= 6.0,
        "the text keeps breathing room: top {}, bottom {}",
        galley.top() - last_row.bottom(),
        pseudo_bottom - galley.bottom()
    );
}

#[test]
fn the_canvas_row_label_states_the_current_canvas_size() {
    assert_eq!(canvas_row_label(800, 600), "Canvas size: 800 × 600");

    // The label follows the LIVE canvas size, not a snapshot.
    assert_eq!(canvas_row_label(1000, 800), "Canvas size: 1000 × 800");
}

#[test]
fn the_painted_label_reads_the_current_canvas_and_follows_a_resize() {
    let mut app = App::new_headless();
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let before = canvas_row_label(app.canvas.width, app.canvas.height);

    let mut output = layers_pass_output(&ctx, vec![], &mut app);
    let mut found = text_rects(&output, &before);
    assert!(
        !found.is_empty(),
        "the row paints the live canvas size: {before}"
    );

    // After a resize the row states the NEW size (the canvas decoupled
    // from the bottom row's stale reading — the label reads the canvas).
    app.apply_resize(
        ResizeMode::Canvas,
        1000,
        800,
        ResizeAnchor::Center,
        ResizeFilter::Bicubic,
    );
    output = layers_pass_output(&ctx, vec![], &mut app);
    found = text_rects(&output, "Canvas size: 1000 × 800");
    assert!(
        !found.is_empty(),
        "the label follows the resized canvas; painted texts checked for \"Canvas size: 1000 × 800\""
    );
}

#[test]
fn the_canvas_row_sits_below_the_last_layer_row_in_the_thumb_column() {
    let mut app = App::new_headless();
    app.add_layer(); // two layer rows + the pseudo-row below both
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let rects = app.layer_row_rects.clone();
    assert_eq!(rects.len(), 2, "one rect per LAYER only");
    let pseudo = canvas_row_rect(&rects);
    assert_eq!(
        pseudo.top(),
        rects[1].bottom(),
        "the pseudo-row starts where the bottom layer's row ends"
    );

    let output = layers_pass_output(&ctx, vec![], &mut app);
    let label = canvas_row_label(app.canvas.width, app.canvas.height);
    let mut found = text_rects(&output, &label);
    assert_eq!(found.len(), 1, "the label paints exactly once");
    let galley = found.pop().expect("checked above");

    // The text starts at the CONTENT column — the same x the regular
    // rows' thumbnails start at (the owner's alignment request).
    assert!(
        (galley.left() - (pseudo.left() + THUMB_LEFT_INSET)).abs() < 0.5,
        "the text left {} aligns with the thumbnail column {}",
        galley.left(),
        pseudo.left() + THUMB_LEFT_INSET
    );
    // And it is CENTERED vertically in the pseudo-row.
    assert!(
        (galley.center().y - pseudo.center().y).abs() < 0.5,
        "the text sits at the row's vertical center: {} vs {}",
        galley.center().y,
        pseudo.center().y
    );
}

#[test]
fn the_pseudo_row_region_is_never_a_drag_drop_target() {
    let top = 100.0;
    let count = 2;

    // The drag machinery maps the pointer onto LAYER rows by the uniform
    // pitch; the pseudo-row's strip below the last layer row maps to
    // None — no reorder can ever land inside it.
    assert_eq!(
        display_row_at(top, top + count as f32 * ROW_HEIGHT - 1.0, count),
        Some(1)
    );
    assert_eq!(
        display_row_at(
            top,
            top + count as f32 * ROW_HEIGHT + CANVAS_ROW_HEIGHT / 2.0,
            count
        ),
        None,
        "the pseudo-row's strip is outside the layer-row mapping"
    );
}
