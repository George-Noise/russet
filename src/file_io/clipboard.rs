//! The OS-clipboard bridge (owner request 2026-12-23, the DEBTS-functional
//! F18 OS-interop half): russet's Ctrl+C/X writes a random 16-character
//! TOKEN string into the system clipboard (through egui's own
//! [`egui::Context::copy_text`] → egui-winit's clipboard — this exact
//! arboard crate already compiled via eframe's `clipboard` feature), and
//! Ctrl+V consults the system clipboard through THIS bridge before
//! deciding what to paste (the decision lives in [`crate::app::clipboard`]).
//!
//! The platform split follows the [`super::screenshots`] pattern: one
//! name, two cfg halves, zero cfg at the call sites (`App` holds
//! `file_io::OsClipboard`, a platform-neutral type). Native carries the
//! real arboard handle (`get_image` first, `get_text` second — a mixed
//! text+image clipboard is the image's, per the owner's decision tree:
//! our token never coexists with an image because copy writes ONLY the
//! token string); web is a stub that answers "nothing" — the browser
//! paste DOM event's text still reaches the hotkey ladder unchanged, so
//! the web build keeps its in-app-clipboard behavior exactly as before.
//!
//! The instance is held for the app's lifetime (the arboard recommended
//! usage): constructing it lazily per read would open an X11/Wayland
//! connection on every Ctrl+V, and arboard's clipboard content on X11 is
//! served by the owner connection for as long as it lives. A failed
//! construction (a headless session, a denied connection) is PERSISTENT
//! and quiet: the bridge answers "nothing" forever, and every paste falls
//! back to the in-app clipboard — the never-panics rule.
//!
//! The copied-FILE case (owner report 2026-12-23: a .png copied in
//! Windows Explorer would not paste): Explorer puts NO pixels and NO text
//! on the clipboard — no `CF_DIB` for the image read, no `CF_UNICODETEXT`
//! for the text read — only a FILE LIST (`CF_HDROP`) plus shell formats
//! arboard does not understand, so both reads came back empty and the
//! paste fell to the rules 3/4 (an internal-clipboard fallback, a silent
//! no-op when that is empty too). After arboard's two reads fail, the
//! bridge now probes the clipboard for that file list directly — through
//! the pinned `clipboard-win` crate's SAFE one-call wrapper
//! (`get_clipboard(formats::FileList)`: open with retries, read, close on
//! drop; owner-approved 2026-12-23 — the probe's FIRST version hand-declared
//! the user32/kernel32 FFI, and the owner's same-day law BANNED unsafe
//! project-wide, so the hand-declared half is retired; see AGENTS.md),
//! picks the first entry the pinned `image` codecs can decode
//! (png/jpg/jpeg/bmp — the enabled feature flags) and reads it from disk:
//! the copied file answers as the SAME [`OsClipContent::Image`] a
//! screenshot or another app's copy does, so the decision tree (rule 2:
//! the float, the oversized "Paste Image" question) runs unchanged. The
//! pick and the decode are pure ([`first_image_file`],
//! [`decode_image_file`] — the `any(windows, test)` reach of the
//! screenshots pattern, tested on every platform); the file-list read is
//! the wrapper's Windows-only half. Non-Windows native: a copied file
//! stays foreign text or nothing (the rules 3/4).

use tiny_skia::Pixmap;

/// What one read of the system clipboard came back with. `Image` carries
/// STRAIGHT (non-premultiplied) RGBA-8 bytes exactly as the platform
/// clipboard hands them over — the premultiplied-pixmap conversion is
/// [`pixmap_from_rgba_straight`], one step away. The variant set is
/// platform-neutral so `App`'s paste decision compiles unchanged on wasm.
#[derive(Debug, PartialEq, Eq)]
pub enum OsClipContent {
    /// Text on the clipboard and NO image beside it: either OUR token
    /// (the paste decision compares against the remembered one) or
    /// foreign text — "unclear" per the decision tree. Never constructed
    /// on wasm (the stub answers `Nothing`) — the same `allow` the
    /// `FileOutcome::Saved` variant carries.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    Text(String),
    /// An image on the clipboard (straight RGBA-8, dims guaranteed to
    /// match `rgba.len() / 4`). Foreign text riding beside it (a
    /// browser's HTML + bitmap copy) is dropped here: the image is the
    /// pasteable content. Never constructed on wasm — see `Text`.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    Image {
        width: usize,
        height: usize,
        rgba: Vec<u8>,
    },
    /// Nothing the app can make sense of (an empty clipboard, formats
    /// the platform backend cannot read) — or no clipboard at all (the
    /// web stub, a failed connection). The paste decision treats it as
    /// "unclear".
    Nothing,
}

/// The app's one OS-clipboard handle. Platform-neutral struct, cfg'd
/// inner half (see the module docs).
pub struct OsClipboard {
    #[cfg(not(target_arch = "wasm32"))]
    inner: Option<arboard::Clipboard>,
}

impl OsClipboard {
    /// The REAL app's constructor: one connection for the app's lifetime;
    /// a failure stays `None` (the quiet, internal-clipboard-only mode).
    pub fn new() -> Self {
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            inner: arboard::Clipboard::new().ok(),
        }
    }

    /// The TEST constructor (the headless scenario/selection suites): the
    /// bridge is force-disabled so a `cargo test` run never touches the
    /// machine's real clipboard — a paste decision in tests always falls
    /// back to the in-app clipboard, exactly like a web build.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn disabled() -> Self {
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            inner: None,
        }
    }

    /// Whether a real clipboard is reachable (`false` on web, after a
    /// failed construction, and in the disabled test bridge). The token
    /// announce checks it before writing anything.
    pub fn available(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.inner.is_some()
        }
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
    }

    /// One read of the system clipboard: the image wins over a text that
    /// rides beside it (a browser's HTML + bitmap copy), the text wins
    /// alone, everything else is "nothing" — the decision tree's inputs,
    /// exactly. Never panics: every backend failure maps to
    /// [`OsClipContent::Nothing`].
    pub fn read(&mut self) -> OsClipContent {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Some(clipboard) = self.inner.as_mut() else {
                return OsClipContent::Nothing;
            };
            if let Ok(image) = clipboard.get_image() {
                let (width, height) = (image.width, image.height);
                return OsClipContent::Image {
                    width,
                    height,
                    rgba: image.bytes.into_owned(),
                };
            }
            if let Ok(text) = clipboard.get_text() {
                return OsClipContent::Text(text);
            }
            if let Some(content) = file_list_image() {
                return content;
            }
            OsClipContent::Nothing
        }
        #[cfg(target_arch = "wasm32")]
        {
            OsClipContent::Nothing
        }
    }
}

/// Converts STRAIGHT (non-premultiplied) RGBA-8 bytes — the clipboard
/// image's layout — into the premultiplied pixmap every russet surface
/// expects (the inverse of the encode side's `ColorU8::from_rgba(..)
/// .premultiply()` loop in [`super::codecs::pixmap_from_image`]; at full
/// alpha the two layouts coincide byte for byte). `None` on a dimension
/// or buffer mismatch (a clipboard that lied about its payload) — the
/// caller falls back to "unclear".
pub(crate) fn pixmap_from_rgba_straight(
    width: usize,
    height: usize,
    rgba: &[u8],
) -> Option<Pixmap> {
    if width == 0 || height == 0 || rgba.len() != width * height * 4 {
        return None;
    }
    let mut pixmap = Pixmap::new(width as u32, height as u32)?;
    let (pixels, rest) = rgba.as_chunks::<4>();
    debug_assert!(rest.is_empty(), "the length guard above keeps no rest");
    for (dst, src) in pixmap.pixels_mut().iter_mut().zip(pixels) {
        *dst = tiny_skia::ColorU8::from_rgba(src[0], src[1], src[2], src[3]).premultiply();
    }
    Some(pixmap)
}

/// The FILE-REFERENCE probe's platform halves (the call site is
/// [`OsClipboard::read`]'s native half, after arboard's image and text
/// reads both failed). Windows: the safe `clipboard-win` read of the
/// `CF_HDROP` file list. Everything else (native non-Windows): `None` — a
/// copied file stays "unclear" (the rules 3/4); on wasm the probe does not
/// exist (the stub read never references it).
#[cfg(windows)]
fn file_list_image() -> Option<OsClipContent> {
    file_probe::clipboard_image_file()
}

#[cfg(all(not(windows), not(target_arch = "wasm32")))]
fn file_list_image() -> Option<OsClipContent> {
    None
}

/// The first path of a copied-file list whose extension the pinned `image`
/// crate can decode — `png`/`jpg`/`jpeg`/`bmp`/`webp`, the codecs the
/// enabled feature flags compile in. The list arrives already parsed
/// (`clipboard-win`'s `FileList` getter hands over the paths; the
/// `DROPFILES`/HDROP wire format is the wrapper's job). The extension only
/// GATES which file gets read (`image`'s magic-byte sniffing re-checks the
/// bytes later); a renamed `.png`→`.txt` will not paste. PURE —
/// table-tested. `None` when the list carries no image file (a copied
/// `.txt`, a folder, a mixed selection without images).
#[cfg(any(windows, test))]
fn first_image_file(paths: &[String]) -> Option<String> {
    paths.iter().find_map(|path| {
        let ext = std::path::Path::new(path)
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.to_ascii_lowercase());
        if matches!(
            ext.as_deref(),
            Some("png") | Some("jpg") | Some("jpeg") | Some("bmp") | Some("webp")
        ) {
            Some(path.clone())
        } else {
            None
        }
    })
}

/// Decodes image FILE bytes into the bridge's `Image` answer (straight
/// RGBA-8 — the same contract [`pixmap_from_rgba_straight`]'s caller
/// consumes). `None` when the bytes are not a decodable image (a lying
/// extension, a format the enabled codecs do not cover — gif/tiff): the
/// paste falls to the rules 3/4. No panic — every failure is `None`.
/// Compiled for Windows (the probe) and tests (the fixtures).
#[cfg(any(windows, test))]
fn decode_image_file(bytes: &[u8]) -> Option<OsClipContent> {
    let decoded = image::load_from_memory(bytes).ok()?;
    let rgba = decoded.to_rgba8();
    Some(OsClipContent::Image {
        width: rgba.width() as usize,
        height: rgba.height() as usize,
        rgba: rgba.into_raw(),
    })
}

/// The Windows copied-FILE probe, through the pinned `clipboard-win`
/// crate's SAFE one-call wrapper (owner order 2026-12-23: unsafe is
/// banned project-wide — the probe's FIRST version hand-declared the
/// `user32`/`kernel32` FFI and is retired; every Win32 call is an unsafe
/// one, so a safe wrapper crate is the only way to reach the clipboard's
/// file list). `get_clipboard(formats::FileList)` opens the clipboard with
/// 10 retries (5 ms apart, Chrome's spacing), reads the `CF_HDROP` list
/// and closes it on drop — the clipboard is NEVER held across the slow
/// disk read/decode. Every failure is a quiet `None` (the rules 3/4
/// fallback), never a panic.
#[cfg(windows)]
mod file_probe {
    use super::{OsClipContent, decode_image_file, first_image_file};

    /// One probe: the clipboard carries an image FILE (Explorer's copied
    /// .png) → the file's decoded pixels; anything else → `None`.
    pub(super) fn clipboard_image_file() -> Option<OsClipContent> {
        // An unreachable clipboard (another process is mid-copy through
        // every retry, a denied open) and an unreadable list answer a
        // quiet `None` alike — the paste falls to the rules 3/4. The
        // turbofish pins the getter's `R` (the crate carries the
        // `Vec<String>` impl alone at our feature set, but the generic
        // helper's return type never infers from the format argument).
        let paths =
            clipboard_win::get_clipboard::<Vec<String>, _>(clipboard_win::formats::FileList)
                .ok()?;
        let path = first_image_file(&paths)?;
        // The clipboard is already CLOSED here (the wrapper's guard
        // dropped at the call's end) — the disk read and decode below
        // hold no system clipboard hostage.
        let raw = std::fs::read(&path).ok()?;
        decode_image_file(&raw)
    }
}

#[cfg(test)]
mod tests;
