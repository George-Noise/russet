//! The Layers window's bottom toolbar and the layer mutations its
//! requests drive: add / duplicate / delete / move for the ACTIVE layer,
//! the live reorder the drag and the context menu share, and the request
//! application the frame's post-pass runs. Pure code motion out of the
//! parent (the file-guard split): every line moved verbatim, no behavior
//! change.

use super::super::App;
use super::LayerRequest;
use eframe::egui;
use eframe::egui::{Color32, Vec2};

impl App {
    /// The bottom toolbar (owner request 2026-12-11): `+` adds a layer,
    /// `Dup` duplicates the ACTIVE layer (owner request 2026-12-18),
    /// `Merge` merges the ACTIVE layer into the one BELOW it (owner
    /// request 2026-12-28), `×` deletes the ACTIVE layer (the same confirm
    /// dialog as the former per-row ×), ▲/▼ move the ACTIVE layer — the
    /// per-row ×/▲/▼ are gone. The second row carries the archive toggle
    /// (owner request 2026-12-28: the archive lives in the SAME window;
    /// the button flips it to the archived-layers view). The below-scroll
    /// block's full height reserve (the pinned canvas row's strip above —
    /// `below_scroll_top` is where it starts — plus the toolbar rows' own
    /// rects and the spacing) is recorded for the NEXT frame's user-mode
    /// scroll cap ([`BELOW_SCROLL_RESERVE_FALLBACK`]): the list viewport
    /// may never eat this room, or egui's `Resize` grows the window every
    /// frame forever (the owner's re-expansion bug).
    pub(super) fn layer_toolbar(
        &mut self,
        ui: &mut egui::Ui,
        count: usize,
        active: usize,
        below_scroll_top: f32,
        request: &mut LayerRequest,
    ) {
        ui.separator();
        ui.horizontal(|ui| {
            // "+" adds a layer — the former "+ Add layer" button, moved to
            // the bottom toolbar and shortened. The pointer cursor on the
            // toolbar buttons (owner request 2026-12-14, enabled only —
            // the same rule the triangle arrows below follow).
            let add = ui.button("+").on_hover_text("Add layer");
            if add.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if add.clicked() {
                request.add = true;
            }
            // "Dup" duplicates the ACTIVE layer (owner request 2026-12-18):
            // a short WORD for now, no icon yet — the tooltip names the
            // action, so the button reads from UX ("duplicate this layer").
            let dup = ui.button("Dup").on_hover_text("Duplicate layer");
            if dup.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if dup.clicked() {
                request.duplicate = Some(active);
            }
            // "Merge" merges the ACTIVE layer into the layer BELOW it
            // (owner request 2026-12-28): a short word for now, no icon
            // yet — the tooltip names the action. The BOTTOM layer has
            // nothing below to merge into — the button disables there.
            let merge = ui
                .add_enabled(active > 0, egui::Button::new("Merge"))
                .on_hover_text("Merge with the layer below");
            if merge.hovered() && active > 0 {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if merge.clicked() {
                request.merge = Some(active);
            }
            let del = ui
                .add_enabled(count > 1, egui::Button::new("×").small())
                .on_hover_text("Delete layer");
            if del.hovered() && count > 1 {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if del.clicked() {
                request.delete = Some(active);
            }
            // ▲▼ move the ACTIVE layer ("up" = toward the top of the list
            // = later in the composite — the semantics the per-row arrows
            // had).
            if self.triangle_button(ui, true, active + 1 < count) {
                request.up = Some(active);
            }
            if self.triangle_button(ui, false, active > 0) {
                request.down = Some(active);
            }
        });
        // The archive toggle's row (owner request 2026-12-28): ONE button
        // flips the SAME window to the archived-layers view (the archive
        // view's "Back" flips it back — see archive_view.rs). The count
        // rides the label when the archive is not empty.
        ui.horizontal(|ui| {
            let archive_len = self.layers.archive_len();
            let label = if archive_len > 0 {
                format!("Archive ({archive_len})")
            } else {
                "Archive".to_string()
            };
            let archive = ui
                .button(label)
                .on_hover_text("View the archived (merged-away) layers");
            if archive.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if archive.clicked() {
                request.archive_toggle = true;
            }
        });
        self.layer_below_scroll_reserve = Some(ui.cursor().top() - below_scroll_top);
    }
    /// A small painted-arrow button: `up` draws the upward triangle.
    /// Returns true when clicked (disabled arrows never do).
    fn triangle_button(&mut self, ui: &mut egui::Ui, up: bool, enabled: bool) -> bool {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(12.0), egui::Sense::click());
        let color = if enabled {
            ui.visuals().text_color()
        } else {
            Color32::from_gray(90)
        };
        let c = rect.center();
        let half = 3.5;
        let points = if up {
            [
                egui::pos2(c.x, c.y - half),
                egui::pos2(c.x - half, c.y + half),
                egui::pos2(c.x + half, c.y + half),
            ]
        } else {
            [
                egui::pos2(c.x, c.y + half),
                egui::pos2(c.x - half, c.y - half),
                egui::pos2(c.x + half, c.y - half),
            ]
        };
        ui.painter().add(egui::Shape::convex_polygon(
            points.to_vec(),
            color,
            egui::Stroke::NONE,
        ));
        let clicked = enabled && response.clicked();
        if response.hovered() && enabled {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        clicked
    }
    /// Applies what the Layers window asked for this frame (after the
    /// window's layout pass — see [`LayerRequest`]).
    pub(super) fn apply_layer_request(&mut self, request: LayerRequest) {
        if request.add {
            self.add_layer();
        }
        if let Some(index) = request.duplicate {
            // The "Dup" toolbar button (owner request 2026-12-18): the
            // copy lands above its original and takes the active slot
            // (see [`Self::duplicate_layer`]).
            self.duplicate_layer(index);
        }
        if let Some(index) = request.merge {
            // The "Merge" toolbar button (owner request 2026-12-28): the
            // active layer blends into the one below, the merged-away
            // layer moves to the archive (see [`Self::merge_down`]).
            self.merge_down(index);
        }
        if request.archive_toggle {
            // The Archive button / the archive view's Back button (owner
            // request 2026-12-28): the window flips between the layer
            // list and the archive view. The selection clears on every
            // flip (the rows the user saw in the other mode are not it).
            self.layers_archive_mode = !self.layers_archive_mode;
            self.layers_archive_selected.clear();
        }
        if let Some(index) = request.archive_select {
            // An archive row's click (owner request 2026-12-28): toggle
            // the row's membership in the multi-selection.
            if !self.layers_archive_selected.insert(index) {
                self.layers_archive_selected.remove(&index);
            }
        }
        if request.archive_restore {
            self.archive_restore_selected();
        }
        if request.archive_delete {
            self.archive_delete_selected();
        }
        if let Some(index) = request.select {
            self.switch_active_layer(index);
        }
        if request.select_canvas {
            // The canvas-size pseudo-row's single LMB click (owner
            // request 2026-12-17): the row becomes the selection — the
            // highlight, the MAIN History Tree window's subject and the
            // undo/redo target all follow it; the active layer stays.
            self.select_canvas_row();
        }
        if let Some(index) = request.toggle {
            self.toggle_layer_visibility(index);
        }
        if let Some(index) = request.up {
            self.move_layer(index, 1);
        }
        if let Some(index) = request.down {
            self.move_layer(index, -1);
        }
        if let Some((from, to)) = request.reorder {
            self.reorder_layer(from, to);
        }
        if let Some(index) = request.delete {
            self.layer_delete_confirm = Some(index);
        }
        if let Some((index, opacity)) = request.opacity {
            // The transparency slider (owner request 2026-12-18): the row's
            // layer takes the slider's 0..=100 value; the composite
            // re-blends inside (see [`Self::set_layer_opacity`]).
            self.set_layer_opacity(index, opacity);
        }
        if request.resize_canvas {
            // The canvas-size pseudo-row's double-click / context menu
            // (owner request 2026-12-16): the SAME dialog the Canvas menu
            // opens — prefill from the current canvas, defaults reset.
            self.open_resize_dialog();
        }
        if request.canvas_history {
            // The pseudo-row's context menu (owner request 2026-12-16):
            // the canvas's personal, resize-only History Tree window.
            self.open_canvas_tree_window();
        }
        if request.drag_end
            && let Some(drag) = self.layer_drag.take()
            && drag.moved
        {
            self.action_log.push("Layer moved");
        }
        if let Some(index) = request.rename_start {
            let name = self
                .layers
                .layer(index)
                .map(|layer| layer.name().to_string())
                .unwrap_or_default();
            self.layer_rename = Some((index, name));
        }
        if let Some((index, name)) = request.rename_commit
            && !name.is_empty()
        {
            self.layers.rename_layer(index, name);
            self.dirty = true;
            self.action_log.push("Layer renamed");
        }
        let _ = request.rename_cancel; // the buffer was already cleared
    }
    /// Reorders the stack: the layer at `from` steps to `to`, one
    /// `move_layer` swap at a time (the model keeps the active index on
    /// its layer). Display row d = stack index `count - 1 - d`. A menu
    /// move logs its own "Layer moved" row; a DRAG's reorders are silent
    /// — the session carries [`LayerDrag::moved`] and the drag's end
    /// pushes ONE row.
    fn reorder_layer(&mut self, from: usize, to: usize) {
        if from == to || from >= self.layers.count() || to >= self.layers.count() {
            return;
        }
        let dir = if to > from { 1 } else { -1 };
        let mut cur = from;
        while cur != to {
            self.layers.move_layer(cur, dir);
            cur = (cur as isize + dir) as usize;
        }
        self.refresh_composite();
        self.dirty = true;
        match self.layer_drag.as_mut() {
            Some(drag) if drag.index == from => {
                drag.index = to;
                drag.moved = true;
            }
            _ => self.action_log.push("Layer moved"),
        }
    }
    /// "+": a transparent layer on top, active, fresh history.
    pub(super) fn add_layer(&mut self) {
        let (width, height) = (self.canvas.width, self.canvas.height);
        let index = self.layers.add_layer(width, height);
        self.switch_active_layer(index);
        self.refresh_composite();
        self.dirty = true;
        self.action_log.push("Layer added");
    }
    /// "Dup" (owner request 2026-12-18): a copy of the layer directly
    /// ABOVE its original, active, carrying the original's CURRENT pixels,
    /// placement, visibility and opacity. The clone's history is its OWN
    /// fresh Start root at the clone point — no history-tree cloning, no
    /// shared nodes (see [`crate::layers::LayerStack::duplicate_layer`]).
    pub(super) fn duplicate_layer(&mut self, index: usize) {
        let Some(new_index) = self.layers.duplicate_layer(index) else {
            return;
        };
        self.switch_active_layer(new_index);
        self.refresh_composite();
        self.dirty = true;
        self.action_log.push("Layer duplicated");
    }
    /// "Merge" (owner request 2026-12-28): the ACTIVE layer blends into
    /// the layer BELOW it — the survivor's tree records ONE `merge` node
    /// (undo walks it back pixel-wise through the ordinary snapshot
    /// restore), the merged-away layer moves WHOLE to the archive and the
    /// survivor takes the active slot. The composite re-blends (the
    /// pair's joint contribution is baked into one layer — the canvas
    /// shows the same bytes). Refusals (nothing below, an absurd union
    /// buffer) surface through the error popup — never a panic.
    pub(super) fn merge_down(&mut self, index: usize) {
        if index == 0 || index >= self.layers.count() {
            // The button is disabled for the bottom layer; out-of-range
            // callers (nothing routes them today) stay silent no-ops.
            return;
        }
        match self.layers.merge_down(index) {
            Ok(survivor) => {
                self.switch_active_layer(survivor);
                self.refresh_composite();
                self.dirty = true;
                self.action_log.push("Layers merged");
            }
            Err(error) => self.error_popup = Some(error),
        }
    }
    /// The archive view's "Restore" (owner request 2026-12-28): every
    /// SELECTED archived layer returns to the stack's TOP, whole (pixels,
    /// plane position, name, visibility, opacity, its own history tree);
    /// the LAST restored one takes the active slot. One Tool Log row per
    /// action (not per layer, the drag's one-row convention).
    pub(super) fn archive_restore_selected(&mut self) {
        let indices: Vec<usize> = self.layers_archive_selected.iter().copied().collect();
        let (count, last) = self.layers.restore_from_archive(&indices);
        // The selection is stale after the archive changed — a fresh
        // start either way (the restored rows are gone from the view).
        self.layers_archive_selected.clear();
        if count == 0 {
            return;
        }
        if let Some(last) = last {
            self.switch_active_layer(last);
        }
        self.refresh_composite();
        self.dirty = true;
        self.action_log.push("Layer restored");
    }
    /// The archive view's "Delete" (owner request 2026-12-28): every
    /// SELECTED archived layer is deleted FOR GOOD — pixels and history
    /// (no confirm dialog at this first cut; the archive is a holding
    /// area, not the document). Nothing visible changes, so the composite
    /// and the dirty flag stay untouched; the action still logs.
    pub(super) fn archive_delete_selected(&mut self) {
        let indices: Vec<usize> = self.layers_archive_selected.iter().copied().collect();
        let count = self.layers.archive_delete(&indices);
        self.layers_archive_selected.clear();
        if count == 0 {
            return;
        }
        self.action_log.push("Archived layer deleted");
    }
    fn toggle_layer_visibility(&mut self, index: usize) {
        let visible = self.layers.layer(index).map(|layer| layer.visible());
        if let Some(visible) = visible {
            self.layers.set_visible(index, !visible);
            self.refresh_composite();
            self.dirty = true;
        }
    }
    /// The transparency slider's mutation (owner request 2026-12-18):
    /// sets the layer's opacity (0..=100) and re-blends the whole
    /// composite. Display state, NOT history — like visibility, undo/redo
    /// restore pixels and never touch it. No Tool Log row: a live slider
    /// fires a change every drag step and would flood the log (the
    /// visibility toggle's silence applies). A no-op value keeps the
    /// composite untouched (a full re-blend per slider frame is wasted
    /// otherwise).
    pub(super) fn set_layer_opacity(&mut self, index: usize, opacity: u8) {
        let current = self.layers.layer(index).map(|layer| layer.opacity());
        if current == Some(opacity) {
            return;
        }
        self.layers.set_opacity(index, opacity);
        self.refresh_composite();
        self.dirty = true;
    }
    fn move_layer(&mut self, index: usize, delta: isize) {
        self.layers.move_layer(index, delta);
        self.refresh_composite();
        self.dirty = true;
        self.action_log.push("Layer moved");
    }
    /// The confirmed half of layer deletion ([`layer_delete_dialog`] did
    /// the asking). The CANVAS is the size pseudo-layer's own state since
    /// the 2026-12-16 model — no layer owns it, so deleting the bottom
    /// layer is an ordinary removal: the successor keeps its own size and
    /// the canvas keeps its own (the former base-choice dialog and the
    /// bottom-layer adaptation are gone with the repealed law).
    pub(super) fn remove_layer_confirmed(&mut self, index: usize) {
        if !self.layers.remove_layer(index) {
            return;
        }
        let active = self.layers.active_layer();
        self.switch_active_layer(active);
        // Anchors may point into the removed layer's tree — the switch
        // above already retargeted every window to the new end.
        self.refresh_composite();
        self.dirty = true;
        self.action_log.push("Layer deleted");
    }
}
