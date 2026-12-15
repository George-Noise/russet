//! Shared helpers of the REAL eframe-web pipeline test topics: the Touch /
//! press / release / pointer-up event shapers and the one-frame
//! `draw_canvas` pass runner. `pub(super)` — the topics are siblings and
//! import these via the glob.

use super::App;
use eframe::egui::{self, PointerButton, Pos2, Rect, TouchPhase};

/// One Touch event in the eframe-web shape (device 0, the only device the
/// web backend ever reports).
pub(super) fn touch(id: u64, phase: TouchPhase, pos: Pos2) -> egui::Event {
    egui::Event::Touch {
        device_id: egui::TouchDeviceId(0),
        id: egui::TouchId::from(id),
        phase,
        pos,
        force: None,
    }
}

/// A primary pointer press at `pos` — both the browser's REAL
/// `pointerdown` (its own pass) and the touchstart's EMULATED press use
/// this shape.
pub(super) fn press_at(pos: Pos2) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    }
}

/// The emulated release of a touchend (eframe-web pushes the release,
/// then `PointerGone`, then the Touch ends).
pub(super) fn release_at(pos: Pos2) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::PointerGone,
    ]
}

/// The pointerup pass of a real tap lift (the browser's own pointerup —
/// the emulated touchend release rides `release_at`).
pub(super) fn pointer_up(pos: Pos2) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    }
}

/// Runs ONE headless frame in the app's frame order hosting `draw_canvas`
/// in an immovable area — the full gesture → takeover → tool-dispatch
/// pipeline of a real frame.
pub(super) fn canvas_pass(
    ctx: &egui::Context,
    events: Vec<egui::Event>,
    app: &mut App,
    panel_rect: Rect,
) {
    let input = egui::RawInput {
        time: None,
        events,
        ..Default::default()
    };
    let mut output = ctx.run_pass(input, |ctx| {
        egui::Area::new(egui::Id::unique("touch-web-test"))
            .movable(false)
            .fixed_pos(Pos2::ZERO)
            .show(ctx, |ui| app.draw_canvas(ui, panel_rect));
    });
    output.textures_delta.clear();
}
