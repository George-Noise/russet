//! The rendered-dialog tests of the "Save Image" dialog (SPEC §3.7; owner
//! requests 2026-11-20 and 2026-12-28): the per-format rows of the
//! encoding group — the Lossless promise, the REAL knobs (the PNG
//! Compression slider, the JPEG Quality slider) and the knobless formats'
//! DISABLED "Compression / Quality" row (the strip never hides, it grays)
//! — their texts and their order. The pure-helper tests live in
//! [`super::names`].

use super::super::{JPEG_QUALITY_TAIL, PNG_COMPRESSION_TAIL, disabled_knob_row};
use crate::app::App;
use crate::file_io::SaveFormat;
use eframe::egui::{self, Pos2, Rect};

/// Renders the REAL save dialog through the REAL `App::save_dialog` method
/// for the given format and joins every painted text run — the same trick
/// `dialogs/tests.rs` uses on the shared plumbing. THREE passes: egui sizes
/// a fresh window on the frame after its first layout, so the first pass
/// paints nothing (every shape culled to `Noop`).
fn rendered_save_texts(format: SaveFormat) -> String {
    let mut app = App::new_headless();
    app.show_save_dialog = true;
    app.save_format = format;
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(
            Pos2::ZERO,
            egui::Vec2::new(1280.0, 800.0),
        )),
        ..egui::RawInput::default()
    };
    let mut rendered = String::new();
    for _ in 0..3 {
        let mut output = ctx.run_pass(input.clone(), |ctx| {
            app.save_dialog(ctx);
        });
        // No renderer here: the font-atlas deltas each pass hands back must
        // be explicitly discarded (see dialogs/tests.rs show_once).
        output.textures_delta.clear();
        // egui nests paint commands (`Shape::Vec`) — collect recursively.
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

#[test]
fn the_png_rows_show_the_compression_slider_and_the_locked_lossless_promise() {
    let rendered = rendered_save_texts(SaveFormat::Png);
    // The per-format knob and the guarantee row, both PNG-flavored...
    assert!(rendered.contains("Compression"), "rows: {rendered}");
    assert!(rendered.contains("Lossless"), "rows: {rendered}");
    assert!(
        rendered.contains("(always — PNG is lossless)"),
        "rows: {rendered}"
    );
    // ...and nothing of the JPEG-only rows.
    assert!(!rendered.contains("Quality"), "rows: {rendered}");
    assert!(
        !rendered.contains("(never — JPEG is always lossy)"),
        "rows: {rendered}"
    );
    // The real slider keeps its OWN label — the generic grayed-knob label
    // (owner request 2026-12-28) never appears for PNG.
    assert!(
        !rendered.contains("Compression / Quality"),
        "rows: {rendered}"
    );
    // The live meaning caption under the slider (owner request
    // 2026-11-20): the current level's effect + the never-changes tail.
    assert!(
        rendered.contains("6 — balanced packing"),
        "rows: {rendered}"
    );
    assert!(rendered.contains(PNG_COMPRESSION_TAIL), "rows: {rendered}");
}

#[test]
fn the_jpeg_rows_show_quality_and_no_lossless_promise() {
    let rendered = rendered_save_texts(SaveFormat::Jpeg);
    // JPEG keeps its Quality knob; the Lossless row flips to the locked-OFF
    // display (a lossless JPEG is neither writable by the pinned encoder
    // nor decodable by browsers).
    assert!(rendered.contains("Quality"), "rows: {rendered}");
    assert!(rendered.contains("Lossless"), "rows: {rendered}");
    assert!(
        rendered.contains("(never — JPEG is always lossy)"),
        "rows: {rendered}"
    );
    // ...and nothing of the PNG-only rows.
    assert!(!rendered.contains("Compression"), "rows: {rendered}");
    assert!(
        !rendered.contains("(always — PNG is lossless)"),
        "rows: {rendered}"
    );
    // The live meaning caption under the slider (owner request
    // 2026-11-20): the current quality's effect + the scale direction.
    assert!(rendered.contains("90 — high quality"), "rows: {rendered}");
    assert!(rendered.contains(JPEG_QUALITY_TAIL), "rows: {rendered}");
}

// ---- the knobless formats' grayed knob row (owner request 2026-12-28:
// the strip never hides — BMP/WebP render the slot the PNG/JPEG sliders
// fill as a DISABLED, numberless "Compression / Quality" row, the
// one-line reason staying under it) ----

#[test]
fn the_bmp_group_shows_the_grayed_knob_row_over_the_reason() {
    let rendered = rendered_save_texts(SaveFormat::Bmp);
    // The grayed knob row is PRESENT under the generic English label...
    assert!(
        rendered.contains("Compression / Quality"),
        "rows: {rendered}"
    );
    // ...the locked-ON guarantee and the one-line reason stay...
    assert!(
        rendered.contains("(always — BMP is lossless)"),
        "rows: {rendered}"
    );
    assert!(
        rendered.contains("The file stores every pixel uncompressed"),
        "rows: {rendered}"
    );
    // ...and nothing of the real knobs: no live caption, no trade-off
    // tail, no foreign format's rows (no number applies to BMP).
    assert!(
        !rendered.contains("6 — balanced packing"),
        "rows: {rendered}"
    );
    assert!(!rendered.contains("90 — high quality"), "rows: {rendered}");
    assert!(!rendered.contains(PNG_COMPRESSION_TAIL), "rows: {rendered}");
    assert!(!rendered.contains(JPEG_QUALITY_TAIL), "rows: {rendered}");
    assert!(
        !rendered.contains("(always — PNG is lossless)"),
        "rows: {rendered}"
    );
    // The order: the promise ABOVE the grayed knob, the reason under it —
    // the knob sits exactly where the PNG/JPEG sliders sit.
    let lossless = rendered.find("Lossless").expect("lossless row rendered");
    let knob = rendered
        .find("Compression / Quality")
        .expect("grayed knob rendered");
    let reason = rendered
        .find("The file stores every pixel uncompressed")
        .expect("reason rendered");
    assert!(lossless < knob && knob < reason, "rows: {rendered}");
}

#[test]
fn the_webp_group_shows_the_grayed_knob_row_over_the_reason() {
    // WebP saves ride the pinned encoder's LOSSLESS flavor only (the F17
    // decision): the locked-ON guarantee row like PNG/BMP, and — owner
    // request 2026-12-28 — the knob slot present but DISABLED under the
    // generic label, the one-line reason naming the flavor situation.
    let rendered = rendered_save_texts(SaveFormat::Webp);
    assert!(
        rendered.contains("Compression / Quality"),
        "rows: {rendered}"
    );
    assert!(
        rendered.contains("(always — the WebP save is lossless)"),
        "rows: {rendered}"
    );
    assert!(
        rendered.contains("The encoder writes the lossless flavor"),
        "rows: {rendered}"
    );
    // Nothing of the real knobs (the grayed row's label contains both the
    // words Compression and Quality, so the not-contains checks name the
    // specific PNG/JPEG texts instead).
    assert!(
        !rendered.contains("(always — PNG is lossless)"),
        "rows: {rendered}"
    );
    assert!(
        !rendered.contains("(never — JPEG is always lossy)"),
        "rows: {rendered}"
    );
    assert!(
        !rendered.contains("6 — balanced packing"),
        "rows: {rendered}"
    );
    assert!(!rendered.contains("90 — high quality"), "rows: {rendered}");
    assert!(!rendered.contains(PNG_COMPRESSION_TAIL), "rows: {rendered}");
    assert!(!rendered.contains(JPEG_QUALITY_TAIL), "rows: {rendered}");
    // The order: the promise ABOVE the grayed knob, the reason under it.
    let lossless = rendered.find("Lossless").expect("lossless row rendered");
    let knob = rendered
        .find("Compression / Quality")
        .expect("grayed knob rendered");
    let reason = rendered
        .find("The encoder writes the lossless flavor")
        .expect("reason rendered");
    assert!(lossless < knob && knob < reason, "rows: {rendered}");
    // The dropdown's selected text is the WebP label.
    assert!(rendered.contains("WebP image"), "rows: {rendered}");
}

#[test]
fn the_grayed_knob_row_is_disabled() {
    // The knobless formats' row must be INERT (owner request 2026-12-28:
    // present but disabled) — asserted on the REAL helper the BMP/WebP
    // branches call, in one headless pass.
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(
            Pos2::ZERO,
            egui::Vec2::new(640.0, 480.0),
        )),
        ..egui::RawInput::default()
    };
    let mut enabled = true;
    let mut output = ctx.run_pass(input, |ctx| {
        egui::Area::new(egui::Id::unique("knob_probe")).show(ctx, |ui| {
            enabled = disabled_knob_row(ui).enabled();
        });
    });
    // No renderer here: drop the font-atlas deltas explicitly.
    output.textures_delta.clear();
    assert!(
        !enabled,
        "the knobless formats' knob row must render disabled"
    );
}

// ---- the layout pass (owner request 2026-11-20: the preview above the
// name field, the folder row under it, the format dropdown, the encoding
// group — Lossless ABOVE the knob — separated by distance) ----

#[test]
fn the_layout_reads_what_where_format_then_the_encoding_group() {
    let rendered = rendered_save_texts(SaveFormat::Png);
    // First paint of each row's text, in dialog order: the composed-name
    // preview ABOVE the file name (owner 2026-11-20: the result reads
    // first), the folder row directly under the name field, the format
    // dropdown after them.
    let saving_as = rendered.find("Saving as:").expect("preview row rendered");
    let file_name = rendered.find("File name").expect("name field rendered");
    let folder = rendered
        .find("Folder")
        .expect("folder row rendered (native test build)");
    let format = rendered.find("Format").expect("format row rendered");
    assert!(saving_as < file_name, "rows: {rendered}");
    assert!(file_name < folder, "rows: {rendered}");
    assert!(folder < format, "rows: {rendered}");
    // The encoding group: the Lossless row ABOVE the Compression slider.
    let lossless = rendered.find("Lossless").expect("lossless row rendered");
    let compression = rendered.find("Compression").expect("slider rendered");
    assert!(lossless < compression, "rows: {rendered}");
    // The dropdown paints the SELECTED format's label (a radio's active
    // label painted the same text — the choice row is still recognizable).
    assert!(rendered.contains("PNG image"), "rows: {rendered}");
}

#[test]
fn the_jpeg_group_keeps_lossless_above_quality() {
    let rendered = rendered_save_texts(SaveFormat::Jpeg);
    let lossless = rendered.find("Lossless").expect("lossless row rendered");
    let quality = rendered.find("Quality").expect("quality slider rendered");
    assert!(lossless < quality, "rows: {rendered}");
    // The dropdown's selected text is the JPEG label.
    assert!(rendered.contains("JPEG image"), "rows: {rendered}");
}
