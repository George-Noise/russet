//! The canvas-size pseudo-row's GEOMETRY and LABEL (owner request
//! 2026-12-16; pinned AFTER the scroll since the same request's rework):
//! the strip's height band, the thumbnail-column alignment, the vertical
//! centering, the live label (it reads the size model and follows a
//! resize), and the row's place outside the scroll viewport and the
//! drag's row mapping. The interaction semantics (double-click, RMB
//! menu, no-select/no-drag) live in [`super::canvas_row_menu`].

use super::super::row_paint::{canvas_row_label, canvas_row_strip_id};
use super::super::viewport::display_row_at;
use super::super::*;
use super::common::{canvas_row_rect, layers_pass, layers_pass_output};
use crate::history_tree::{ResizeFilter, ResizeMode};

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

/// The pinned row's label galley from one extra pass (the alignment and
/// centering checks read the PAINTED text, not the strip alone).
fn label_galley(ctx: &egui::Context, app: &mut App, needle: &str) -> egui::Rect {
    let output = layers_pass_output(ctx, vec![], app);
    let mut found = text_rects(&output, needle);
    assert_eq!(found.len(), 1, "the label paints exactly once");
    found.pop().expect("checked above")
}

#[test]
fn the_canvas_row_height_is_about_two_thirds_of_a_layer_row() {
    // The owner's "about one and a half times smaller" band: noticeably
    // smaller than a layer row (no thumbnail to house) but never
    // cramped — a text-only strip needs breathing room. The strip's rect
    // is the row's own response (the stable id), so the height reads
    // directly.
    let mut app = App::new_headless();
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }

    let pseudo = canvas_row_rect(&ctx).expect("the pinned row painted");
    assert!(
        (pseudo.height() - CANVAS_ROW_HEIGHT).abs() < 0.5,
        "the strip is the design height: {}",
        pseudo.height()
    );
    let ratio = ROW_HEIGHT / pseudo.height();
    assert!(
        (1.4..=1.7).contains(&ratio),
        "the row reads about 1.5× smaller than a layer row, got {ratio}"
    );

    // Never cramped: the label keeps breathing room at BOTH edges — the
    // painted galley is vertically centered in the strip.
    let output = layers_pass_output(&ctx, vec![], &mut app);
    let label = canvas_row_label(app.layers.canvas_size().0, app.layers.canvas_size().1);
    let mut found = text_rects(&output, &label);
    assert_eq!(found.len(), 1, "the label paints exactly once");
    let galley = found.pop().expect("checked above");
    assert!(
        (galley.center().y - pseudo.center().y).abs() < 0.5,
        "the label sits at the strip's vertical center"
    );
    assert!(
        galley.top() - pseudo.top() >= 6.0 && pseudo.bottom() - galley.bottom() >= 6.0,
        "the text keeps breathing room: top {}, bottom {}",
        galley.top() - pseudo.top(),
        pseudo.bottom() - galley.bottom()
    );
}

#[test]
fn the_canvas_row_label_states_the_current_canvas_size() {
    assert_eq!(canvas_row_label(800, 600), "Canvas size: 800 × 600");

    // The label follows the LIVE canvas size, not a snapshot.
    assert_eq!(canvas_row_label(1000, 800), "Canvas size: 1000 × 800");
}

#[test]
fn the_painted_label_reads_the_model_and_follows_a_resize() {
    let mut app = App::new_headless();
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let before = canvas_row_label(app.layers.canvas_size().0, app.layers.canvas_size().1);

    let mut output = layers_pass_output(&ctx, vec![], &mut app);
    let mut found = text_rects(&output, &before);
    assert!(
        !found.is_empty(),
        "the row paints the live canvas size: {before}"
    );

    // After a resize the row states the NEW size (the canvas decoupled
    // from the bottom row's stale reading — the label reads the model).
    app.apply_resize(
        ResizeMode::Canvas,
        1000,
        800,
        crate::history_tree::ResizeAnchor::Center,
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
fn the_canvas_row_aligns_with_the_thumb_column_and_sits_after_the_rows() {
    let mut app = App::new_headless();
    app.add_layer(); // three layer rows + the pinned row below the scroll
    let ctx = egui::Context::default();

    for _ in 0..4 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let rects = app.layer_row_rects.clone();
    assert_eq!(rects.len(), 3, "one rect per LAYER only");
    let pseudo = canvas_row_rect(&ctx).expect("the pinned row painted");
    assert!(
        pseudo.top() >= rects[2].bottom() && pseudo.top() - rects[2].bottom() < 8.0,
        "the pinned row sits right below the bottom layer's row (after the scroll's rect): {} vs {}",
        pseudo.top(),
        rects[2].bottom()
    );

    let label = canvas_row_label(app.layers.canvas_size().0, app.layers.canvas_size().1);
    let galley = label_galley(&ctx, &mut app, &label);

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
fn the_canvas_row_stays_put_while_the_list_scrolls_under_it() {
    // "Not in the scroll, after the scroll" (owner request 2026-12-16):
    // the pinned row's y must be INDEPENDENT of the list's scroll offset.
    // A list of 8 layers is taller than the five-and-a-half-row viewport,
    // so a wheel over the list scrolls the ROWS — the pinned row stays.
    // (The list viewport's own clip rect is NOT a witness: egui's scroll
    // clip extends past the content, so the old in-scroll layout also
    // sat inside its y-range.)
    let mut app = App::new_headless();
    for _ in 0..7 {
        app.add_layer();
    }
    let ctx = egui::Context::default();

    for _ in 0..4 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let pinned_before = canvas_row_rect(&ctx).expect("the pinned row painted");
    let rows_before = app.layer_row_rects.clone();
    let viewport = app
        .layer_list_viewport
        .expect("the Layers window painted a list viewport");

    // Wheel over the list: the scroll under the pointer consumes it.
    let hover = egui::pos2(viewport.center().x, viewport.center().y);
    let mut events = vec![egui::Event::PointerMoved(hover)];
    for _ in 0..10 {
        events.push(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -48.0),
            modifiers: egui::Modifiers::NONE,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
        });
    }
    layers_pass(&ctx, events, &mut app);
    layers_pass(&ctx, vec![], &mut app);

    let pinned_after = canvas_row_rect(&ctx).expect("the pinned row painted");
    let rows_after = app.layer_row_rects.clone();
    assert_ne!(
        rows_before, rows_after,
        "the wheel scrolled the list (8 layers overflow the viewport)"
    );
    assert_eq!(
        pinned_before, pinned_after,
        "the pinned row does not follow the list's scroll offset"
    );
}

#[test]
fn the_pseudo_row_region_is_never_a_drag_drop_target() {
    let top = 100.0;
    let count = 2;

    // The drag machinery maps the pointer onto LAYER rows by the uniform
    // pitch; the pinned row's strip below the list maps to None — no
    // reorder can ever land inside it.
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
        "the pinned row's strip is outside the layer-row mapping"
    );
    // And the strip's own response id is what the tests (and nothing in
    // the drag machinery) address it by.
    let id = canvas_row_strip_id();
    assert_eq!(
        format!("{id:?}"),
        format!("{:?}", egui::Id::unique("canvas_size_row_strip")),
        "the strip id is the deterministic unique id of its name"
    );
}
