//! The clipboard subsystem (owner request 2026-12-23, the DEBTS-functional
//! F18 OS-interop half): the in-app clipboard's PASTE side and the bridge
//! to the OS clipboard.
//!
//! The owner's protocol, in full:
//! - Ctrl+C / Ctrl+X ([`selection::ops`](super::selection::ops)) save the
//!   selected pixels into the in-app clipboard AND write a random
//!   16-character TOKEN string into the system clipboard (through egui's
//!   [`egui::Context::copy_text`] — egui-winit's own clipboard); the token
//!   is remembered in [`App::clipboard_token`]. The system clipboard
//!   carries ONLY the string — the pixels never leave the app.
//! - Ctrl+V (any of the three surfaces — the hotkey, the Edit menu, the
//!   Select panel — all land here) consults the system clipboard through
//!   [`file_io::OsClipboard`](crate::file_io::OsClipboard) and decides:
//!   1. the remembered token → the INTERNAL clipboard's piece (what the
//!      copy/cut saved) floats;
//!   2. an image (any platform-decodable one — a screenshot, another
//!      app's copy, Windows Explorer's COPIED IMAGE FILE — the bridge
//!      resolves the file reference on disk, `file_io/clipboard.rs`) →
//!      THE IMAGE floats, through the same pending-paste machinery; an
//!      image LARGER than the canvas first opens the "Paste Image"
//!      question ([`App::pending_paste_image`], the dialog in
//!      [`dialogs`](super::dialogs)): scale it down to fit, keep it
//!      full size (the overflow clips at the stamp), or cancel;
//!   3. anything else (foreign text, unreadable formats, an empty
//!      clipboard) → "unclear": the internal clipboard's piece;
//!   4. unclear AND the internal clipboard empty → nothing happens.
//!
//!   On web the bridge answers "nothing" (a stub), so every web paste is
//!   rule 3 — the in-app behavior the web build has always had.
//!
//! The pure helpers ([`make_token`], [`paste_decision`], [`fit_within`])
//! are table-tested here; the seeding mechanics (the float, the drag, the
//! commit) stay in [`paste_drag`](super::selection::paste_drag) — this
//! module only decides WHAT floats. `paste_clipboard` moved here from
//! `selection::ops` (the 2026-12-23 round): the op is no longer a pure
//! in-app seed — it is the decision entry for all three surfaces.

use tiny_skia::Pixmap;

use super::App;
use crate::history_tree::ResizeFilter;

/// What one read of the OS clipboard turned into for the decision: the
/// bridge's [`OsClipContent`](crate::file_io::OsClipContent) with the
/// image already converted to a premultiplied pixmap (a decode failure
/// lands in `Nothing` — "unclear").
#[derive(Debug, PartialEq)]
pub(in crate::app) enum OsRead {
    /// Text and no image: our token or foreign text.
    Text(String),
    /// A decodable image (straight RGBA already premultiplied into a
    /// pixmap).
    Image(Pixmap),
    /// Empty, unreadable, or no real clipboard (web, a failed connection).
    Nothing,
}

/// The paste verdict ([`paste_decision`]): what Ctrl+V does.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::app) enum PasteDecision {
    /// Seed the float from the internal clipboard (rule 1 and rule 3).
    Internal,
    /// The OS clipboard carries an image — receive it (rule 2).
    OsImage,
    /// Nothing anywhere — the silent no-op (rule 4).
    Nothing,
}

/// The owner's decision tree, PURE (the table lives in
/// `clipboard/tests.rs`): the remembered token wins first, a decodable
/// image second, everything else falls back to the internal clipboard
/// when it holds something — and to nothing when it does not.
pub(in crate::app) fn paste_decision(
    read: &OsRead,
    token: Option<&str>,
    internal: bool,
) -> PasteDecision {
    match read {
        OsRead::Text(text) if Some(text.as_str()) == token => PasteDecision::Internal,
        OsRead::Image(_) => PasteDecision::OsImage,
        OsRead::Text(_) | OsRead::Nothing => {
            if internal {
                PasteDecision::Internal
            } else {
                PasteDecision::Nothing
            }
        }
    }
}

/// A random 16-character alphanumeric token (the owner's protocol: the
/// string the system clipboard carries on every copy/cut). PURE — the
/// seed comes from the caller (`App::announce_clipboard_token` mixes the
/// egui frame time with a process-global counter, platform-neutral — no
/// `std::time` on the wasm path). xorshift64* over a 62-character
/// alphabet: uniform enough for a marker string, no dependency behind it.
pub(in crate::app) fn make_token(seed: u64) -> String {
    const ALPHABET: &[u8; 62] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut state = if seed == 0 {
        0x9E37_79B9_7F4A_7C15
    } else {
        seed
    };
    let mut token = String::with_capacity(16);
    for _ in 0..16 {
        state ^= state >> 12;
        state = state.wrapping_mul(0x2545_F491_4F6C_DD1D);
        state ^= state >> 25;
        token.push(ALPHABET[(state % ALPHABET.len() as u64) as usize] as char);
    }
    token
}

/// The largest aspect-preserving size of an image INSIDE a `max` box,
/// rounded DOWN to whole pixels (never upscaled: a fitting image answers
/// `None` — no modal, no resample). `None` also for a zero-sized box
/// (nothing fits) — the caller keeps the image as is.
pub(in crate::app) fn fit_within(image: (u32, u32), max: (u32, u32)) -> Option<(u32, u32)> {
    if max.0 == 0 || max.1 == 0 {
        return None;
    }
    if image.0 <= max.0 && image.1 <= max.1 {
        return None;
    }
    // The scale that pulls the LONGER overflow axis inside; the other
    // axis follows (the aspect ratio is kept), rounded down, minimum 1.
    let scale = (max.0 as f64 / image.0 as f64).min(max.1 as f64 / image.1 as f64);
    let width = ((image.0 as f64 * scale).floor() as u32).max(1);
    let height = ((image.1 as f64 * scale).floor() as u32).max(1);
    Some((width, height))
}

/// The token-sequence counter: one copy/cut advances it, so two copies in
/// the same egui frame (the `time` seed frozen) still mint different
/// tokens.
static TOKEN_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

impl App {
    /// Writes the token for a fresh copy/cut: mint it, remember it (the
    /// paste decision compares against this), hand it to egui — the
    /// system clipboard receives the STRING (native: egui-winit's
    /// clipboard writes egui's `CopyText` command). The write is gated on
    /// the bridge being reachable: a session without any OS clipboard
    /// (a failed connection, the web build, the headless tests) has no
    /// paste-decision use for the string. The pixels stay in the app.
    pub(in crate::app) fn announce_clipboard_token(&mut self) {
        use std::sync::atomic::Ordering;
        let time_bits = self.ctx.input(|i| i.time).to_bits();
        let seq = TOKEN_SEQ.fetch_add(1, Ordering::Relaxed);
        let seed = time_bits
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .wrapping_add(seq.wrapping_mul(0xBF58_476D_1CE4_E5B9));
        let token = make_token(seed);
        self.clipboard_token = Some(token.clone());
        if self.os_clipboard.available() {
            self.ctx.copy_text(token);
        }
    }

    /// One read of the OS clipboard as a decision input: the bridge's
    /// content, the image already premultiplied (a decode failure — a
    /// clipboard that lied about its payload — reads as `Nothing`,
    /// "unclear").
    fn os_paste_read(&mut self) -> OsRead {
        match self.os_clipboard.read() {
            crate::file_io::OsClipContent::Text(text) => OsRead::Text(text),
            crate::file_io::OsClipContent::Image {
                width,
                height,
                rgba,
            } => match crate::file_io::pixmap_from_rgba_straight(width, height, &rgba) {
                Some(pixmap) => OsRead::Image(pixmap),
                None => OsRead::Nothing,
            },
            crate::file_io::OsClipContent::Nothing => OsRead::Nothing,
        }
    }

    /// Paste (owner request 2026-12-23): the DECISION ENTRY for all three
    /// surfaces (the Ctrl+V hotkey, the Edit menu, the Select panel —
    /// every call site unchanged from the in-app-only era). A canvas
    /// gesture in flight (a stroke, a move drag, a text entry) refuses
    /// the paste first (the Select All hotkey's rule — the pending would
    /// freeze the gesture's per-frame dispatch), then
    /// [`paste_decision`] routes:
    /// - Internal → the in-app piece floats ([`App::seed_paste`]);
    /// - OsImage → the OS image floats, or the "Paste Image" question
    ///   opens for an oversized one;
    /// - Nothing → the silent no-op.
    pub(in crate::app) fn paste_clipboard(&mut self) {
        if self.canvas_gesture_active() {
            return;
        }
        let read = self.os_paste_read();
        match paste_decision(
            &read,
            self.clipboard_token.as_deref(),
            self.clipboard.is_some(),
        ) {
            PasteDecision::Internal => self.seed_from_internal(),
            PasteDecision::OsImage => {
                if let OsRead::Image(image) = read {
                    self.receive_os_image(image);
                }
            }
            PasteDecision::Nothing => {}
        }
    }

    /// The internal clipboard's piece starts FLOATING above the canvas as
    /// the pending paste — the pre-OS-bridge `paste_clipboard` behavior
    /// (owner request 2026-12-22): an empty in-app clipboard is a silent
    /// no-op, the seeding itself is [`App::seed_paste`] (it lives in
    /// [`selection::ops`](super::selection::ops) — the only place the
    /// `PasteDrag` fields are constructible).
    fn seed_from_internal(&mut self) {
        let Some(clip) = self.clipboard.clone() else {
            return;
        };
        self.seed_paste(clip);
    }

    /// An OS image arrived on paste (rule 2): a piece that fits the
    /// canvas floats immediately; one LARGER than the canvas in either
    /// axis opens the "Paste Image" question instead ([`App::pending_paste_image`]
    /// — scale down to fit, full size (the overflow clips at the stamp),
    /// or cancel; the owner allowed a modal window for the oversize case
    /// 2026-12-23) — committing a full-size piece through a drag is
    /// ALSO the crop-by-placement tool: the stamp clips to the canvas,
    /// so the user drags the wanted strip over the canvas.
    fn receive_os_image(&mut self, image: Pixmap) {
        let oversized = fit_within(
            (image.width(), image.height()),
            (self.canvas.width, self.canvas.height),
        )
        .is_some();
        if oversized {
            self.pending_paste_image = Some(image);
        } else {
            self.seed_paste(image);
        }
    }

    /// The "Paste Image" question's Scale answer: the piece resamples
    /// DOWN to the largest canvas-fitting size (the aspect kept,
    /// Lanczos3 — the resize machinery's sharpest filter, the same
    /// [`crate::layers::rescale`] the Resize dialog's Image mode rides)
    /// and floats. A piece that no longer needs shrinking (the canvas
    /// grew while the question was open) floats unchanged.
    pub(in crate::app) fn paste_image_scaled(&mut self) {
        let Some(image) = self.pending_paste_image.take() else {
            return;
        };
        match fit_within(
            (image.width(), image.height()),
            (self.canvas.width, self.canvas.height),
        ) {
            Some((width, height)) => {
                let scaled = crate::layers::rescale(&image, ResizeFilter::Lanczos3, width, height);
                self.seed_paste(scaled);
            }
            None => self.seed_paste(image),
        }
    }

    /// The "Paste Image" question's Full-size answer: the piece floats at
    /// its native size — the commit clips the overflow to the canvas
    /// (the stamp's clip rule), so dragging the piece over the canvas
    /// picks the strip to keep.
    pub(in crate::app) fn paste_image_full_size(&mut self) {
        let Some(image) = self.pending_paste_image.take() else {
            return;
        };
        self.seed_paste(image);
    }

    /// Drops the "Paste Image" question unanswered (the Cancel button,
    /// the ✕, a document reset) — a pure state drop: nothing floated,
    /// nothing stamped, the internal clipboard untouched.
    pub(in crate::app) fn cancel_paste_image(&mut self) {
        self.pending_paste_image = None;
    }
}

#[cfg(test)]
mod tests;
