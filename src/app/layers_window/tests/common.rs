//! Shared helpers of the Layers-window test topics: the headless pass
//! runner (the exact frame-flow call), the pointer-event maker, the
//! painted-text collector and the stack reader. `use super::super::*` —
//! the layers_window namespace (App, the request struct, the private
//! helpers); the tests are descendants and touch private items directly.
use super::super::*;

use eframe::egui::{self, PointerButton, Pos2};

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

/// The canvas-size pseudo-row's rect for a list whose layer rows are
/// `rects`: the row sits straight below the last layer row (display
/// order — the bottom layer is the LAST rect), the rows' shared width.
/// Pure — the row's rect never joins `layer_row_rects`, so the tests
/// derive it the same way the layout places it.
pub(super) fn canvas_row_rect(rects: &[egui::Rect]) -> egui::Rect {
    let last = rects.last().expect("the list has at least one layer row");
    egui::Rect::from_min_size(
        egui::pos2(last.left(), last.bottom()),
        egui::vec2(last.width(), super::super::CANVAS_ROW_HEIGHT),
    )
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
