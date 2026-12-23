//! The GLOBAL hotkeys (SPEC §3.9): the tool keys, F2's inline layer
//! rename, the GLOBAL Esc deselect, the clipboard combos (the plain
//! Ctrl+C/X/V keys plus the web backend's dedicated Copy/Cut/Paste
//! events), the clipboard-less Delete selection op, the GLOBAL Select
//! All (Ctrl+A), the bracket size nudges and the undo/redo pair — one
//! `consume_key` ladder with the ordering rules (the clipboard keys
//! before the plain tool keys, redo before undo). Pure code motion out of
//! the parent (the 2026-12-15 split round): every line moved verbatim, no
//! behavior change.

use eframe::egui::{self, Key, Modifiers};

use super::super::App;
use crate::tools::{MAX_STROKE_SIZE, Tool};

/// Which platform clipboard combo egui-winit delivered as a dedicated
/// event this frame ([`App::handle_hotkeys`] consumes it and runs the
/// matching selection op).
#[derive(Clone, Copy, PartialEq)]
enum ClipboardOp {
    Copy,
    Cut,
    Paste,
}

impl App {
    pub(in crate::app) fn handle_hotkeys(&mut self, ctx: &egui::Context) {
        // The startup prompt's keyboard lease (owner request 2026-12-21,
        // SPEC §3.15): while the "Edit last screenshot?" modal is open the
        // ladder stands down COMPLETELY — the modal owns Enter (Yes) and
        // Esc (No) (its consume runs in `dialogs::startup_prompt_dialog`),
        // and a stray tool key must not switch tools behind the question's
        // back even if the modal's button lost the focus (the
        // wants-keyboard gate alone would cover only the focused case).
        // The "Paste Image" question (owner request 2026-12-23) stands the
        // ladder down the same way: the oversized OS image's decision
        // (scale / full size / cancel) must not race a re-fired Ctrl+V or
        // a tool switch behind the dialog's back.
        if ctx.egui_wants_keyboard_input()
            || self.startup_prompt.is_some()
            || self.pending_paste_image.is_some()
        {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Num0)) {
            self.reset_zoom();
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::S)) {
            self.save_as();
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::S)) {
            self.save();
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::N)) {
            self.request_new();
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::O)) {
            self.request_open(ctx);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::P)) {
            self.tools.tool = Tool::Pencil;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::B)) {
            self.tools.tool = Tool::Brush;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::E)) {
            self.tools.tool = Tool::Eraser;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::I)) {
            self.tools.tool = Tool::Eyedropper;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::L)) {
            self.tools.tool = Tool::Line;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::U)) {
            self.tools.tool = Tool::Shape;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::T)) {
            self.tools.tool = Tool::Text;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F)) {
            self.tools.tool = Tool::Fill;
        }
        // F2 renames the ACTIVE layer (owner request 2026-12-14): the
        // inline editor opens in the Layers window's row — the same editor
        // the row's double-click starts, so the window must be open; a
        // live drag session or an editor already open keeps it out. While
        // the canvas-size pseudo-row holds the Layers window's selection
        // (owner request 2026-12-17) the key is a no-op: the row cannot
        // be renamed and the still-active layer is not the highlighted
        // one — an editor opening there would rename a row the user does
        // not see selected. The key is consumed unconditionally (no other
        // meaning anywhere — the redo-keys convention); a focused text
        // field never sees it (the wants-keyboard gate above).
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F2))
            && self.layers_window_open
            && !self.canvas_row_selected
            && self.layer_rename.is_none()
            && self.layer_drag.is_none()
        {
            let index = self.layers.active_layer();
            let name = self
                .layers
                .layer(index)
                .map(|layer| layer.name().to_string())
                .unwrap_or_default();
            self.layer_rename = Some((index, name));
        }
        // Esc (owner request 2026-11-23: "make the Esc button clear
        // the selection") — the GLOBAL deselect: the selection is
        // DOCUMENT state, not a Select-tool fixture, so any tool's Esc
        // drops it. The pending gestures keep their own Esc meanings — the
        // guards run BEFORE consume_key so the local consumers still see
        // their key: a select drag cancels via the Select handler, a
        // line/shape/text preview via preview.rs, the pending paste via
        // its own handler (paste_drag.rs — the piece's Esc discards it,
        // the selection stays), the Text input window
        // closes itself (and typing holds the keyboard, the early return
        // above). Consuming the key also keeps the Select tool's own
        // Esc branch from logging a second "Deselected".
        if !self.select_gesture.is_active()
            && matches!(self.preview, super::super::preview::PreviewState::None)
            && self.text_edit.is_none()
            && self.paste_drag.is_none()
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
            && !self.selection.is_empty()
        {
            self.selection.clear();
            self.action_log.push("Deselected");
        }
        // The selection ops (owner request 2026-11-20): Ctrl+C/X/V mirror
        // the Edit menu and the Select panel's buttons. The egui-winit
        // `clipboard_shortcuts` conversion is DISABLED (owner decision
        // 2026-11-20 — `NativeOptions::clipboard_shortcuts = false` in
        // main.rs), so on NATIVE the combos arrive as plain Key events and
        // `consume_key` sees them; egui-winit fills the Key event's `key`
        // field as logical-or-physical (issue #3653), so the combos still
        // match on non-Latin keyboard layouts. The DEDICATED
        // `Event::Copy`/`Cut`/`Paste` events are consumed TOO — the web
        // backend synthesizes them from the browser's own copy/cut/paste
        // DOM events (eframe `web/events.rs`, not flag-controlled); a
        // frame that already fired an op from a Key event does not repeat
        // it for the dedicated twin (a web keydown AND a copy event can
        // carry the same gesture). At most ONE op runs per frame. A no-op
        // when the selection or the clipboard is empty — never a
        // fall-through (the redo-keys convention). The keys run BEFORE
        // the plain tool keys: consume_key matches modifiers logically
        // (extra Ctrl is ignored), so Ctrl+V must be consumed first or
        // the plain `V` (Select) would also fire — the same ordering the
        // redo/undo pair uses below.
        let key_op = if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::C)) {
            Some(ClipboardOp::Copy)
        } else if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::X)) {
            Some(ClipboardOp::Cut)
        } else if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::V)) {
            Some(ClipboardOp::Paste)
        } else {
            None
        };
        let dedicated_op = ctx.input_mut(|i| {
            let mut op = None;
            i.events.retain(|event| match event {
                egui::Event::Copy => {
                    op = Some(ClipboardOp::Copy);
                    false
                }
                egui::Event::Cut => {
                    op = Some(ClipboardOp::Cut);
                    false
                }
                egui::Event::Paste(_) => {
                    op = Some(ClipboardOp::Paste);
                    false
                }
                _ => true,
            });
            op
        });
        // Paste SEEDS the floating pending (owner request 2026-12-22,
        // §3.13): the piece floats until the user places it — a drag's
        // release, any canvas press or Enter commits, Esc discards. A
        // re-paste restarts the pending at the seed position.
        match key_op.or(dedicated_op) {
            Some(ClipboardOp::Copy) => self.copy_selection(),
            Some(ClipboardOp::Cut) => self.cut_selection(),
            Some(ClipboardOp::Paste) => self.paste_clipboard(),
            None => {}
        }
        // Delete (owner request 2026-12-21, §3.13): the selection op
        // WITHOUT the clipboard — the selected pixels erased exactly like
        // a cut, but nothing is saved anywhere (the in-app clipboard keeps
        // whatever it held). GLOBAL like the clipboard combos — the
        // selection is document state, any tool's Delete runs it; the no-op
        // with an empty selection lives inside the op (the clipboard-ops
        // convention). A focused text field never sees the key (the
        // wants-keyboard gate above) — the Text tool keeps its own
        // delete-a-character semantics.
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Delete)) {
            self.delete_selection();
        }
        // Ctrl+A (owner request 2026-11-24: "Ctrl+A needs to select
        // everything on the current layer") — the GLOBAL Select All: one Rect
        // region covering the whole canvas replaces the selection (the
        // layers are always canvas-sized, so the full rect IS everything
        // on the current layer — [`App::select_all`]). Like the side
        // buttons, it stands down while a canvas gesture is pending —
        // replacing the selection a MoveDrag is carrying would corrupt
        // its commit (the commit translates the selection it finds).
        // The key is consumed only when the action runs (the undo-key
        // convention); no plain-key consumer exists for `A`, so an
        // unconsumed press under a gesture falls through to nothing.
        if !self.canvas_gesture_active()
            && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::A))
        {
            self.select_all();
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::V)) {
            self.tools.tool = Tool::Select;
        }
        // The bracket keys step the size by one — the ceiling is the entry
        // box's sanity bound ([`MAX_STROKE_SIZE`]), NOT the slider's 100: a
        // manually entered 200 must survive a nudge (owner bug report
        // 2026-11-20 — the old slider-era clamp snapped it back to 100).
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::OpenBracket)) {
            self.tools.size = (self.tools.size - 1.0).clamp(1.0, MAX_STROKE_SIZE);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::CloseBracket)) {
            self.tools.size = (self.tools.size + 1.0).clamp(1.0, MAX_STROKE_SIZE);
        }
        // egui's consume_key matches modifiers logically (extra Shift is
        // ignored), so Ctrl+Shift+Z also matches the plain Ctrl+Z binding:
        // redo must be tested and consumed BEFORE undo. The redo keys are
        // consumed unconditionally, so an exhausted redo stack is a no-op
        // instead of falling through to undo.
        let redo_pressed = ctx.input_mut(|i| {
            let shift_z = i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
            let y = i.consume_key(Modifiers::COMMAND, Key::Y);
            shift_z || y
        });
        if redo_pressed && self.can_redo_now() {
            self.redo();
        }
        if self.can_undo_now() && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Z)) {
            self.undo();
        }
    }
}
