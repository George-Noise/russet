//! The "Paste Image" question's headless render (owner request
//! 2026-12-23, the OS-clipboard interop): the oversized OS image's
//! dialog — the question text with BOTH sizes and the three answers
//! (Scale to fit / Full size / Cancel) — paints through the REAL
//! [`App::paste_image_dialog`] in headless egui passes. The answers'
//! state routing lives in `app/clipboard/tests.rs`, their committed
//! pixel behavior in `app/selection/tests.rs` (the button clicks ride
//! the shared dialog plumbing `dialogs/tests.rs` already covers).

use eframe::egui::{self, Pos2, Rect};

use super::SCREEN;
use crate::app::App;

/// Paints the dialog for one pass on an app with the oversized image
/// parked, collecting the painted text runs.
fn render_paste_image_dialog(app: &mut App) -> String {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
        ..egui::RawInput::default()
    };
    let ctx = app.ctx.clone();
    let mut rendered = String::new();
    for _ in 0..2 {
        let mut output = ctx.run_pass(input.clone(), |ctx| {
            app.paste_image_dialog(ctx);
        });
        // No renderer here: the font-atlas deltas each pass hands back
        // must be explicitly discarded (see dialogs/tests.rs show_once).
        output.textures_delta.clear();
        fn texts<'a>(shape: &'a egui::Shape, out: &mut Vec<&'a str>) {
            match shape {
                egui::Shape::Text(text) => out.push(text.galley.job.text.as_str()),
                egui::Shape::Vec(children) => children.iter().for_each(|c| texts(c, out)),
                _ => {}
            }
        }
        let mut runs = Vec::new();
        for clipped in &output.shapes {
            texts(&clipped.shape, &mut runs);
        }
        rendered = runs.join("\n");
    }
    rendered
}

fn app_with_oversized_image() -> App {
    let mut app = App::new_headless();
    let mut image = tiny_skia::Pixmap::new(2000, 2000).expect("a valid size");
    for pixel in image.pixels_mut() {
        *pixel =
            tiny_skia::PremultipliedColorU8::from_rgba(255, 0, 0, 255).expect("an opaque color");
    }
    app.pending_paste_image = Some(image);
    app
}

#[test]
fn the_paste_image_dialog_renders_the_question_and_three_answers() {
    let mut app = app_with_oversized_image();

    let rendered = render_paste_image_dialog(&mut app);

    for promised in [
        "Paste Image",
        "The pasted image is 2000×2000 px, the canvas is 800×600 px.",
        "Scale it down to fit",
        "Scale to fit",
        "Full size",
        "Cancel",
    ] {
        assert!(
            rendered.contains(promised),
            "the Paste Image dialog must render {promised:?}; painted text: {rendered:?}"
        );
    }
    assert!(
        app.pending_paste_image.is_some(),
        "a pass without an answer keeps the question open"
    );
}

#[test]
fn the_paste_image_dialog_without_parking_renders_nothing() {
    let mut app = App::new_headless();

    let rendered = render_paste_image_dialog(&mut app);

    assert!(
        !rendered.contains("Paste Image"),
        "no oversized image parked — no dialog paints"
    );
    assert!(app.pending_paste_image.is_none());
}
