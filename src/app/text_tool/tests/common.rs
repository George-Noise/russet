//! Shared helpers of the text-tool test topics: the canvas-pass harness
//! (the app's REAL frame order — the pattern of
//! `camera/tests/touch_takeover.rs`) and the pointer event builders.
//! `use super::super::*` — the text-tool namespace; the topics are
//! descendants and touch private items directly.

use super::super::*;
use crate::tools::Tool;
use eframe::egui::Vec2;

/// One headless frame hosting `draw_canvas` + `text_tool_window` in the
/// app's real frame order: the pointer dispatch runs first, the entry
/// window draws after it. The pass runs on the APP's own context — the
/// commit's rasterizer lays its galley out through it, so the fonts must
/// exist on THAT context.
pub(super) fn canvas_pass(events: Vec<egui::Event>, app: &mut App, panel_rect: Rect) {
    let input = egui::RawInput {
        time: None,
        events,
        ..Default::default()
    };
    let ctx = app.ctx.clone();
    let mut output = ctx.run_pass(input, |ctx| {
        egui::Area::new(egui::Id::unique("text-tool-test"))
            .movable(false)
            .fixed_pos(Pos2::ZERO)
            .show(ctx, |ui| app.draw_canvas(ui, panel_rect));
        app.text_tool_window(ctx);
    });
    // No renderer here: the font-atlas deltas each pass hands back must be
    // explicitly discarded (`clear` is the sanctioned "drop intentionally"
    // path — epaint's TexturesDelta asserts when unhandled deltas drop).
    output.textures_delta.clear();
}

pub(super) fn press_at(pos: Pos2, button: PointerButton) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    }
}

pub(super) fn release_at(pos: Pos2, button: PointerButton) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    }
}

/// A two-warm-up Text-tool session: the canvas widget must sit in the
/// hit-test list before the press pass reads it (egui hit-tests the
/// PREVIOUS pass's widgets).
pub(super) fn text_session() -> (App, Rect) {
    let mut app = App::new_headless();
    app.tools.tool = Tool::Text;
    let panel_rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(300.0, 300.0));
    canvas_pass(vec![], &mut app, panel_rect);
    canvas_pass(vec![], &mut app, panel_rect);
    (app, panel_rect)
}
