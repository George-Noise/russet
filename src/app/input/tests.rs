//! Tests of the input layer (owner request 2026-11-20 — the input
//! extraction, then the key-op and stroke rules that ride it), split by
//! topic (AGENTS.md "Tests" rule 7 — the file grew past the ~300-line
//! guard): [`common`] carries the shared app/alpha helpers, [`key_events`]
//! the event-stream extraction + the platform clipboard combos + the
//! key-op dispatch, [`stroke_clipping`] the strokes confined to the
//! selection, [`fill_clipping`] the fill/flood vs selection rules,
//! [`select_all`] the Ctrl+A family, [`node_recording`] the off-canvas /
//! out-of-selection no-node rules, [`f2_rename`] the F2 rename hotkey.

mod common;
mod f2_rename;
mod fill_clipping;
mod key_events;
mod node_recording;
mod select_all;
mod stroke_clipping;
