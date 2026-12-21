//! Unit tests of the Shape-tool gesture wells and the Line tool's
//! editing, split by topic (AGENTS.md "Tests" rule 7 — the file grew past
//! the ~300-line guard): [`wells`] the right-button inverted-wells rule +
//! the Fill/Outline gating (owner requests 2026-11-15/2026-11-20),
//! [`colors`] the recorded-color mapping (a two-color gesture carries BOTH
//! colors on its history node, owner request 2026-11-16), [`shift`] the
//! Shift-proportional drag rule (Paint.NET style, owner request
//! 2026-11-16), [`diameter`] the TESTING Shift diameter-circle rule for
//! the Ellipse kind (owner request 2026-11-21), [`clipped`] the
//! selection-clipped commits (the drag snapshots the selection mask, the
//! commit transfers only masked pixels — owner request 2026-11-21),
//! [`line_edit`] the vertex/handle grab and the cap snapshot (owner
//! request 2026-12-05), [`wet`] the wet-display preview (the committed
//! bytes at any layer opacity — the F27 payment, owner bug report
//! 2026-12-21; supersedes the 2026-12-18 tint).
mod clipped;
mod colors;
mod diameter;
mod line_edit;
mod shift;
mod wells;
mod wet;
