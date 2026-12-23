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

#[cfg(test)]
mod tests;
