//! Tests of the "Save Image" dialog (SPEC §3.7), split by topic (AGENTS.md
//! "Tests" rule 7 — the file grew past ~300 lines when the 2026-12-28
//! grayed-knob row landed): [`names`] covers the pure name/caption
//! helpers, [`rows`] renders the REAL dialog and asserts the per-format
//! rows, their order and the disabled knob row.

mod names;
mod rows;
