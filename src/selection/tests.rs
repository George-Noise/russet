//! Tests of the pure selection domain (owner request 2026-11-20), split
//! by topic (AGENTS.md "Tests" rule 7 — the file grew past the ~300-line
//! guard): [`common`] carries the region-builder helpers, [`regions`] the
//! test-pinned pixel semantics + the add/subtract algebra + the canvas
//! clipping, [`ants`] the boundary-loop tracing, [`pixel_ops`] the
//! extract/erase/restore/stamp/transfer helpers the copy/cut/paste/move
//! ops build on, [`flood`] the flood-fill core's contract, [`mode_wand`]
//! the Select-mode cycle and the wand region's pixel contract.
mod ants;
mod common;
mod flood;
mod mode_wand;
mod pixel_ops;
mod regions;
