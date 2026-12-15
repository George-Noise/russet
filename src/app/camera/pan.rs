//! The pan half of the viewport (SPEC §3.4): the middle-button and
//! Space+LMB drag pan, the W/A/S/D continuous key pan with its
//! accelerator combo latch ([`PanKeyLatch`]), the normalized WASD
//! direction and the accelerator-suppression rule. Pure code motion out
//! of the parent (the 2026-12-15 split round): every line moved
//! verbatim, no behavior change.

use eframe::egui::{self, Key, PointerButton, Vec2};

use super::super::{App, KEY_PAN_SPEED};

impl App {
    pub(in crate::app) fn handle_pan(&mut self, ui: &egui::Ui, response: &egui::Response) -> bool {
        let space = ui.input(|i| i.key_down(Key::Space));
        let drag_panning = response.dragged_by(PointerButton::Middle)
            || (space && !self.is_stroking && response.dragged_by(PointerButton::Primary));
        let key_panning = self.handle_key_pan(ui);
        if drag_panning {
            // The content follows the pointer (SPEC §3.4's mouse pan). This
            // line was LOST in the 2026-11-13 app.rs split (e8eb5d1) — the
            // detection, the Grabbing cursor and the stroke suppression
            // survived, but the view never moved; restored 2026-11-25 with
            // a regression test (camera/tests/touch_gesture.rs). Same sign
            // convention as the touch pan below: the canvas moves WITH the
            // drag.
            self.pan += response.drag_delta();
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        }
        drag_panning || key_panning
    }

    /// W/A/S/D pan the viewport continuously (§3.4). `egui::Key` letter
    /// variants are PHYSICAL keys — egui-winit maps them from winit's
    /// `PhysicalKey` — so the bindings are keyboard-layout independent: on
    /// the Russian typewriter layout the same physical keys work, and so on for every
    /// other layout. While a pan key is held, no stroke starts (the caller
    /// treats this as panning, same as Space+LMB).
    pub(super) fn handle_key_pan(&mut self, ui: &egui::Ui) -> bool {
        // The combo latch rides the RAW events (`i.raw.events`), which
        // nothing consumes: the hotkeys' `consume_key` clears only
        // `i.events` (egui 0.37 `count_and_consume_key`), so the Ctrl+A /
        // Ctrl+S press that already fired a combo still reaches this scan
        // with its modifiers intact. The update runs BEFORE the keyboard
        // gate so release events are never missed while a text field holds
        // the focus.
        ui.input(|i| self.pan_key_latch.update(&i.raw.events));
        // Same gate as the hotkeys: keys must not pan while focus is in a
        // dialog input field.
        if ui.ctx().egui_wants_keyboard_input() {
            return false;
        }
        let latch = self.pan_key_latch;
        let (dir, suppressed) = ui.input(|i| {
            (
                key_pan_dir(
                    i.key_down(Key::W) && !latch.blocks(Key::W),
                    i.key_down(Key::A) && !latch.blocks(Key::A),
                    i.key_down(Key::S) && !latch.blocks(Key::S),
                    i.key_down(Key::D) && !latch.blocks(Key::D),
                ),
                pan_suppressed_by_modifiers(i.modifiers),
            )
        });
        if suppressed || dir == Vec2::ZERO {
            return false;
        }
        self.pan += dir * (KEY_PAN_SPEED * ui.input(|i| i.stable_dt.min(0.1)));
        // Repaint even without OS key-repeat events, so a held key pans
        // smoothly every frame.
        ui.ctx().request_repaint();
        true
    }
}

/// W/A/S/D pan direction, normalized (a free function so the convention is
/// unit-testable without an egui context). "Camera" convention, matching
/// the wheel: W/S/A/D move the VIEWPORT up/down/left/right — the canvas
/// content moves the opposite way on screen. Signs follow `pan`'s
/// definition in `canvas_rect`: growing `pan.y` draws the canvas lower,
/// which is the view moving up (same as a wheel-up scroll).
pub(super) fn key_pan_dir(w: bool, a: bool, s: bool, d: bool) -> Vec2 {
    let mut dir = Vec2::ZERO;
    if w {
        dir.y += 1.0;
    }
    if s {
        dir.y -= 1.0;
    }
    if a {
        dir.x += 1.0;
    }
    if d {
        dir.x -= 1.0;
    }
    // `normalized` is the safe variant in emath 0.37 (zero in → zero out).
    dir.normalized()
}

/// An ACCELERATOR modifier (Ctrl/⌘/Alt) suppresses the W/A/S/D pan (owner
/// bug report 2026-11-20: Ctrl+S and Ctrl+Shift+S also panned, because the
/// pan reads the PRESSED state — `i.key_down` — and the save's
/// `consume_key` does not lift the key back up; with Ctrl held the keys
/// belong to the hotkey layer). Shift stays allowed: it is no
/// accelerator, and Shift+pan is harmless (the region-edit modifiers
/// apply to pointer drags only).
pub(super) fn pan_suppressed_by_modifiers(m: egui::Modifiers) -> bool {
    m.ctrl || m.command || m.mac_cmd || m.alt
}

/// The W/A/S/D combo latch (owner bug report 2026-11-24: Ctrl+S with Ctrl
/// RELEASED first — S still held — panned down, and Ctrl+A ditto for A;
/// the owner asked for a ≥100 ms debounce so the combo's tail cannot move
/// the view). A letter whose PRESS event arrives while an accelerator is
/// held belongs to the hotkey layer: it pans NOTHING for that physical
/// press, even after the modifier lifts — the suppression lives until the
/// letter's own release event, which is strictly longer than any debounce
/// window the hold can outlive. A release (or a press with no accelerator,
/// i.e. a fresh deliberate pan) never latches. State is four flags, one
/// per pan letter; `App` carries it next to `pan`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::app) struct PanKeyLatch {
    w: bool,
    a: bool,
    s: bool,
    d: bool,
}

impl PanKeyLatch {
    /// Does this latched letter hold its key's pan contribution back?
    /// Keys outside the pan set are never blocked.
    pub(super) fn blocks(self, key: Key) -> bool {
        match key {
            Key::W => self.w,
            Key::A => self.a,
            Key::S => self.s,
            Key::D => self.d,
            _ => false,
        }
    }

    /// Consumes ONE frame's raw events in delivery order: a pan-letter
    /// press under an accelerator latches the letter, the letter's release
    /// clears it. Every `Event::Key` carries the modifier state of its own
    /// moment (egui-winit stamps it), so no cross-frame modifier tracking
    /// is needed. Repeats change nothing: the latch rides the physical
    /// press, a repeat under the still-held accelerator re-sets an already
    /// set flag, and a repeat after the modifier lifted carries no
    /// accelerator, so it cannot set or clear anything.
    pub(super) fn update(&mut self, events: &[egui::Event]) {
        for event in events {
            let egui::Event::Key {
                key,
                pressed,
                modifiers,
                ..
            } = event
            else {
                continue;
            };
            match key {
                Key::W | Key::A | Key::S | Key::D => {
                    if *pressed {
                        if pan_suppressed_by_modifiers(*modifiers) {
                            self.set(*key);
                        }
                    } else {
                        self.clear(*key);
                    }
                }
                _ => {}
            }
        }
    }

    fn set(&mut self, key: Key) {
        match key {
            Key::W => self.w = true,
            Key::A => self.a = true,
            Key::S => self.s = true,
            Key::D => self.d = true,
            _ => {}
        }
    }

    fn clear(&mut self, key: Key) {
        match key {
            Key::W => self.w = false,
            Key::A => self.a = false,
            Key::S => self.s = false,
            Key::D => self.d = false,
            _ => {}
        }
    }
}
