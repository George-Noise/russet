//! The Select tool's interaction (owner request 2026-11-20): region
//! gestures (rectangle / lasso per [`crate::tools::SelectMode`]), the add (Shift) /
//! subtract (Alt) modifiers, the move drag, and the clipboard ops
//! (copy / cut / paste / crop). A child module of `app`, so it can touch
//! `App`'s private fields; the PURE domain (regions, the mask, the
//! boundary loops, the pixel helpers) lives in [`crate::selection`], and
//! the crop orchestration (one `crop` node per layer) in
//! [`crate::layers::LayerStack::crop_all`] — the same per-layer shape the
//! Resize dialog commits (owner request: "so there is no code duplication —
//! tie it somehow to the code that does the resize").
//!
//! Gesture model (mirrors [`super::preview`]):
//! - press OUTSIDE the selection (or with a modifier held) starts a region
//!   drag — replace (no modifier), add (Shift), subtract (Alt), frozen at
//!   press like the Shape tools freeze their colors; in the WAND mode
//!   (owner request 2026-11-23: the Paint.NET click-select) there is no
//!   drag — the press floods the clicked color band on the active layer
//!   and applies the reached pixels as a [`Region::Wand`] at once;
//! - press INSIDE the selection without modifiers starts a MOVE: the
//!   selected pixels lift into a floating buffer (erased from the layer —
//!   the layer's ONLY write until the release) and follow the pointer as
//!   a GPU overlay ABOVE the canvas, visible past the canvas bounds
//!   (owner redesign 2026-11-20); release commits the stamp at the final
//!   offset with ONE move node, Esc / a tool switch / a pan restores the
//!   backup (the wand mode re-wands instead — the move stays a Rect/Lasso
//!   affordance);
//! - release of a region gesture applies the region to the selection (a
//!   plain lasso click — fewer than 3 points — deselects);
//! - Esc with no pending gesture deselects.
//!
//! The selection is DOCUMENT state, not history: it survives tool
//! switches, is cleared on New/Open/resize/crop, and the overlay (the
//! dashed boundary loops — white underlay + black dashes) draws under
//! EVERY tool via [`App::draw_selection_overlay`]. The clipboard holds
//! the in-app extract (survives document switches) AND bridges to the OS
//! clipboard (owner request 2026-12-23, the F18 OS-interop half — the
//! token announce on copy/cut, the OS read on paste; the DECISION lives
//! in [`super::clipboard`], the SEED in [`ops`]); paste floats FIRST
//! (owner request 2026-12-22: the pending paste — the clipboard's piece
//! hovers above the canvas until the user places it, the
//! DEBTS-functional F18 half), stamping only at the commit.
//!
//! The owner's 2026-12-15 split round took the grown file apart along its
//! task seams (pure code motion): [`gesture`] (the press/drag/release
//! dispatch + the wand), [`move_drag`] (the lift/commit/cancel), [`ops`]
//! (the clipboard + Select All + crop), [`paste_drag`] (the pending
//! paste's interaction + commit — owner request 2026-12-22), [`overlay`]
//! (the ants + the foreground move/paste overlays). This parent keeps the
//! shared gesture TYPES and the clip helper every tool borrows.

use eframe::egui::{self, Pos2};

use super::App;

mod gesture;
mod move_drag;
mod ops;
mod overlay;
mod paste_drag;

/// The pending gesture of the Select tool. Borrow discipline: every frame
/// step TAKES the gesture out (`std::mem::replace` with
/// [`SelectGesture::None`]), works on owned values, and puts it back — the
/// pixel work touches `self.layers`/`self.canvas` while the gesture rides
/// in local bindings.
pub(super) enum SelectGesture {
    None,
    /// A rectangle dragged from `start` to `current`.
    RectDrag {
        start: Pos2,
        current: Pos2,
        op: RegionOp,
    },
    /// A freeform lasso: the pointer path so far (closed on release).
    LassoDrag {
        points: Vec<Pos2>,
        op: RegionOp,
    },
    /// The selected pixels are lifted: `floating` holds the mask-shaped
    /// copy, `backup` the FULL pre-drag bytes of the active layer (the
    /// cancel restore), `origin` the bounds the lift happened at, `offset`
    /// the live integer shift. The LAYER is
    /// written exactly TWICE total — the erase at the lift and the stamp
    /// at the release; during the drag the floating pixels ride as a GPU
    /// overlay ABOVE the canvas, visible past the canvas bounds (owner
    /// redesign 2026-11-20: the per-frame restore/erase/stamp painted
    /// unclear artifacts, and the dragged part must be a separate element
    /// from the canvas until release).
    MoveDrag {
        floating: tiny_skia::Pixmap,
        backup: tiny_skia::Pixmap,
        origin: crate::selection::IRect,
        grab: Pos2,
        offset: (i64, i64),
        /// The floating pixels as a GPU texture (premultiplied sRGBA),
        /// drawn by [`App::draw_move_overlay`]. The gesture keeps the
        /// handle alive for as long as the id is sampled (the
        /// texture-dies-with-handle rule) and drops it at the commit.
        overlay: egui::TextureHandle,
    },
}

impl SelectGesture {
    /// A region or move gesture is pending: the side-button undo/redo
    /// guard ([`super::mouse_side`]) swallows its presses so a mid-drag
    /// undo cannot corrupt the pending commit (a MoveDrag also holds the
    /// lifted pixels' invariant).
    pub(super) fn is_active(&self) -> bool {
        !matches!(self, SelectGesture::None)
    }
}

/// The pending paste (owner request 2026-12-22, the DEBTS-functional F18
/// half): the clipboard's piece floats ABOVE the canvas — nothing is
/// stamped until the user places it, so the paste no longer lands at the
/// viewport center and forces a move dance (the old paste + move pair
/// recorded TWO nodes). Seeded by [`App::paste_clipboard`] at the old
/// stamp position (viewport-centered, clamped inside the canvas); the
/// interaction, the commit and the cancel live in [`paste_drag`], the
/// rendering in [`overlay`]. While the piece waits, `App::paste_drag` is
/// `Some` and the canvas input belongs to the paste (the per-tool
/// dispatch stands down — the modal contract), the hotkey ladder's
/// GLOBAL Esc stands down (the piece's own Esc cancels it), and the
/// pixels ride a GPU overlay texture like the move drag's (kept alive by
/// the state, dropped at the commit).
pub(super) struct PasteDrag {
    /// The floating pixels: the clipboard's mask-shaped extract.
    floating: tiny_skia::Pixmap,
    /// The seed rect the piece occupies at the pending's start (the old
    /// paste's viewport-centered, canvas-clamped position); `origin` plus
    /// `offset` is the piece's CURRENT rect.
    origin: crate::selection::IRect,
    /// The canvas point the drag grabbed (`Some` from the press inside
    /// the piece to the release; `None` while the piece waits for its
    /// first grab).
    grab: Option<Pos2>,
    /// The live integer shift from `origin` while the drag rides (the
    /// layer is never written during it — the overlay carries the pixels).
    offset: (i64, i64),
    /// The floating pixels as a GPU texture (premultiplied sRGBA), drawn
    /// by [`App::draw_paste_overlay`]. The texture-dies-with-handle rule:
    /// the state keeps the handle alive for as long as the id is sampled
    /// and drops it at the commit.
    overlay: egui::TextureHandle,
}

/// What the region gesture does to the existing selection at release —
/// frozen at press from the modifiers (owner request: add MORE regions to
/// the selection or remove regions, "also by rectangle or lasso").
#[derive(Clone, Copy, PartialEq)]
pub(super) enum RegionOp {
    /// No modifier — the new region replaces the selection.
    Replace,
    /// Shift held — union.
    Add,
    /// Alt held — cut out.
    Subtract,
}

impl App {
    /// The selection mask snapshot a painting gesture takes at start (owner
    /// request 2026-11-21: an active selection confines every canvas-
    /// changing tool). `None` = no selection — the tool paints unclipped.
    pub(super) fn selection_clip(&self) -> Option<crate::selection::Mask> {
        self.selection
            .build_mask(self.canvas.width, self.canvas.height)
    }
}

#[cfg(test)]
mod tests;
