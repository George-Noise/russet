//! Shared helpers of the Layers-window test topics: the headless pass
//! runner (the exact frame-flow call), the pointer-event maker, the
//! painted-text collector, the stack reader and the painted-fill
//! collector (the row-highlight checks count RECT shapes by fill color).
//! `use super::super::*` — the layers_window namespace (App, the request
//! struct, the private helpers); the tests are descendants and touch
//! private items directly.
use super::super::*;

use eframe::egui::{self, Color32, PointerButton, Pos2};

/// One headless pass that shows the Layers window exactly as the frame
/// flow does (a fresh headless App has `layers_window_open` = true).
pub(super) fn layers_pass(ctx: &egui::Context, events: Vec<egui::Event>, app: &mut App) {
    let input = egui::RawInput {
        events,
        ..Default::default()
    };
    let mut output = ctx.run_pass(input, |ctx| {
        app.layers_window(ctx);
    });
    output.textures_delta.clear();
}

/// [`layers_pass`] with the frame output returned — the paint-shape
/// checks need the shapes it discarded.
pub(super) fn layers_pass_output(
    ctx: &egui::Context,
    events: Vec<egui::Event>,
    app: &mut App,
) -> egui::FullOutput {
    let input = egui::RawInput {
        events,
        ..Default::default()
    };
    let mut output = ctx.run_pass(input, |ctx| {
        app.layers_window(ctx);
    });
    output.textures_delta.clear();
    output
}

/// A pointer-button event at `pos`.
pub(super) fn button(pos: Pos2, button: PointerButton, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

/// Flattens every painted text shape (recursing into shape nests).
pub(super) fn collect_texts(shapes: &[egui::epaint::ClippedShape], out: &mut Vec<String>) {
    for clipped in shapes {
        collect_shape(&clipped.shape, out);
    }
}

fn collect_shape(shape: &egui::Shape, out: &mut Vec<String>) {
    match shape {
        egui::Shape::Text(text) => out.push(text.galley.text().to_string()),
        egui::Shape::Vec(nested) => {
            for shape in nested {
                collect_shape(shape, out);
            }
        }
        _ => {}
    }
}

/// Every painted RECT shape whose fill equals `color`, flattened out of
/// the pass shapes (recursing into nests) — the row-highlight checks
/// count fills and match the rects against the row strips.
pub(super) fn count_rect_fills(
    shapes: &[egui::epaint::ClippedShape],
    color: Color32,
) -> Vec<egui::Rect> {
    let mut rects = Vec::new();
    for clipped in shapes {
        collect_shape_fill(&clipped.shape, color, &mut rects);
    }
    rects
}

fn collect_shape_fill(shape: &egui::Shape, color: Color32, out: &mut Vec<egui::Rect>) {
    match shape {
        egui::Shape::Rect(rect) if rect.fill == color => out.push(rect.rect),
        egui::Shape::Vec(nested) => {
            for shape in nested {
                collect_shape_fill(shape, color, out);
            }
        }
        _ => {}
    }
}

/// The canvas-size pseudo-row's strip rect, read back through its STABLE
/// response id (the row is a hand-positioned widget after the scroll —
/// no row-rect list tracks it; the twin `interact` response with the
/// deterministic id is the app-visible handle, the same trick the
/// height-drag edges use). `None` while the row has not painted yet.
pub(super) fn canvas_row_rect(ctx: &egui::Context) -> Option<egui::Rect> {
    ctx.read_response(super::super::row_paint::canvas_row_strip_id())
        .map(|response| response.rect)
}

/// The stack's names, BOTTOM first.
pub(super) fn stack_names(app: &App) -> Vec<String> {
    (0..app.layers.count())
        .map(|i| {
            app.layers
                .layer(i)
                .expect("the layer exists")
                .name()
                .to_string()
        })
        .collect()
}
