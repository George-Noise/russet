//! Raw input handling of the canvas: the global hotkeys (SPEC §3.9), the
//! freehand stroke gestures (pencil / brush / eraser — press, drag,
//! release, with the Space-pan guard), the Eyedropper picking, and the
//! smoothed-piece painting that feeds the freehand tools (owner request
//! 2026-11-19: every coalesced `Event::PointerMoved` of the frame feeds
//! the `tools::smooth` window — fast strokes are smooth, the pencil stays
//! a 1 px Bresenham line).
//!
//! GLOBAL keys owned here: the GLOBAL Esc deselect — a DOCUMENT-state
//! deselect, not a Select-tool fixture, so any tool's Esc drops it; the
//! guards skip the key while a select gesture / preview / Text entry is
//! pending, so every local consumer keeps its Esc meanings. The GLOBAL
//! Select All (Ctrl+A): the full-canvas Rect replace through
//! [`App::select_all`], guarded by the shared `canvas_gesture_active`.
//! The FILL tool's flood click uses the wand's `flood_pixels` core with
//! the primary/secondary well policy and the selection clip: one click =
//! one `ActionKind::Fill` node, but ONLY when the flood wrote something
//! (a zero written-bbox returns early with no node), and the click itself
//! is GATED by the selection — a click outside an active selection never
//! fires (`fill_click_inside_selection`).
//!
//! THE NO-OP GESTURE RULE (owner request 2026-12-05, generalized from
//! the fill's guard): a gesture that writes NO pixel of the active layer
//! records no history node and no Tool Log row — a stray press outside
//! the canvas, a stroke or drag fully outside the canvas or fully
//! outside the selection. The paint primitives report their writes
//! honestly (`None` on a no-write rasterization) and the commits gate
//! the node on them ([`Self::commit_stroke_gesture`] via the
//! `stroke_painted` flag; the preview commits in [`super::preview`];
//! the Text commit in [`super::text_tool`]; the zero-offset move release
//! in [`super::selection`]).
//!
//! Tool-bound gestures (Line/Curve/Shape/Text) live in [`super::preview`]
//! and [`super::text_tool`]; the per-frame dispatch happens in the
//! orchestrator's `draw_canvas` ([`super`]). Split off `app.rs` by the
//! owner request 2026-11-13.

use eframe::egui::{self, Color32, Key, Modifiers, PointerButton, Pos2, Rect};
use tiny_skia::PremultipliedColorU8;

use super::App;
use crate::history_tree::ActionKind;
use crate::tools::{
    MAX_STROKE_SIZE, PencilTrail, SmoothPiece, SmoothStroke, StrokeWet, Tool, draw_segment,
    pencil_pixel, pick_color, rasterize_smooth_pieces,
};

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
    pub(super) fn handle_hotkeys(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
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
        // live drag session or an editor already open keeps it out. The
        // key is consumed unconditionally (no other meaning anywhere —
        // the redo-keys convention); a focused text field never sees it
        // (the wants-keyboard gate above).
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F2))
            && self.layers_window_open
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
        // line/shape/text preview via preview.rs, the Text input window
        // closes itself (and typing holds the keyboard, the early return
        // above). Consuming the key also keeps the Select tool's own
        // Esc branch from logging a second "Deselected".
        if !self.select_gesture.is_active()
            && matches!(self.preview, super::preview::PreviewState::None)
            && self.text_edit.is_none()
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
        match key_op.or(dedicated_op) {
            Some(ClipboardOp::Copy) => self.copy_selection(),
            Some(ClipboardOp::Cut) => self.cut_selection(),
            Some(ClipboardOp::Paste) => self.paste_clipboard(),
            None => {}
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
        if redo_pressed && self.layers.can_redo() {
            self.redo();
        }
        if self.layers.can_undo() && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Z)) {
            self.undo();
        }
    }

    fn stroke_color(&self) -> Color32 {
        match self.tools.tool {
            Tool::Eraser => Color32::WHITE,
            Tool::Pencil | Tool::Brush => {
                if self.stroke_button == Some(PointerButton::Secondary) {
                    self.tools.secondary
                } else {
                    self.tools.primary
                }
            }
            // Unreachable in practice: the Line/Shape/Text tools freeze
            // their color when the gesture starts (see preview.rs /
            // text_tool.rs); the Eyedropper never paints; Select never
            // strokes; the Fill commits in one click (its own handler).
            Tool::Eyedropper
            | Tool::Line
            | Tool::Shape
            | Tool::Text
            | Tool::Select
            | Tool::Fill => {
                if self.stroke_button == Some(PointerButton::Secondary) {
                    self.tools.secondary
                } else {
                    self.tools.primary
                }
            }
        }
    }

    /// Eyedropper: pressing on the canvas samples the pixel under the
    /// pointer into the primary (LMB) or secondary (RMB) well, and holding
    /// the button down keeps sampling while dragging (Paint.NET-style).
    /// Never touches the canvas or the history.
    pub(super) fn handle_pick(
        &mut self,
        ui: &egui::Ui,
        rect: Rect,
        response: &egui::Response,
        panning: bool,
    ) {
        if panning {
            return;
        }
        let (cursor, primary_down, secondary_down, primary_pressed, secondary_pressed) =
            ui.input(|i| {
                (
                    i.pointer.latest_pos(),
                    i.pointer.button_down(PointerButton::Primary),
                    i.pointer.button_down(PointerButton::Secondary),
                    i.pointer.button_pressed(PointerButton::Primary),
                    i.pointer.button_pressed(PointerButton::Secondary),
                )
            });
        let start = (primary_pressed || secondary_pressed) && response.hovered();
        let drag_continue = response.dragged();
        if !start && !drag_continue {
            return;
        }
        let Some(cursor) = cursor else {
            return;
        };
        if !rect.contains(cursor) {
            return;
        }
        let pos = self.canvas_pos(rect, cursor);
        let x = pos.x.floor() as i32;
        let y = pos.y.floor() as i32;
        if x < 0 || y < 0 || x >= self.canvas.width as i32 || y >= self.canvas.height as i32 {
            return;
        }
        let Some(color) = pick_color(self.canvas.pixmap(), x as u32, y as u32) else {
            return;
        };
        if primary_down {
            self.tools.primary = color;
        } else if secondary_down {
            self.tools.secondary = color;
        }
    }

    /// The fill click's gate: `false` when an active selection does NOT
    /// contain the seed pixel — the click then floods nothing (owner
    /// request 2026-11-23: "if even one pixel is selected the fill
    /// must only fire inside the selection"). No selection = the
    /// fill fires anywhere.
    pub(super) fn fill_click_inside_selection(
        clip: Option<&crate::selection::Mask>,
        seed: (i64, i64),
    ) -> bool {
        clip.is_none_or(|mask| mask.get(seed.0, seed.1))
    }

    /// The Fill tool (owner request 2026-11-23: "the fill can be made with the
    /// same method as the magic wand's selection — the methods are very
    /// similar"): a click floods the clicked color band on the ACTIVE LAYER
    /// through [`crate::selection::flood_pixels`] — the wand's exact core —
    /// and paints the reached pixels with the frozen color: primary (LMB) or
    /// secondary (RMB), the same well policy the freehand strokes follow.
    /// The color bands are sampled on the layer itself (not the composite —
    /// the layer is what the fill paints), an active selection confines the
    /// click itself (outside it the click floods NOTHING), the masked-out
    /// pixels inside are skipped (the stroke-clip snapshot convention), and
    /// one click = one [`ActionKind::Fill`] node with the post-fill snapshot
    /// — unless NOTHING was written (a click outside an active selection, or
    /// a flood entirely masked out: neither changes a pixel, so neither
    /// records a node — owner bug report 2026-11-23, the cut-hole crash).
    pub(super) fn handle_fill_input(
        &mut self,
        ui: &egui::Ui,
        rect: Rect,
        response: &egui::Response,
        panning: bool,
    ) {
        if panning {
            return;
        }
        let (cursor, primary_pressed, secondary_pressed) = ui.input(|i| {
            (
                i.pointer.latest_pos(),
                i.pointer.button_pressed(PointerButton::Primary),
                i.pointer.button_pressed(PointerButton::Secondary),
            )
        });
        if !(primary_pressed || secondary_pressed) || !response.hovered() {
            return;
        }
        let Some(cursor) = cursor else {
            return;
        };
        if !rect.contains(cursor) {
            return;
        }
        let pos = self.canvas_pos(rect, cursor);
        let seed = (pos.x.floor() as i64, pos.y.floor() as i64);
        // The selection confines the CLICK itself: with an active
        // selection a fill click outside it floods NOTHING (no pixels, no
        // history node) — the mis-click that used to flood the whole
        // background outside the mask cannot even start (owner request
        // 2026-11-23; it is also the root of the cut-hole crash the zero
        // written-bbox guard already stops one layer deeper).
        let clip = self.selection_clip();
        if !Self::fill_click_inside_selection(clip.as_ref(), seed) {
            return;
        }
        // The color freezes at the click (one gesture = one color, the
        // stroke convention).
        let color = if secondary_pressed {
            self.tools.secondary
        } else {
            self.tools.primary
        };
        // The flood READS the layer (the borrow ends with the block); the
        // WRITE happens after, on the owned pixel set. The tolerance is the
        // panel's percent slider converted per channel (owner request
        // 2026-11-23: the threshold knob drives both flood tools).
        let tolerance = crate::selection::tolerance_from_percent(self.tools.flood_tolerance_pct);
        let spans = {
            let pm = self.layers.active().pixmap();
            let (width, height) = (pm.width(), pm.height());
            crate::selection::flood_spans(width, height, seed, tolerance, |px, py| {
                pm.pixel(px as u32, py as u32)
                    .map(crate::tools::sample_bytes_of)
            })
        };
        if spans.is_empty() {
            return;
        }
        let bounds = self.paint_flood_spans(&spans, color, clip.as_ref());
        if bounds.2 == 0 || bounds.3 == 0 {
            // Every flooded pixel was masked out by the selection: nothing
            // changed, so no composite, no history node (the crash guard —
            // owner bug report 2026-11-23).
            return;
        }
        let (x, y) = (bounds.0.max(0) as u32, bounds.1.max(0) as u32);
        let (w, h) = (bounds.2 as u32, bounds.3 as u32);
        self.composite_dirty(x, y, w, h);
        self.sync_texture(x, y, w, h);
        self.dirty = true;
        // One click = one node with the post-fill canvas (the stroke
        // release's shape).
        self.record_active_action(ActionKind::Fill, color, None);
        self.action_log.push("Fill");
        ui.ctx().request_repaint();
    }

    /// Writes the flooded SPANS: an src-over stamp of `color` per pixel,
    /// skipping the ones an active selection masks out. Returns the written
    /// bbox `(x, y, w, h)` for the dirty-region sync — `(0, 0, 0, 0)` when
    /// NOT A SINGLE pixel was written (owner bug report 2026-11-23: a fill
    /// click whose flood lies entirely outside the active selection — easy
    /// after a cut, because the transparent hole displays white, the same
    /// as the background — used to run the bbox arithmetic
    /// `i64::MIN - i64::MAX` into an overflow panic that killed the app;
    /// the caller treats the zero bbox as "nothing painted").
    ///
    /// The span form (the 2026-11-23 flood rewrite): the runs come
    /// in-canvas by construction (the core clamps to the grid), so there
    /// are no per-pixel bounds checks — the loop indexes the span's row
    /// slice directly; only the row index is defensively re-checked. The
    /// bbox is still updated per WRITTEN pixel (a selection may cut a
    /// span's ends off), the blend is the same src-over mix — a translucent
    /// fill composites, an opaque one replaces — and the transparent-hole
    /// case (a fill color over alpha-0 pixels) runs the identical math.
    fn paint_flood_spans(
        &mut self,
        spans: &[crate::selection::FloodSpan],
        color: Color32,
        clip: Option<&crate::selection::Mask>,
    ) -> (i64, i64, i64, i64) {
        let (mut min_x, mut min_y) = (i64::MAX, i64::MAX);
        let (mut max_x, mut max_y) = (i64::MIN, i64::MIN);
        let (r, g, b, a) = (color.r(), color.g(), color.b(), color.a());
        // egui's Color32 stores PREMULTIPLIED bytes (from_rgba_unmultiplied
        // premultiplies at construction), and the pixmap buffer is
        // premultiplied too — so the blend already runs in premultiplied
        // space: `out = src + dst × (1 - src_a)`. The channels can never
        // exceed the alpha (they are premultiplied BY CONSTRUCTION), so
        // `from_rgba` below accepts every real color.
        let pm = self.layers.active_mut().pixmap_mut();
        let (stride, height) = (pm.width() as usize, pm.height() as i64);
        let dst = pm.pixels_mut();
        // src-over of a pixel of `color`: the premultiplied source is added
        // to the destination scaled by the source's inverse alpha (the same
        // blend the layer composite runs — a translucent fill composites,
        // an opaque one replaces).
        let ia = 255 - a as u32;
        let mix = |s: u32, d: u8| (s + (d as u32 * ia + 127) / 255) as u8;
        for span in spans {
            debug_assert!(
                span.x0 >= 0 && span.x1 < stride as i64,
                "the flood core clamps spans to the grid"
            );
            if span.y < 0 || span.y >= height {
                continue;
            }
            let row = &mut dst[span.y as usize * stride..];
            for x in span.x0..=span.x1 {
                if let Some(mask) = clip
                    && !mask.get(x, span.y)
                {
                    continue;
                }
                let d = row[x as usize];
                let out = PremultipliedColorU8::from_rgba(
                    mix(r as u32, d.red()),
                    mix(g as u32, d.green()),
                    mix(b as u32, d.blue()),
                    mix(a as u32, d.alpha()),
                )
                .unwrap_or(d);
                row[x as usize] = out;
                min_x = min_x.min(x);
                min_y = min_y.min(span.y);
                max_x = max_x.max(x + 1);
                max_y = max_y.max(span.y + 1);
            }
        }
        if max_x == i64::MIN {
            return (0, 0, 0, 0);
        }
        (
            min_x,
            min_y,
            max_x.saturating_sub(min_x),
            max_y.saturating_sub(min_y),
        )
    }

    fn paint_segment(&mut self, from: Pos2, to: Pos2) {
        let color = self.stroke_color();
        let tool = self.stroke_tool.unwrap_or(self.tools.tool);
        let size = self.tools.size;
        // Brush/eraser paint through the gesture's wet layer (owner bug
        // fix 2026-11-23): the press dot lands in the scratch at full
        // alpha, so a translucent color cannot double-blend under the
        // first frame's start cap. The pencil keeps the direct path — its
        // trail dedupes the dot's pixel instead.
        if matches!(tool, Tool::Brush | Tool::Eraser) {
            self.paint_wet_segment(from, to, color, tool, size);
            return;
        }
        // The gesture paints the ACTIVE layer's buffer; the display buffer
        // is re-blended for the same dirty region right after.
        let dirty = draw_segment(
            self.layers.active_mut().pixmap_mut(),
            tool,
            size,
            color,
            from,
            to,
            self.stroke_clip.as_ref(),
        );
        if let Some(dirty) = dirty {
            self.stroke_painted = true;
            self.composite_dirty(dirty.x, dirty.y, dirty.w, dirty.h);
            self.sync_texture(dirty.x, dirty.y, dirty.w, dirty.h);
            self.dirty = true;
        }
    }

    /// The press dot of a wet (brush/eraser) gesture: starts the wet layer
    /// over the active layer's CURRENT pixels (the base every recomposite
    /// blends against) and marks the dot's coverage in the scratch with
    /// the brush geometry (the scratch is coverage-only — the eraser's
    /// destination-out must not carve its own footprint out of it), then
    /// recomposites the dot's region once.
    fn paint_wet_segment(&mut self, from: Pos2, to: Pos2, color: Color32, tool: Tool, size: f32) {
        let erase = matches!(tool, Tool::Eraser);
        if self.stroke_wet.is_none()
            && let Some(wet) = StrokeWet::start(self.layers.active().pixmap())
        {
            self.stroke_wet = Some(wet);
        }
        let Some(mut wet) = self.stroke_wet.take() else {
            return;
        };
        let dirty = draw_segment(
            wet.scratch_mut(),
            Tool::Brush,
            size,
            full_alpha(color),
            from,
            to,
            None,
        );
        self.composite_wet_region(&mut wet, dirty, color, erase);
        self.stroke_wet = Some(wet);
    }

    /// Recomposites the wet layer's `dirty` region onto the active layer
    /// and syncs the display buffer + texture for it (the wet path's tail
    /// shared by the press dot and the frame pieces).
    fn composite_wet_region(
        &mut self,
        wet: &mut StrokeWet,
        dirty: Option<crate::tools::DirtyRect>,
        color: Color32,
        erase: bool,
    ) {
        let Some(dirty) = dirty else {
            return;
        };
        let region = {
            let layer = self.layers.active_mut().pixmap_mut();
            wet.composite_region(layer, dirty, color, erase, self.stroke_clip.as_ref())
        };
        if let Some(region) = region {
            self.stroke_painted = true;
            self.composite_dirty(region.x, region.y, region.w, region.h);
            self.sync_texture(region.x, region.y, region.w, region.h);
            self.dirty = true;
        }
    }

    /// Rasterizes one frame's smoothed pieces into the ACTIVE layer's
    /// buffer in one batch (one dirty-rect composite + texture sync for
    /// the whole frame, however many pointer events it carried) and
    /// paints with the color captured at stroke START — the gesture's
    /// single history-node color. Brush/eraser route through the gesture's
    /// wet layer instead (owner bug fix 2026-11-23 — see
    /// [`Self::paint_wet_pieces`]); a mid-gesture tool switch re-rasterizes
    /// nothing (the tool is frozen at stroke start). `pin` is the release
    /// hook (see [`tools::smooth::rasterize_smooth_pieces`]).
    fn paint_smooth_pieces(&mut self, pieces: &[SmoothPiece], pin: Option<Pos2>) {
        let Some(color) = self.stroke_paint else {
            return;
        };
        let tool = self.stroke_tool.unwrap_or(self.tools.tool);
        let size = self.tools.size;
        if matches!(tool, Tool::Brush | Tool::Eraser) {
            self.paint_wet_pieces(pieces, pin, color, tool, size);
            return;
        }
        let dirty = rasterize_smooth_pieces(
            self.layers.active_mut().pixmap_mut(),
            tool,
            size,
            color,
            pieces,
            &mut self.stroke_trail,
            pin,
            self.stroke_clip.as_ref(),
        );
        if let Some(dirty) = dirty {
            self.stroke_painted = true;
            self.composite_dirty(dirty.x, dirty.y, dirty.w, dirty.h);
            self.sync_texture(dirty.x, dirty.y, dirty.w, dirty.h);
            self.dirty = true;
        }
    }

    /// One frame's pieces of a wet (brush/eraser) gesture: rasterizes them
    /// into the wet scratch — one continuous FULL-ALPHA stroke (the pieces
    /// join at their shared midpoints, so a frame adds no seams; overlaps
    /// union instead of stacking) — and recomposites the changed region
    /// from the gesture-start base. The layer therefore always shows the
    /// one-shot result: the whole gesture's coverage blended with the
    /// stroke's alpha exactly once, so the frame joints and the press dot
    /// are indistinguishable from the stroke body even with a translucent
    /// color (owner bug fix 2026-11-23). The eraser marks its footprint
    /// with the brush geometry too (the scratch is coverage-only) and the
    /// composite destination-outs by the coverage once.
    fn paint_wet_pieces(
        &mut self,
        pieces: &[SmoothPiece],
        pin: Option<Pos2>,
        color: Color32,
        tool: Tool,
        size: f32,
    ) {
        let erase = matches!(tool, Tool::Eraser);
        let Some(mut wet) = self.stroke_wet.take() else {
            return;
        };
        let dirty = rasterize_smooth_pieces(
            wet.scratch_mut(),
            Tool::Brush,
            size,
            full_alpha(color),
            pieces,
            &mut self.stroke_trail,
            pin,
            None,
        );
        self.composite_wet_region(&mut wet, dirty, color, erase);
        self.stroke_wet = Some(wet);
    }

    /// Rasterizes the smoothing window's closing piece (the last midpoint
    /// → the final raw point) so a released stroke carries its full path.
    /// The pencil's trail pins on the raw release point: the stroke ends
    /// exactly on the released pixel, like the classic Bresenham run.
    fn flush_stroke_close(&mut self) {
        if let Some(piece) = self.stroke_smooth.close() {
            let pin = match piece {
                SmoothPiece::Line { to, .. } | SmoothPiece::Quad { to, .. } => Some(to),
            };
            self.paint_smooth_pieces(std::slice::from_ref(&piece), pin);
        }
    }

    /// Commits an in-flight freehand gesture as its ONE history node —
    /// the pointer RELEASE path's body (`handle_stroke`, with its Tool
    /// Log row). One gesture = one node of ONE tool — the tool frozen
    /// at stroke start — with the whole gesture's pixels on record; the
    /// whole gesture state resets with it, so the leftover finger of a
    /// touch session paints nothing until every finger has lifted (the
    /// multi-touch takeover in [`Self::touch_takeover`] never gets here:
    /// it discards the in-flight stroke and reverts to the baseline — a
    /// zoom/pan attempt records no node at all). A gesture that wrote NO
    /// pixel (owner request 2026-12-05 — a stray press outside the
    /// canvas, a stroke fully outside the selection) records no node and
    /// no Tool Log row either.
    pub(super) fn commit_stroke_gesture(&mut self) {
        if self.is_stroking {
            // The smoothing window holds a closing piece; rasterize it
            // BEFORE the snapshot so the recorded canvas carries the whole
            // stroke.
            self.flush_stroke_close();
            // The no-op gesture (owner request 2026-12-05): a press or
            // stroke that wrote NO pixel — a stray click outside the
            // canvas, a stroke fully outside the selection — records no
            // node and no Tool Log row. The paint tails set
            // `stroke_painted` only when their rasterizer reported a
            // write; the closing piece above had its chance to set it.
            if self.stroke_painted
                && let Some(color) = self.stroke_paint.take()
            {
                // One gesture = one node of ONE tool — the tool frozen at
                // stroke start, not whatever a hotkey switched to mid-drag
                // (the pixels were painted with the frozen tool's wet
                // layer).
                let gesture_tool = self.stroke_tool.unwrap_or(self.tools.tool);
                let kind = match gesture_tool {
                    Tool::Pencil => Some(ActionKind::Pencil),
                    Tool::Brush => Some(ActionKind::Brush),
                    Tool::Eraser => Some(ActionKind::Eraser),
                    // Unreachable for a freehand gesture (the frozen tool
                    // is always one of the painting trio).
                    Tool::Eyedropper
                    | Tool::Line
                    | Tool::Shape
                    | Tool::Text
                    | Tool::Select
                    | Tool::Fill => None,
                };
                if let Some(kind) = kind {
                    self.record_active_action(kind, color, None);
                    let label = match gesture_tool {
                        Tool::Pencil => "Pencil stroke",
                        Tool::Brush => "Brush stroke",
                        Tool::Eraser => "Eraser stroke",
                        Tool::Eyedropper
                        | Tool::Line
                        | Tool::Shape
                        | Tool::Text
                        | Tool::Select
                        | Tool::Fill => "Stroke",
                    };
                    self.action_log.push(label);
                }
            }
        }
        self.reset_stroke_state();
    }

    /// The multi-touch TAKEOVER (owner bug reports 2026-11-26, three
    /// passes: "the selected tool is still used during zoom/pan", then
    /// "fingers land at different times", then "a new node is still
    /// created — no node should happen at all"): the second finger's
    /// landing frame hands the touch session to the camera — and the
    /// attempt must leave NOTHING: no pixels, no history node, no fork,
    /// no Tool Log row, no pending gesture.
    ///
    /// 1. Any in-flight freehand stroke is DISCARDED, never committed —
    ///    the old commit-then-revert left an ordinary tree fork behind
    ///    (the owner's "a new node is still created" report).
    /// 2. Every node the session created — a Fill that fired on the
    ///    first finger's press pass, covered by the ROLLING pre-tap
    ///    BASELINE ([`App::touch_baseline`], latched before the press's
    ///    own dispatch) — is REMOVED (`remove_last`, not `undo`): the
    ///    tree returns to its exact pre-tap shape, no fork left for a
    ///    redo to resurface.
    /// 3. The active layer's pixels restore from the baseline head's
    ///    snapshot — the wet stroke pixels and the fills all revert.
    /// 4. The Tool Log rows the session pushed truncate back to the
    ///    baseline's length; the pending visual states a first finger
    ///    may have opened are cancelled (the Line/Shape preview, the
    ///    Text entry, the Select gesture).
    ///
    /// The session's own suppression (the caller's `panning` flag) keeps
    /// every later gesture frame paint-free until the last finger lifts.
    pub(super) fn touch_takeover(&mut self) {
        self.reset_stroke_state();
        self.cancel_preview();
        self.cancel_text_edit();
        self.cancel_select_gesture();
        if let Some((layer, baseline, log_len)) = self.touch_baseline
            && self.layers.active_layer() == layer
            && self.layers.head_descends_from(baseline)
        {
            while self.layers.head() != baseline && self.layers.remove_last().is_some() {}
            self.action_log.truncate_to(log_len);
        }
        // The pixel restore runs regardless: an in-flight stroke's wet
        // pixels sit on the layer even when no node was ever recorded,
        // and the (now baseline-) head's snapshot reverts them too.
        self.restore_active_layer_state();
        self.dirty = true;
        self.ctx.request_repaint();
    }

    /// The freehand gesture state's ground zero (shared by the release
    /// path, the panning abandon path and the touch-gesture takeover).
    fn reset_stroke_state(&mut self) {
        self.stroke_paint = None;
        self.is_stroking = false;
        self.stroke_clip = None;
        self.stroke_smooth = SmoothStroke::new(Pos2::ZERO);
        self.stroke_trail = PencilTrail::default();
        self.stroke_button = None;
        self.stroke_tool = None;
        self.stroke_wet = None;
        self.stroke_painted = false;
    }

    pub(super) fn handle_stroke(
        &mut self,
        ui: &egui::Ui,
        rect: Rect,
        response: &egui::Response,
        panning: bool,
    ) {
        if panning {
            self.reset_stroke_state();
            return;
        }

        let space = ui.input(|i| i.key_down(Key::Space));
        let (pointer_moves, primary_pressed, secondary_pressed, any_released) = ui.input(|i| {
            (
                pointer_move_positions(&i.events),
                i.pointer.button_pressed(PointerButton::Primary),
                i.pointer.button_pressed(PointerButton::Secondary),
                i.pointer.any_released(),
            )
        });

        if any_released {
            // One completed gesture = one node with the post-stroke canvas
            // as its PNG snapshot (the design concept's tldraw-style mark).
            // Owner request 2026-11-13: EVERY freehand tool records — pencil,
            // brush and eraser alike — on the active layer's tree. The color
            // was captured at stroke start — it is what the gesture painted
            // with. A single-finger tap's release is the only caller (the
            // multi-touch takeover reverts instead of committing — see
            // [`Self::touch_takeover`]).
            self.commit_stroke_gesture();
        }

        if !self.is_stroking && response.hovered() && !space {
            let button = if primary_pressed {
                Some(PointerButton::Primary)
            } else if secondary_pressed {
                Some(PointerButton::Secondary)
            } else {
                None
            };
            if let (Some(button), Some(cursor)) = (button, ui.input(|i| i.pointer.latest_pos())) {
                self.stroke_button = Some(button);
                self.is_stroking = true;
                self.stroke_paint = Some(self.stroke_color());
                // One gesture = one tool: frozen here, used by every paint
                // call and by the release's node kind.
                self.stroke_tool = Some(self.tools.tool);
                // The gesture's clip snapshot (owner request 2026-11-21): an
                // active selection confines the stroke to its region. The
                // selection cannot change mid-stroke (the OPS buttons need
                // the Select tool), so the snapshot stays exact.
                self.stroke_clip = self.selection_clip();
                let pos = self.canvas_pos(rect, cursor);
                self.stroke_smooth = SmoothStroke::new(pos);
                // The press dot's pixel seeds the pencil trail's dedupe so
                // the first piece does not re-blend over the dot.
                self.stroke_trail = PencilTrail::starting_from(pencil_pixel(pos));
                self.paint_segment(pos, pos);
                ui.ctx().request_repaint();
                // The press frame's own coalesced moves are dropped: the
                // stroke starts AT the press point, like the touch dot says.
                return;
            }
        }

        // Drag: feed EVERY coalesced pointer move of the frame — one point
        // per frame (the old `latest_pos`) is what drew long straight runs
        // with sharp corners under a fast mouse.
        if self.is_stroking && !pointer_moves.is_empty() {
            let mut pieces = Vec::new();
            for screen in pointer_moves {
                let pos = self.canvas_pos(rect, screen);
                if let Some(piece) = self.stroke_smooth.push(pos) {
                    pieces.push(piece);
                }
            }
            if !pieces.is_empty() {
                self.paint_smooth_pieces(&pieces, None);
                ui.ctx().request_repaint();
            }
        }
    }
}

/// The gesture's paint color with the alpha stripped: the wet scratch
/// stores COVERAGE at full opacity — the stroke's alpha applies once at
/// composite time ([`tools::StrokeWet::composite_region`]), never per
/// rasterized overlap.
fn full_alpha(color: Color32) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 255)
}

/// The frame's raw pointer stream: every `Event::PointerMoved` in event
/// order. egui coalesces the OS pointer stream per frame — `latest_pos`
/// alone would keep only the last one. Shared with the Select tool's
/// lasso drag ([`super::selection`]).
pub(super) fn pointer_move_positions(events: &[egui::Event]) -> Vec<Pos2> {
    events
        .iter()
        .filter_map(|event| match event {
            egui::Event::PointerMoved(pos) => Some(*pos),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests;
