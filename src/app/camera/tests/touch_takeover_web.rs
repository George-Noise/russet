//! The REAL eframe-web touch pipeline regressions (owner bug report
//! 2026-11-26, third pass: "nothing changed in my manual tests — a new
//! node is still created, the fill applies twice on a single finger's
//! touch"): the browser fires a tap's events STAGGERED — the REAL
//! `pointerdown` first (eframe-web's `install_pointerdown` handler runs
//! `runner.logic()` synchronously, so the press lands in a pass of its
//! own, BEFORE any Touch event exists), then the `touchstart` with its
//! EMULATED press (the web backend's first touch drives the pointer)
//! alongside the Touch events. The earlier takeover rounds tested the
//! single-pass shape (`touch_takeover.rs` — the native-winit pipeline),
//! which is why they stayed green while the phone kept failing: on the
//! real phone the first press paints in its OWN pass and the SECOND
//! (emulated) press re-fired stateless click tools — the double fill —
//! and the takeover's baseline (latched on the touch birth pass) came
//! one pass too late to cover the first press's node. These tests drive
//! the exact staggered stream through `draw_canvas`.
//!
//! Split by topic (AGENTS.md "Tests" rule 7 — the file grew past the
//! ~300-line guard): [`common`] carries the shared event shapers + the
//! one-frame pass runner, [`click_tools`] the stateless Fill/Wand taps,
//! [`freehand`] the lone-finger pencil/brush strokes,
//! [`gesture_takeover`] the two-finger no-nothing reverts, and
//! [`select_region`] / [`select_move`] the Select tool's region drags
//! and the move drag. Every line moved verbatim (the 2026-12-15 split
//! round), no behavior change.

use super::super::App;

mod click_tools;
mod common;
mod freehand;
mod gesture_takeover;
mod select_move;
mod select_region;
