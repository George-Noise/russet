//! Tests of the Layers-window rework (owner request 2026-12-11), split by
//! topic (AGENTS.md "Tests" rule 7 — the file grew past ~300 lines on its
//! first pass): [`common`] carries the shared headless-pass helpers,
//! [`fit`] the letterbox fit math, [`thumb`] the premultiplied thumbnail
//! resample + the texture keying + the checker tones, [`layout`] the
//! uniform row pitch and the pointer-row mapping, [`drag`] the left-drag
//! reorder session, [`row_interactions`] the click/double-click/context-
//! menu row semantics, [`toolbar`] the bottom-toolbar requests.

mod common;
mod drag;
mod fit;
mod layout;
mod row_interactions;
mod thumb;
mod toolbar;
