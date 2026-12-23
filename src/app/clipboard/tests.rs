//! Tests of the clipboard subsystem (owner request 2026-12-23, the F18
//! OS-interop half): the token mint, the paste decision table, the
//! fit-within math and the App-level paste routing through the DISABLED
//! bridge (the headless constructor) — the bridge's own conversion is
//! tested in `file_io/clipboard/tests.rs`, the float's pixel behavior in
//! `app/selection/tests.rs`.

use super::*;

fn pixmap(width: u32, height: u32) -> Pixmap {
    let mut pixmap = Pixmap::new(width, height).expect("a valid size");
    for pixel in pixmap.pixels_mut() {
        *pixel =
            tiny_skia::PremultipliedColorU8::from_rgba(255, 0, 0, 255).expect("an opaque color");
    }
    pixmap
}

fn select_rect(app: &mut App, w: f32, h: f32) {
    app.selection.replace(
        Some(crate::selection::Region::Rect {
            a: eframe::egui::pos2(0.0, 0.0),
            b: eframe::egui::pos2(w, h),
        }),
        app.canvas.width,
        app.canvas.height,
    );
}

// --- make_token ---

#[test]
fn the_token_is_sixteen_alphanumeric_characters() {
    let token = make_token(42);

    assert_eq!(token.len(), 16, "the protocol fixes the length at 16");
    assert!(
        token.chars().all(|c| c.is_ascii_alphanumeric()),
        "only A-Z a-z 0-9 may ride the system clipboard: {token}",
    );
}

#[test]
fn the_token_is_deterministic_per_seed_and_varies_across_seeds() {
    assert_eq!(make_token(7), make_token(7), "a seed replays its token");
    assert_ne!(make_token(7), make_token(8), "a fresh seed mints fresh");
    assert_ne!(make_token(0), make_token(1), "the zero seed is no hole");
}

// --- paste_decision ---

#[test]
fn the_remembered_token_sends_the_paste_to_the_internal_clipboard() {
    let read = OsRead::Text("Ab3xY9kQ2mLmNp0Z".to_string());

    let decision = paste_decision(&read, Some("Ab3xY9kQ2mLmNp0Z"), false);

    assert_eq!(decision, PasteDecision::Internal);
}

#[test]
fn an_os_image_beats_everything_but_the_token() {
    let decision = paste_decision(&OsRead::Image(pixmap(4, 4)), None, false);
    assert_eq!(decision, PasteDecision::OsImage, "rule 2: the image wins");

    let decision = paste_decision(&OsRead::Image(pixmap(4, 4)), Some("token"), true);
    assert_eq!(
        decision,
        PasteDecision::OsImage,
        "an image beside foreign text still pastes the image",
    );
}

#[test]
fn unclear_os_clipboards_fall_back_to_the_internal_clipboard() {
    let foreign = OsRead::Text("hello from another app".to_string());
    assert_eq!(
        paste_decision(&foreign, Some("token"), true),
        PasteDecision::Internal,
        "rule 3: unclear text falls back",
    );
    assert_eq!(
        paste_decision(&OsRead::Nothing, Some("token"), true),
        PasteDecision::Internal,
        "an empty OS clipboard falls back too",
    );
    assert_eq!(
        paste_decision(&foreign, None, true),
        PasteDecision::Internal,
        "no token remembered yet (a foreign copy since) still falls back",
    );
}

#[test]
fn nothing_anywhere_is_a_silent_no_op() {
    let foreign = OsRead::Text("hello from another app".to_string());
    assert_eq!(
        paste_decision(&foreign, Some("token"), false),
        PasteDecision::Nothing,
        "rule 4: unclear and the internal clipboard empty",
    );
    assert_eq!(
        paste_decision(&OsRead::Nothing, None, false),
        PasteDecision::Nothing,
        "rule 4: nothing anywhere",
    );
}

// --- fit_within ---

#[test]
fn an_oversized_image_shrinks_inside_the_box_keeping_the_aspect() {
    assert_eq!(
        fit_within((2000, 2000), (800, 600)),
        Some((600, 600)),
        "the height axis binds: 600/2000 = 0.3 scales the square to 600×600",
    );
    assert_eq!(
        fit_within((4000, 300), (800, 600)),
        Some((800, 60)),
        "the width axis binds",
    );
}

#[test]
fn an_extreme_aspect_keeps_one_pixel_on_the_flat_axis() {
    assert_eq!(
        fit_within((1, 4000), (100, 100)),
        Some((1, 100)),
        "the flat axis never collapses to zero",
    );
}

#[test]
fn a_fitting_image_needs_no_scaling() {
    assert_eq!(
        fit_within((300, 300), (800, 600)),
        None,
        "no modal, no resample"
    );
    assert_eq!(
        fit_within((800, 600), (800, 600)),
        None,
        "exact fit is a fit"
    );
}

// --- App-level routing (the headless bridge is DISABLED — every OS read
// is `Nothing`, so the paste runs the fallback half of the tree) ---

#[test]
fn copy_mints_a_token_and_paste_falls_back_to_the_internal_piece() {
    let mut app = App::new_headless();
    select_rect(&mut app, 20.0, 20.0);

    app.copy_selection();

    let token = app.clipboard_token.clone().expect("a token minted");
    assert_eq!(token.len(), 16, "the protocol length");
    assert!(app.clipboard.is_some(), "the pixels stay in the app");

    // The disabled bridge reads as Nothing — "unclear" — so the paste
    // floats the INTERNAL piece (rule 3). The float's commit semantics
    // (the stamp, the node, the pasted-rect selection) live in
    // `app/selection/tests.rs`'s round trip.
    app.paste_clipboard();
    assert!(app.paste_drag.is_some(), "the internal piece floats");
}

#[test]
fn two_copies_mint_different_tokens() {
    let mut app = App::new_headless();
    select_rect(&mut app, 10.0, 10.0);

    app.copy_selection();
    let first = app.clipboard_token.clone().expect("a token");
    app.copy_selection();
    let second = app.clipboard_token.clone().expect("a token");

    assert_ne!(first, second, "every copy mints a fresh token");
}

#[test]
fn a_paste_with_nothing_anywhere_stays_silent() {
    let mut app = App::new_headless();
    let head_before = app.layers.head();

    // No copy ever ran (no token, no internal piece), the bridge is
    // disabled (Nothing) — rule 4: nothing happens, no NEW node (the
    // fresh document already carries its startup ones).
    app.paste_clipboard();

    assert!(app.paste_drag.is_none(), "nothing floats");
    assert!(app.pending_paste_image.is_none(), "no question opened");
    assert_eq!(app.layers.head(), head_before, "no node recorded");
}

#[test]
fn an_oversized_os_image_opens_the_question_and_the_answers_seed() {
    let mut app = App::new_headless();
    let image = pixmap(2000, 2000);

    // The receive path is driven directly — the disabled bridge cannot
    // deliver a real OS image (the bridge's own half is file_io's tests).
    app.receive_os_image(image);
    assert!(
        app.paste_drag.is_none(),
        "an oversized piece waits for the answer, not floating",
    );
    assert!(app.pending_paste_image.is_some(), "the question is open");

    // The Scale-to-fit answer: the piece resamples inside the canvas and
    // FLOATS (the committed size rides the fit_within table + the round
    // trip — probed end-to-end in `app/selection/tests.rs`).
    app.paste_image_scaled();
    assert!(app.paste_drag.is_some(), "the scaled piece floats");
    assert!(app.pending_paste_image.is_none(), "the question closed");

    // The Full-size answer: the native piece floats (the commit clips it
    // to the canvas — the stamp's clip rule).
    app.cancel_paste();
    app.receive_os_image(pixmap(2000, 1000));
    app.paste_image_full_size();
    assert!(app.paste_drag.is_some(), "the full piece floats");
    assert!(app.pending_paste_image.is_none(), "the question closed");

    // The Cancel answer drops the question quietly.
    app.cancel_paste();
    app.receive_os_image(pixmap(2000, 2000));
    app.cancel_paste_image();
    assert!(app.paste_drag.is_none(), "cancel floats nothing");
    assert!(app.pending_paste_image.is_none(), "cancel closes");
}

#[test]
fn a_fitting_os_image_floats_immediately_without_the_question() {
    let mut app = App::new_headless();
    let head_before = app.layers.head();

    app.receive_os_image(pixmap(300, 200));

    assert!(
        app.paste_drag.is_some(),
        "a fitting piece floats right away",
    );
    assert!(
        app.pending_paste_image.is_none(),
        "a fitting piece never opens the question",
    );
    assert_eq!(
        app.layers.head(),
        head_before,
        "nothing stamped yet — the float paints nothing",
    );
}

#[test]
fn a_document_reset_clears_the_paste_image_question() {
    let mut app = App::new_headless();
    app.receive_os_image(pixmap(2000, 2000));
    assert!(app.pending_paste_image.is_some(), "the question is open");

    app.reset_canvas(400, 300);

    assert!(
        app.pending_paste_image.is_none(),
        "the canvas the question was sized against is gone",
    );
}
