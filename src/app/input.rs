//! Raw input handling of the canvas — the module map. The frame dispatch
//! happens in the orchestrator's `draw_canvas` ([`super`]); this module
//! owns the handlers:
//!
//! - [`hotkeys`] — the GLOBAL hotkeys (SPEC §3.9): the tool keys, F2's
//!   inline layer rename, the GLOBAL Esc deselect, the clipboard combos
//!   (plain keys + the web's dedicated Copy/Cut/Paste events), Ctrl+A,
//!   the bracket size nudges, the undo/redo pair.
//! - [`stroke`] — the freehand gesture machinery (pencil / brush /
//!   eraser): press/drag/release, the color/tool freeze, the smoothed
//!   piece painting (the wet layer for brush/eraser), the ONE-node commit
//!   with the no-op gesture rule, the state reset, and the shared
//!   [`pointer_move_positions`] stream extractor.
//! - [`pick_fill`] — the click tools: the Eyedropper's sampling and the
//!   Fill tool's flood click (the wand's core + the zero-written-bbox
//!   guard).
//! - [`touch_takeover`] — the multi-touch takeover's revert: the second
//!   finger's landing frame leaves NOTHING the session painted behind.
//!
//! GLOBAL keys owned here: the GLOBAL Esc deselect — a DOCUMENT-state
//! deselect, not a Select-tool fixture, so any tool's Esc drops it; the
//! guards skip the key while a select gesture / preview / Text entry is
//! pending, so every local consumer keeps its Esc meanings. THE NO-OP
//! GESTURE RULE (owner request 2026-12-05): a gesture that writes NO
//! pixel of the active layer records no history node and no Tool Log row
//! — the paint primitives report their writes honestly and the commits
//! gate the node on them (the preview commits in [`super::preview`]; the
//! Text commit in [`super::text_tool`]; the zero-offset move release in
//! [`super::selection`]).
//!
//! Tool-bound gestures (Line/Curve/Shape/Text) live in [`super::preview`]
//! and [`super::text_tool`]. Split off `app.rs` by the owner request
//! 2026-11-13. The owner's 2026-12-15 split round took the grown file
//! apart along its task seams (pure code motion): [`hotkeys`],
//! [`stroke`], [`pick_fill`], [`touch_takeover`]. This parent keeps only
//! the module map and the cross-subtree re-export.

mod hotkeys;
mod pick_fill;
mod stroke;
mod touch_takeover;

pub(super) use stroke::pointer_move_positions;

// The test topics' `use super::super::*` glob rides these bindings (the
// same names the monolithic file used to carry in its own use block).
#[cfg(test)]
use crate::tools::{PencilTrail, SmoothPiece, Tool, pencil_pixel};
#[cfg(test)]
use eframe::egui::{self, Color32, PointerButton, Pos2};

#[cfg(test)]
mod tests;
