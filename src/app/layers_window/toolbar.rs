//! The Layers window's bottom toolbar and the layer mutations its
//! requests drive: add / delete / move for the ACTIVE layer, the live
//! reorder the drag and the context menu share, and the request
//! application the frame's post-pass runs. Pure code motion out of the
//! parent (the file-guard split): every line moved verbatim, no behavior
//! change.

use super::super::App;
use super::LayerRequest;
use eframe::egui;
use eframe::egui::{Color32, Vec2};

impl App {
    /// The bottom toolbar (owner request 2026-12-11): `+` adds a layer,
    /// `×` deletes the ACTIVE layer (the same confirm dialog as the former
    /// per-row ×), ▲/▼ move the ACTIVE layer — the per-row ×/▲/▼ are gone.
    /// The toolbar's full height reserve (its own rect plus the one
    /// item-spacing gap above it) is recorded for the NEXT frame's
    /// user-mode scroll cap ([`TOOLBAR_RESERVE_FALLBACK`]): the list
    /// viewport may never eat this room, or egui's `Resize` grows the
    /// window every frame forever (the owner's re-expansion bug).
    pub(super) fn layer_toolbar(
        &mut self,
        ui: &mut egui::Ui,
        count: usize,
        active: usize,
        request: &mut LayerRequest,
    ) {
        let toolbar_top = ui.cursor().top();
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
        self.layer_toolbar_height = Some(ui.cursor().top() - toolbar_top);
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
        if let Some(index) = request.select {
            self.switch_active_layer(index);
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
        if request.resize_canvas {
            // The canvas-size pseudo-row's double-click / context menu
            // (owner request 2026-12-16): the SAME dialog the Canvas menu
            // opens — prefill from the current canvas, defaults reset.
            self.open_resize_dialog();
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
    fn toggle_layer_visibility(&mut self, index: usize) {
        let visible = self.layers.layer(index).map(|layer| layer.visible());
        if let Some(visible) = visible {
            self.layers.set_visible(index, !visible);
            self.refresh_composite();
            self.dirty = true;
        }
    }
    fn move_layer(&mut self, index: usize, delta: isize) {
        self.layers.move_layer(index, delta);
        self.refresh_composite();
        self.dirty = true;
        self.action_log.push("Layer moved");
    }
    /// The confirmed half of layer deletion ([`layer_delete_dialog`] did
    /// the asking). Deleting the BOTTOM layer (owner request 2026-11-17:
    /// the bottom layer owns the canvas size) checks the successor: the
    /// SAME-size successor silently becomes the new base, a DIFFERENT-size
    /// one opens the base-choice dialog ([`super::dialogs::layer_base_dialog`]).
    pub(super) fn remove_layer_confirmed(&mut self, index: usize) {
        // The successor's size, read BEFORE the removal (it is the layer
        // at index 1 when the bottom one goes).
        let successor = if index == 0 {
            self.layers
                .layer(1)
                .map(|layer| (layer.pixmap().width(), layer.pixmap().height()))
        } else {
            None
        };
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
        if let Some((width, height)) = successor
            && (width, height) != (self.canvas.width, self.canvas.height)
        {
            self.layer_base_choice = true;
        }
    }
}
