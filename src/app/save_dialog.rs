//! The "Save Image" dialog (SPEC §3.7; owner request 2026-11-19): BOTH
//! File ▸ Save (Ctrl+S) and File ▸ Save As (Ctrl+Shift+S) open it — an
//! in-app dialog replacing the OS save dialog, with everything the save
//! needs collected IN THE DIALOG: the format dropdown (PNG / JPEG / BMP /
//! WebP — a radio until 2026-11-20; BMP joined 2026-11-26 and WebP
//! 2026-12-28, F17's decisions), the file name, the per-format encoding
//! knob row — the PNG compression slider, the JPEG quality, and (owner
//! request 2026-12-28) ALWAYS the same slot: for BMP and WebP the row is
//! present but DISABLED, labeled "Compression / Quality" with no value —
//! BMP stores its rows uncompressed and the WebP save is lossless-only,
//! nothing to trade, so the strip grays instead of hiding — with a live
//! caption explaining what
//! the CURRENT number means (owner request 2026-11-20 —
//! the numbers were not obvious even to the owner), the Lossless row
//! (owner request 2026-11-20; same day it moved ABOVE the knob into the
//! distance-separated encoding group) and — native only — the
//! destination folder.
//!
//! This module owns the dialog UI, its `App` state prefill and the pure
//! name helpers; the platform save glue lives in [`super::document`]
//! (platform cfg is allowed only there and in `file_io.rs` per AGENTS.md)
//! and the codecs in [`crate::file_io`]. The modal plumbing — centered on
//! every open, content-hugging, the rightmost-affirmative button row — is
//! the shared [`super::dialogs`] helpers.

use eframe::egui::{self, Context};

use super::App;
use super::dialogs::{dialog_button_row, dialog_id, dialog_window, forget_dialog_position};
use crate::file_io::{self, SaveFormat};

/// The file name shown when the current name has no usable text — the
/// fallback of [`base_name_of`] and [`compose_file_name`] alike.
pub(super) const FALLBACK_NAME: &str = "Untitled";

/// The vertical distance around the encoding group (owner request
/// 2026-11-20: the Lossless row + the knob + its captions are one
/// semantic unit and must read as a block — the gap around it separates
/// it from the name/folder/format rows, ~4× the default 3 pt row gap).
const GROUP_GAP: f32 = 12.0;

/// The fixed trade-off line under the Compression slider (owner request
/// 2026-11-20: the slider's numbers must explain themselves — the live
/// [`png_compression_hint`] names the current level, this line pins the
/// one fact no level ever changes).
const PNG_COMPRESSION_TAIL: &str = "The picture is identical at every level — the slider only trades file size against save speed.";

/// The fixed trade-off line under the Quality slider (same request: the
/// live [`jpeg_quality_hint`] names the current number, this line states
/// which way the scale goes).
const JPEG_QUALITY_TAIL: &str = "Lower = a smaller file, but the picture loses more detail.";

/// The grayed knob row's label for the formats WITHOUT a knob (owner
/// request 2026-12-28: the strip never hides — it grays). "Compression /
/// Quality" because NEITHER word is THE knob here: BMP stores its rows
/// uncompressed and the WebP save is fixed-lossless, so the row marks the
/// slot the PNG/JPEG sliders fill — inert, and with the value hidden (no
/// number applies; a fake one would lie).
const DISABLED_KNOB_LABEL: &str = "Compression / Quality";

/// The characters stripped from the typed file name: the two path
/// separators (a separator would make `Path::join` write outside the
/// chosen folder) plus the characters Windows forbids in a file name.
const FORBIDDEN_CHARS: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];

/// The file name the Save click writes: the cleaned typed name plus the
/// CHOSEN format's extension — the format choice owns the extension
/// (owner request 2026-11-19: the format is chosen in the dialog). A typed image
/// extension matching the format survives (canonicalized — `.jpeg` becomes
/// `.jpg`), a conflicting one is replaced, a non-image one stays part of
/// the base; separators and the Windows-forbidden characters never reach
/// the file system; an empty name falls back to [`FALLBACK_NAME`].
pub(super) fn compose_file_name(raw: &str, format: SaveFormat) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|c| !FORBIDDEN_CHARS.contains(c))
        .collect();
    format!("{}.{}", base_name_of(&cleaned), format.extension())
}

/// Strips a KNOWN image extension (`.png` / `.jpg` / `.jpeg` / `.bmp` /
/// `.webp`, case-insensitive) for the dialog's prefill — the format choice
/// owns the extension, so `display_name` must not pin one. Unknown or no
/// extension: the trimmed name as-is; nothing usable: [`FALLBACK_NAME`].
pub(super) fn base_name_of(name: &str) -> String {
    let name = name.trim();
    // `to_ascii_lowercase` only maps ASCII bytes, so the UTF-8 boundaries
    // of `lower` and `name` are identical and the byte slice is safe.
    let lower = name.to_ascii_lowercase();
    if let Some(base_len) = [".png", ".jpg", ".jpeg", ".bmp", ".webp"]
        .iter()
        .find_map(|ext| lower.strip_suffix(ext).map(|base| base.len()))
    {
        let base = name[..base_len].trim_end();
        return if base.is_empty() {
            FALLBACK_NAME.to_string()
        } else {
            base.to_string()
        };
    }
    if name.is_empty() {
        FALLBACK_NAME.to_string()
    } else {
        name.to_string()
    }
}

/// The live caption under the Compression slider (owner request
/// 2026-11-20: what does 0..=9 even mean?): what THIS level does to the
/// file. The stops are the encoder's real deflate levels (SPEC §3.7) —
/// 0 stores the rows raw, higher packs tighter into a smaller file but
/// takes longer to save; the picture never changes.
fn png_compression_hint(level: u8) -> String {
    let meaning = match level {
        0 => "stored raw: the largest file, saved fastest",
        1..=3 => "light packing: a larger file, saved fast",
        4..=6 => "balanced packing: a middle file size and speed",
        _ => "tight packing: the smallest file, saved slowest",
    };
    format!("{level} — {meaning}")
}

/// The live caption under the Quality slider (same request): what THIS
/// quality number means — higher looks better, lower takes fewer bytes.
fn jpeg_quality_hint(quality: u8) -> String {
    let meaning = match quality {
        95..=100 => "near-perfect picture: a large file",
        75..=94 => "high quality: a moderate file",
        50..=74 => "medium quality: a small file",
        _ => "low quality: the smallest file, the picture visibly degrades",
    };
    format!("{quality} — {meaning}")
}

/// The knobless formats' knob row (owner request 2026-12-28): the slot the
/// PNG/JPEG sliders fill is ALWAYS present in the encoding group — for
/// BMP/WebP it renders DISABLED under [`DISABLED_KNOB_LABEL`], with the
/// value hidden (nothing to trade — the F17 no-options note — so no
/// number may pretend one exists). Returns the response so the tests can
/// assert the grayed state.
fn disabled_knob_row(ui: &mut egui::Ui) -> egui::Response {
    let mut inert = 50.0;
    ui.horizontal(|ui| {
        ui.label(DISABLED_KNOB_LABEL);
        ui.add_enabled(
            false,
            egui::Slider::new(&mut inert, 0.0..=100.0).show_value(false),
        )
    })
    .inner
}

impl App {
    /// Prefills the dialog from the document and shows it. The name comes
    /// from `display_name` without its image extension; the format from the
    /// display name's extension when there is one (else the last choice
    /// stays — fresh sessions start at PNG). The NATIVE refinement from the
    /// current path (folder + extension + name) runs right after this in
    /// [`super::document::save`], where the platform cfg lives.
    pub(super) fn open_save_dialog(&mut self) {
        self.save_file_name = base_name_of(&self.display_name);
        if let Some((_, ext)) = self.display_name.rsplit_once('.')
            && let Some(format) = SaveFormat::from_extension(ext)
        {
            self.save_format = format;
        }
        self.show_save_dialog = true;
    }

    /// The dialog itself, top to bottom (the order and the grouping are
    /// owner requests 2026-11-20): the composed-name preview ("Saving
    /// as") ABOVE the file name field — the result reads first — then the
    /// native Folder row DIRECTLY under it, so "what is it called" and
    /// "where does it go" read as one cluster; the format DROPDOWN (THE
    /// format choice — owner request 2026-11-19, a compact menu instead
    /// of the two-radio row since 2026-11-20); and after a visible gap
    /// the per-format encoding GROUP — the Lossless row (THE guarantee,
    /// displayed per format: PNG locks it ON, JPEG locks it OFF) sits
    /// ABOVE the knob — the PNG Compression slider or the JPEG Quality
    /// slider (the values are kept across opens) with its live meaning
    /// caption and fixed trade-off line (owner request 2026-11-20: the
    /// numbers must explain themselves); for BMP/WebP the knob slot is
    /// present but DISABLED, labeled "Compression / Quality" with no
    /// value (owner request 2026-12-28 — the strip never hides, it
    /// grays), the one-line reason staying under it — and a matching gap
    /// closes the group before the buttons. Save (rightmost per §3.7)
    /// hands over to
    /// [`super::document::commit_save_dialog`] — the dialog closes only
    /// on success (or, on web, once the download task is spawned); Cancel
    /// and the ✕ close without writing.
    pub(super) fn save_dialog(&mut self, ctx: &Context) {
        if !self.show_save_dialog {
            return;
        }
        let mut open = true;
        let mut save = false;
        let mut cancel = false;
        let id = dialog_id("save");
        dialog_window("Save Image", id, ctx)
            .open(&mut open)
            .show(ctx, |ui| {
                // The composed-name preview ABOVE the file name (owner
                // request 2026-11-20): the result reads first, then the
                // field that drives it.
                ui.weak(format!(
                    "Saving as: {}",
                    compose_file_name(&self.save_file_name, self.save_format)
                ));
                ui.horizontal(|ui| {
                    ui.label("File name");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.save_file_name).desired_width(160.0),
                    );
                });
                // The folder row DIRECTLY under the file name (same
                // request): "what is it called" and "where does it go" read
                // as one cluster.
                if file_io::FOLDER_PICKING_SUPPORTED {
                    ui.horizontal(|ui| {
                        ui.label("Folder");
                        let shown = self
                            .save_dir
                            .as_deref()
                            .map(|dir| dir.display().to_string())
                            .unwrap_or_else(|| "(not chosen)".to_string());
                        // Truncated so a long path cannot widen the dialog
                        // (a window's measured size never shrinks back).
                        ui.add(egui::Label::new(egui::RichText::new(shown).weak()).truncate());
                        // F21: the picker is async — the button grays while
                        // ANY file task is in flight (the single-dialog
                        // guard: a second portal chooser must not stack on
                        // the first one), and the click only spawns while
                        // the slot is free (belt and braces).
                        let browse =
                            ui.add_enabled(self.file_task.is_none(), egui::Button::new("Browse…"));
                        if browse.clicked() {
                            self.file_task = Some(file_io::pick_save_folder(
                                &self.ctx,
                                self.save_dir.as_deref(),
                            ));
                        }
                    });
                }
                // The format choice is a DROPDOWN (owner request
                // 2026-11-20: the two-radio row became a compact menu).
                ui.horizontal(|ui| {
                    ui.label("Format");
                    egui::ComboBox::from_id_salt("save_format")
                        .selected_text(self.save_format.label())
                        .width(120.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(
                                &mut self.save_format,
                                SaveFormat::Png,
                                SaveFormat::Png.label(),
                            );
                            ui.selectable_value(
                                &mut self.save_format,
                                SaveFormat::Jpeg,
                                SaveFormat::Jpeg.label(),
                            );
                            ui.selectable_value(
                                &mut self.save_format,
                                SaveFormat::Bmp,
                                SaveFormat::Bmp.label(),
                            );
                            ui.selectable_value(
                                &mut self.save_format,
                                SaveFormat::Webp,
                                SaveFormat::Webp.label(),
                            );
                        });
                });
                // The encoding group is separated from the rows above by
                // vertical distance (owner request 2026-11-20: the Lossless
                // row + the knob + its captions are one semantic unit and
                // must read as a block).
                ui.add_space(GROUP_GAP);
                match self.save_format {
                    SaveFormat::Png => {
                        // The Lossless row ABOVE the knob (same request): the
                        // guarantee is the headline, the effort slider is the
                        // detail under it. PNG cannot be lossy, so the row is
                        // a locked-ON display of the guarantee, not a toggle
                        // (a toggle would be a placebo — unchecking could not
                        // change anything).
                        let mut lossless = true;
                        ui.horizontal(|ui| {
                            ui.add_enabled(false, egui::Checkbox::new(&mut lossless, "Lossless"));
                            ui.weak("(always — PNG is lossless)");
                        });
                        ui.horizontal(|ui| {
                            ui.label("Compression");
                            ui.add(egui::Slider::new(&mut self.save_png_compression, 0..=9));
                        });
                        // The numbers must explain themselves (owner request
                        // 2026-11-20): the live caption names the CURRENT
                        // level's effect, the tail pins the never-changes fact.
                        ui.weak(png_compression_hint(self.save_png_compression));
                        ui.weak(PNG_COMPRESSION_TAIL);
                    }
                    SaveFormat::Jpeg => {
                        // The locked-OFF Lossless row above the knob, like the
                        // PNG branch (JPEG is always lossy — the pinned encoder
                        // cannot write a lossless JPEG and browsers cannot
                        // decode one).
                        let mut lossless = false;
                        ui.horizontal(|ui| {
                            ui.add_enabled(false, egui::Checkbox::new(&mut lossless, "Lossless"));
                            ui.weak("(never — JPEG is always lossy)");
                        });
                        ui.horizontal(|ui| {
                            ui.label("Quality");
                            ui.add(egui::Slider::new(&mut self.save_quality, 1..=100));
                        });
                        // The live caption + the scale direction, same as the
                        // PNG row (owner request 2026-11-20).
                        ui.weak(jpeg_quality_hint(self.save_quality));
                        ui.weak(JPEG_QUALITY_TAIL);
                    }
                    SaveFormat::Bmp => {
                        // The locked-ON Lossless row, the same display
                        // convention as PNG — BMP is lossless (the format
                        // stores its rows uncompressed). Under it the knob
                        // slot NEVER hides (owner request 2026-12-28): the
                        // grayed "Compression / Quality" row marks where
                        // the PNG/JPEG sliders sit — BMP has nothing to
                        // trade (F17's no-options note), so the row is
                        // DISABLED and numberless — and the one-line
                        // reason below says why.
                        let mut lossless = true;
                        ui.horizontal(|ui| {
                            ui.add_enabled(false, egui::Checkbox::new(&mut lossless, "Lossless"));
                            ui.weak("(always — BMP is lossless)");
                        });
                        disabled_knob_row(ui);
                        ui.weak("The file stores every pixel uncompressed — nothing to tune.");
                    }
                    SaveFormat::Webp => {
                        // The locked-ON Lossless row, the same display
                        // convention as PNG and BMP — the save IS lossless
                        // (the pinned encoder writes the lossless VP8L
                        // flavor only). The knob slot NEVER hides (owner
                        // request 2026-12-28): the grayed "Compression /
                        // Quality" row marks the slider's slot — a lossy
                        // save would need the C libwebp and the lossless
                        // one has nothing to tune (the F17 options note),
                        // so the row is DISABLED and numberless — and the
                        // one-line reason below says why.
                        let mut lossless = true;
                        ui.horizontal(|ui| {
                            ui.add_enabled(false, egui::Checkbox::new(&mut lossless, "Lossless"));
                            ui.weak("(always — the WebP save is lossless)");
                        });
                        disabled_knob_row(ui);
                        ui.weak("The encoder writes the lossless flavor — a lossy save would need the C libwebp.");
                    }
                }
                // A matching gap closes the group before the buttons.
                ui.add_space(GROUP_GAP);
                let (save_hit, cancel_hit) = dialog_button_row(ui, "Save", "Cancel");
                save = save_hit;
                cancel = cancel_hit;
            });
        if save {
            if self.commit_save_dialog() {
                self.show_save_dialog = false;
                forget_dialog_position(ctx, id);
            }
        } else if cancel || !open {
            self.show_save_dialog = false;
            forget_dialog_position(ctx, id);
        }
    }
}

#[cfg(test)]
mod tests;
