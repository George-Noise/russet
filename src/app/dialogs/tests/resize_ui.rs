//! The Resize dialog's top mode switch and the canvas-ratio buttons
//! (owner request 2026-12-23), split by topic (AGENTS.md "Tests" rule 7 —
//! the parent file grew past ~300 lines).
//!
//! The mode switch's promise: two padded buttons at the very top of the
//! dialog, the SELECTED one painting egui's selection fill (the chosen
//! mode reads at a glance) and the "Stretch image" one DISABLED — the
//! Image-size (stretching) mode is unverified (DEBTS-functional F30).
//! The ratio buttons' promise: each of /4 /3 /2 x1 x2 x3 x4 sets BOTH
//! fields relative to the canvas size in plain Rust integer math
//! (division truncates), clamped into the canvas bounds.

use eframe::egui::{self, Color32, Context, PointerButton, Pos2, RawInput, Rect, Shape};

use super::super::{
    MAX_CANVAS, MIN_CANVAS, RATIO_BUTTONS, ResizeMode, dialog_id, dialog_window, ratio_target,
    resize_mode_buttons,
};
use super::SCREEN;

// ---- the canvas-ratio buttons (owner request 2026-12-23) ----

#[test]
fn the_ratio_buttons_follow_rust_integer_math() {
    // The default New canvas: every button's target size.
    assert_eq!(ratio_target((800, 600), (4, 1)), (200, 150), "/4");
    assert_eq!(
        ratio_target((800, 600), (3, 1)),
        (266, 200),
        "/3 truncates 266.67 to 266 — Rust integer math, never rounds up"
    );
    assert_eq!(ratio_target((800, 600), (2, 1)), (400, 300), "/2");
    assert_eq!(
        ratio_target((800, 600), (1, 1)),
        (800, 600),
        "x1 is the canvas size itself"
    );
    assert_eq!(ratio_target((800, 600), (1, 2)), (1600, 1200), "x2");
    assert_eq!(ratio_target((800, 600), (1, 3)), (2400, 1800), "x3");
    assert_eq!(ratio_target((800, 600), (1, 4)), (3200, 2400), "x4");

    // The fields must stay whole points inside the canvas bounds: a
    // division truncating to 0 clamps up to the 1-px minimum, a
    // multiplication past the limit clamps down to 4096.
    assert_eq!(
        ratio_target((3, 3), (4, 1)),
        (MIN_CANVAS, MIN_CANVAS),
        "3 / 4 truncates to 0 — clamped to the 1-px minimum"
    );
    assert_eq!(
        ratio_target((MAX_CANVAS, MAX_CANVAS), (1, 4)),
        (MAX_CANVAS, MAX_CANVAS),
        "4096 x 4 clamps to the 4096 limit"
    );

    // Each side truncates independently.
    assert_eq!(
        ratio_target((801, 599), (4, 1)),
        (200, 149),
        "801 / 4 -> 200, 599 / 4 -> 149"
    );
}

#[test]
fn the_ratio_button_row_is_the_owner_seven() {
    let labels: Vec<_> = RATIO_BUTTONS.iter().map(|(label, _, _)| *label).collect();
    assert_eq!(
        labels,
        ["/4", "/3", "/2", "x1", "x2", "x3", "x4"],
        "the owner enumerated exactly these seven buttons"
    );
}

// ---- the top mode switch (owner request 2026-12-23) ----

/// One rendered pass of the mode switch through the REAL dialog window
/// builder; returns the pass output, the two buttons' rects, whether the
/// stretch button reports enabled, and the theme's selection fill (the
/// paint the selected button gets).
fn render_mode_switch(
    ctx: &Context,
    id: egui::Id,
    mode: ResizeMode,
    seconds: f64,
) -> (egui::FullOutput, Rect, Rect, bool, Color32) {
    let mut rects = (Rect::NOTHING, Rect::NOTHING);
    let mut stretch_enabled = true;
    let mut output = ctx.run_pass(timed_input(seconds), |ctx| {
        dialog_window("Resize Canvas", id, ctx)
            .show(ctx, |ui| {
                let ((canvas, stretch), _) = resize_mode_buttons(ui, mode);
                rects = (canvas.rect, stretch.rect);
                stretch_enabled = stretch.enabled();
            })
            .expect("the dialog window shows");
    });
    // No renderer here: drop the font-atlas deltas explicitly (see the
    // plumbing tests).
    output.textures_delta.clear();
    // The resolved ACTIVE theme's selection fill — the paint the selected
    // button's frame carries (egui's `.selected` widget visuals).
    let selection = ctx.style_of(ctx.theme()).visuals.selection.bg_fill;
    (output, rects.0, rects.1, stretch_enabled, selection)
}

/// The plumbing tests' SCREEN under an ADVANCING clock: a fresh headless
/// context never advances time on its own and a window's fade-in stalls
/// mid-fade — every painted fill arrives alpha-halved
/// (docs/agents/egui-quirks.md). Asserting PAINTED COLORS needs the
/// completed fade, so every probe pass carries a later instant
/// (`app/layers_window/tests/miniature.rs` is the idiom's home).
fn timed_input(seconds: f64) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
        time: Some(seconds),
        ..RawInput::default()
    }
}

/// Every Rect fill painted inside `area` (a button's frame paints one
/// rounded rect; egui nests shapes in `Shape::Vec`).
fn fills_in(shapes: &[egui::epaint::ClippedShape], area: Rect) -> Vec<Color32> {
    fn walk(shape: &Shape, area: Rect, out: &mut Vec<Color32>) {
        match shape {
            Shape::Rect(rect) if rect.rect.intersects(area) => out.push(rect.fill),
            Shape::Vec(children) => children.iter().for_each(|c| walk(c, area, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in shapes {
        walk(&clipped.shape, area, &mut out);
    }
    out
}

#[test]
fn the_selected_mode_reads_at_a_glance_and_the_stretch_button_is_disabled() {
    let ctx = Context::default();
    let id = dialog_id("resize_mode_switch_probe");
    // egui sizes a fresh window on the frame after its first layout — the
    // first pass paints nothing (the headless-pass quirk), so run the
    // advancing-clock passes and read the settled one.
    let mut settled = None;
    for seconds in [0.0, 0.25, 0.5, 2.0] {
        settled = Some(render_mode_switch(&ctx, id, ResizeMode::Canvas, seconds));
    }
    let (output, canvas_rect, stretch_rect, stretch_enabled, selection) =
        settled.expect("the passes ran");

    assert!(
        !stretch_enabled,
        "the stretch button must render disabled — the Image-size mode is unverified (F30)"
    );

    // The chosen mode paints the selection fill; the disabled stretch
    // button paints anything but.
    let canvas_fills = fills_in(&output.shapes, canvas_rect);
    assert!(
        canvas_fills.contains(&selection),
        "the selected Canvas button must paint the selection fill; painted: {canvas_fills:?}"
    );
    let stretch_fills = fills_in(&output.shapes, stretch_rect);
    assert!(
        !stretch_fills.contains(&selection),
        "the unselected stretch button must not paint the selection fill; painted: {stretch_fills:?}"
    );
}

#[test]
fn the_canvas_button_clicks_and_the_disabled_stretch_button_does_not() {
    let ctx = Context::default();
    let id = dialog_id("resize_mode_click_probe");

    // Warm-up: egui sizes a fresh window on the frame after its first
    // layout, and a sizing pass's widgets are not registered for the next
    // pass's hit-test — quiet advancing-clock passes first (the headless
    // pointer recipe, docs/agents/egui-quirks.md).
    let mut rects = (Rect::NOTHING, Rect::NOTHING);
    for seconds in [0.0, 0.25, 0.5, 2.0] {
        let mut output = ctx.run_pass(timed_input(seconds), |ctx| {
            dialog_window("Resize Canvas", id, ctx)
                .show(ctx, |ui| {
                    let ((canvas, stretch), _) = resize_mode_buttons(ui, ResizeMode::Canvas);
                    rects = (canvas.rect, stretch.rect);
                })
                .expect("the dialog window shows");
        });
        output.textures_delta.clear();
    }
    let (canvas_rect, stretch_rect) = rects;

    // One press + release pass pair at `pos`; returns the mode the row
    // reported for those passes.
    let click = |pos: Pos2, seconds: f64| {
        let mut chosen = None;
        for pressed in [true, false] {
            let pass = RawInput {
                events: vec![egui::Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                }],
                ..timed_input(seconds)
            };
            let mut output = ctx.run_pass(pass, |ctx| {
                dialog_window("Resize Canvas", id, ctx)
                    .show(ctx, |ui| {
                        let (_, mode) = resize_mode_buttons(ui, ResizeMode::Canvas);
                        chosen = mode;
                    })
                    .expect("the dialog window shows");
            });
            output.textures_delta.clear();
        }
        chosen
    };

    assert_eq!(
        click(canvas_rect.center(), 2.5),
        Some(ResizeMode::Canvas),
        "the enabled mode button clicks"
    );
    assert_eq!(
        click(stretch_rect.center(), 3.0),
        None,
        "the disabled stretch button must not click (F30)"
    );
}
