//! The Text tool (owner request 2026-11-10): a click on the canvas anchors
//! a small input window ("Text"); the text is placed at that point and
//! committed through [`crate::text::rasterize_text`], so the committed
//! pixels match the on-canvas preview. Only the font size is configurable
//! for now. 2026-12-22 additions (owner requests in chat): the anchor
//! follows a HELD press (drag placement), and Enter under any of
//! Ctrl/Shift/Alt inserts a line break instead of committing. A child
//! module of `app`, so it can touch `App`'s private fields; `app.rs` stays
//! the orchestrator.

use eframe::egui::{self, Color32, Context, Event, Id, Key, PointerButton, Pos2, Rect};

use super::App;
use super::dialogs::dialog_button_row;

/// Pending text entry of the Text tool.
pub(super) struct TextEditState {
    /// Where the text box's top-left sits, in canvas coordinates.
    anchor: Pos2,
    /// The field is a multiline editor (owner request 2026-12-22): Enter
    /// under any of Ctrl/Shift/Alt inserts `\n` at the cursor; the commit
    /// rasterizes the whole buffer (rasterize_text breaks rows at the
    /// explicit `\n`).
    buffer: String,
    /// Color frozen when the anchor was placed: LMB → primary,
    /// RMB → secondary, like every other tool.
    color: Color32,
    /// Move the input window next to the anchor (and focus the field) on
    /// the next frame — set when the anchor (re)placed, and kept while a
    /// placement drag carries the anchor (the window follows).
    reposition: bool,
    /// A live placement drag (owner request 2026-12-22): the press that
    /// started on the canvas holds the anchor under the pointer until the
    /// release, not only on the press's own frame.
    placing: bool,
}

impl App {
    /// Pointer handling on the canvas while the Text tool is active: each
    /// press (re)places the anchor; while the press STAYS held the anchor
    /// follows the pointer (owner request 2026-12-22 — drag placement:
    /// a plain click still places at the click point, but a held press
    /// keeps moving the anchor, so the position can be chosen precisely).
    pub(super) fn handle_text_input(
        &mut self,
        ui: &egui::Ui,
        rect: Rect,
        response: &egui::Response,
        panning: bool,
    ) {
        if panning {
            return;
        }
        // The placement drag: while the press that started it stays held,
        // the anchor follows the pointer EVERY frame — regardless of hover
        // (the pointer may leave the canvas rect mid-drag and the Text
        // window may occlude it); the anchor clamps into the canvas so the
        // placement stays on-canvas. The release ends the gesture and the
        // anchor stays where the drag left it.
        let placing = self.text_edit.as_ref().is_some_and(|s| s.placing);
        if placing {
            let (cursor, down) = ui.input(|i| (i.pointer.latest_pos(), i.pointer.any_down()));
            if down {
                if let Some(cursor) = cursor {
                    let anchor = self.clamp_anchor(rect, cursor);
                    if let Some(state) = self.text_edit.as_mut() {
                        state.anchor = anchor;
                        state.reposition = true;
                    }
                }
            } else if let Some(state) = self.text_edit.as_mut() {
                state.placing = false;
            }
            return;
        }
        if !response.hovered() {
            return;
        }
        let (cursor, primary_pressed, secondary_pressed) = ui.input(|i| {
            (
                i.pointer.latest_pos(),
                i.pointer.button_pressed(PointerButton::Primary),
                i.pointer.button_pressed(PointerButton::Secondary),
            )
        });
        let button = if primary_pressed {
            Some(PointerButton::Primary)
        } else if secondary_pressed {
            Some(PointerButton::Secondary)
        } else {
            None
        };
        let Some((button, cursor)) = button.zip(cursor) else {
            return;
        };
        let anchor = self.clamp_anchor(rect, cursor);
        let color = if button == PointerButton::Primary {
            self.tools.primary
        } else {
            self.tools.secondary
        };
        match &mut self.text_edit {
            Some(state) => {
                state.anchor = anchor;
                state.color = color;
                state.reposition = true;
                state.placing = true;
            }
            None => {
                self.text_edit = Some(TextEditState {
                    anchor,
                    buffer: String::new(),
                    color,
                    reposition: true,
                    placing: true,
                });
            }
        }
    }

    /// A pointer position mapped into canvas coordinates and clamped into
    /// the canvas rect: the Text anchor never leaves the canvas (the
    /// click path already cannot — it requires hover — the drag path
    /// can).
    fn clamp_anchor(&self, rect: Rect, screen: Pos2) -> Pos2 {
        let p = self.canvas_pos(rect, screen);
        Pos2::new(
            p.x.clamp(0.0, self.canvas.width as f32),
            p.y.clamp(0.0, self.canvas.height as f32),
        )
    }

    /// The small "Text" input window (font size + a multiline text
    /// field). A bare Enter or "Place" commits; Esc, "Cancel" or the
    /// window's X discards. Enter under any of Ctrl/Shift/Alt breaks the
    /// line instead (owner request 2026-12-22).
    pub(super) fn text_tool_window(&mut self, ctx: &Context) {
        if self.text_edit.is_none() {
            return;
        }
        let mut commit = false;
        let mut cancel = false;
        let mut open = true;
        let window_id = egui::Id::unique("text_tool_window");
        let mut field_id: Option<Id> = None;
        egui::Window::new("Text")
            .id(window_id)
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .show(ctx, |ui| {
                let Some(state) = self.text_edit.as_mut() else {
                    return;
                };
                ui.horizontal(|ui| {
                    ui.label("Size");
                    ui.add(egui::Slider::new(&mut self.tools.font_size, 8.0..=200.0));
                });
                // The field is a multiline editor (owner request
                // 2026-12-22): the buffer may hold `\n`, and the widget
                // grows with the content (desired_rows is the MINIMUM).
                // `return_key(None)` makes the widget NEVER touch Enter —
                // the bare Enter's commit and the modified Enter's break
                // are both decided below from the key events' own
                // modifier states; the singleline default would make the
                // field surrender focus and a multiline default would
                // insert a break on the commit key too.
                let response = ui.add(
                    egui::TextEdit::multiline(&mut state.buffer)
                        .desired_rows(1)
                        .return_key(None)
                        .desired_width(240.0)
                        .hint_text("Type text…"),
                );
                if state.reposition {
                    response.request_focus();
                }
                field_id = Some(response.id);
                let (place_hit, cancel_hit) =
                    dialog_button_row(ui, "Place (Enter)", "Cancel (Esc)");
                commit = place_hit;
                cancel = cancel_hit;
                ui.weak("Click or drag on the canvas to move the text;");
                ui.weak("Enter places, Ctrl/Shift/Alt+Enter breaks the line, Esc cancels.");
            });

        // egui's Key events carry the modifier state of their own moment:
        // a bare Enter commits, Enter under any of Ctrl/Shift/Alt breaks
        // the line at the field's cursor (key repeats stack breaks).
        let (plan, escape) = ctx.input(|i| (plan_enter(&i.events), i.key_pressed(Key::Escape)));
        if plan.new_lines > 0
            && let Some(id) = field_id
        {
            self.insert_line_breaks(ctx, id, plan.new_lines);
        }
        if plan.commit || commit {
            self.commit_text();
        } else if cancel || escape || !open {
            self.text_edit = None;
        }

        // Move the window next to the anchor once per placed anchor. The
        // area state is rewritten directly (like §3.11 repositioning) since
        // `default_pos` only applies before the first stored position.
        let reposition = self.text_edit.as_ref().is_some_and(|s| s.reposition);
        if reposition {
            let (anchor, _color) = {
                let state = self.text_edit.as_ref().expect("checked above");
                (state.anchor, state.color)
            };
            let canvas_rect = self.canvas_rect(self.last_panel_rect);
            let anchor_screen = self.screen_pos(canvas_rect, anchor);
            super::placement::set_window_pos(
                ctx,
                window_id,
                anchor_screen + egui::vec2(24.0, 24.0),
            );
            if let Some(state) = self.text_edit.as_mut() {
                state.reposition = false;
            }
        }
    }

    /// Rasterizes the buffered text onto the ACTIVE layer (its post-commit
    /// buffer becomes the node's PNG snapshot), then closes the window.
    fn commit_text(&mut self) {
        let Some(state) = self.text_edit.take() else {
            return;
        };
        if state.buffer.trim().is_empty() {
            return;
        }
        // THE SIZE MODEL'S DRAW GATE (owner request 2026-12-16): the text
        // rasterizes into the active layer's OWN buffer — a layer
        // smaller/larger than the canvas fits FIRST (the visually neutral,
        // node-carrying lazy fit); the Text node lands on top of it.
        self.fit_active_layer_to_canvas();
        // The selection confines the text (owner request 2026-11-21): the
        // mask builds at COMMIT time — the selection may change while the
        // entry window stays open.
        let clip = self.selection_clip();
        let dirty = crate::text::rasterize_text(
            &self.ctx,
            self.layers.active_mut().pixmap_mut(),
            &state.buffer,
            state.anchor,
            self.tools.font_size,
            state.color,
            clip.as_ref(),
        );
        if let Some(dirty) = dirty {
            self.composite_dirty(dirty.x, dirty.y, dirty.w, dirty.h);
            self.sync_texture(dirty.x, dirty.y, dirty.w, dirty.h);
            self.dirty = true;
            // The no-op gesture rule (owner request 2026-12-05): the node
            // and its Tool Log row ride the WRITE — an anchor fully
            // outside the canvas, or every glyph pixel masked out by the
            // selection, commits nothing.
            self.record_active_action(crate::history_tree::ActionKind::Text, state.color, None);
            self.action_log.push("Text");
        }
    }

    /// Discards any pending text entry (canvas reset, tool switch…).
    pub(super) fn cancel_text_edit(&mut self) {
        self.text_edit = None;
    }

    /// Inserts `count` line breaks into the entry field's buffer at the
    /// field's CURRENT cursor (owner request 2026-12-22: Enter under any
    /// of Ctrl/Shift/Alt breaks the line instead of committing), advancing
    /// the stored cursor past the last break. With no stored cursor state
    /// (the field was never focused) the breaks append at the end.
    fn insert_line_breaks(&mut self, ctx: &Context, field_id: Id, count: usize) {
        let Some(state) = self.text_edit.as_mut() else {
            return;
        };
        let mut edit =
            egui::widgets::text_edit::TextEditState::load(ctx, field_id).unwrap_or_default();
        let mut cursor = edit.cursor.char_range().map_or_else(
            || egui::text::CCursor::new(state.buffer.chars().count()),
            |range| range.primary,
        );
        for _ in 0..count {
            let after = insert_line_break(&mut state.buffer, cursor.index.into());
            cursor = egui::text::CCursor::new(after);
        }
        edit.cursor
            .set_char_range(Some(egui::text::CCursorRange::one(cursor)));
        edit.store(ctx, field_id);
    }

    /// The on-canvas preview: an anchor marker plus the text rendered with
    /// the same engine that will rasterize it on commit.
    pub(super) fn draw_text_preview(&self, painter: &egui::Painter, canvas_rect: Rect) {
        let Some(state) = &self.text_edit else {
            return;
        };
        let ppp = self.ctx.pixels_per_point();
        let anchor_screen = self.screen_pos(canvas_rect, state.anchor);
        // Crosshair marker: dark ring under a white ring, visible on any
        // canvas color (same style as the brush cursor preview).
        painter.circle_stroke(
            anchor_screen,
            5.0,
            egui::Stroke::new(1.0, Color32::from_black_alpha(160)),
        );
        painter.circle_stroke(
            anchor_screen,
            4.0,
            egui::Stroke::new(1.0, Color32::from_white_alpha(220)),
        );
        if !state.buffer.is_empty() {
            let size = (self.tools.font_size * self.zoom / ppp).max(1.0);
            // The glyph preview clips to the selection's cached bounds like
            // the drag previews do (owner request 2026-11-21) — the anchor
            // marker above stays visible wherever it is (it is UI, not
            // paint).
            let painter = match self.selection.bounds() {
                Some(b) => {
                    let min = self.screen_pos(canvas_rect, Pos2::new(b.x as f32, b.y as f32));
                    let max = self.screen_pos(
                        canvas_rect,
                        Pos2::new((b.x + b.w as i64) as f32, (b.y + b.h as i64) as f32),
                    );
                    painter
                        .clone()
                        .with_clip_rect(painter.clip_rect().intersect(Rect::from_two_pos(min, max)))
                }
                None => painter.clone(),
            };
            painter.text(
                anchor_screen,
                egui::Align2::LEFT_TOP,
                &state.buffer,
                egui::FontId::proportional(size),
                state.color,
            );
        }
    }
}

/// The decision for the frame's Enter presses (owner request 2026-12-22):
/// `commit` — at least one BARE Enter arrived (none of Ctrl/Shift/Alt
/// held); `new_lines` — how many modified Enters arrived (each breaks the
/// line; holding the key stacks breaks via the repeats).
#[derive(Default)]
struct EnterPlan {
    commit: bool,
    new_lines: usize,
}

/// Classifies the frame's key events (egui's Key events carry the
/// modifier state of their own moment — no cross-frame tracking).
fn plan_enter(events: &[Event]) -> EnterPlan {
    let mut plan = EnterPlan::default();
    for event in events {
        let Event::Key {
            key: Key::Enter,
            pressed: true,
            modifiers,
            ..
        } = event
        else {
            continue;
        };
        if modifiers.ctrl || modifiers.shift || modifiers.alt {
            plan.new_lines += 1;
        } else {
            plan.commit = true;
        }
    }
    plan
}

/// Inserts ONE `\n` into `buffer` at the CHARACTER index `at_chars` (the
/// TextEdit cursor's `CCursor` counts characters, not bytes), returning
/// the new cursor position in characters (right after the break).
fn insert_line_break(buffer: &mut String, at_chars: usize) -> usize {
    let at_bytes = buffer
        .char_indices()
        .nth(at_chars)
        .map_or(buffer.len(), |(byte, _)| byte);
    buffer.insert(at_bytes, '\n');
    // The cursor moves right after the break. Counting the characters
    // BEFORE the break keeps the answer sane for a cursor that pointed
    // past the end (the break appended there; the cursor is the new last
    // position, not `at_chars + 1`).
    buffer[..at_bytes].chars().count() + 1
}

#[cfg(test)]
mod tests;
