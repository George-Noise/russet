//! Tests of the Layers-window rework (owner request 2026-12-11), split by
//! topic (AGENTS.md "Tests" rule 7 — the file grew past ~300 lines on its
//! first pass): [`common`] carries the shared headless-pass helpers,
//! [`fit`] the letterbox fit math, [`thumb`] the premultiplied thumbnail
//! resample + the texture keying + the checker tones, [`miniature`] the
//! thumbnail's corner cutters, [`layout`] the uniform row pitch and the
//! pointer-row mapping, [`drag`] the left-drag reorder session (the
//! insertion-line pair + the drag cursors), [`scroll`] the drag's edge
//! autoscroll, [`row_interactions`] the click/double-click/context-menu
//! row semantics, [`toolbar`] the bottom-toolbar requests, [`resize`] the
//! window's height resize, [`canvas_row`] the canvas-size pseudo-row's
//! geometry + label, [`canvas_row_menu`] its interaction semantics,
//! [`canvas_row_selection`] the click-selection's follow-through (the
//! main tree window's subject, the undo/redo target),
//! [`canvas_row_drawable_fill`] the selection's SECONDARY highlight (the
//! still-drawable active row's dimmed fill), [`opacity`] the row's
//! transparency slider (owner request 2026-12-18: the geometry, the
//! value edit, the no-side-effect rule and the hover tooltip) and
//! [`archive`] the ARCHIVE view (owner request 2026-12-28: the merge
//! request's follow-through, the view flip, the multi-selection and the
//! Restore/Delete requests).

mod archive;
mod canvas_row;
mod canvas_row_drawable_fill;
mod canvas_row_menu;
mod canvas_row_selection;
mod common;
mod drag;
mod fit;
mod layout;
mod miniature;
mod opacity;
mod resize;
mod row_interactions;
mod scroll;
mod thumb;
mod toolbar;
