//! The Layers window's ARCHIVE view (owner request 2026-12-28): the
//! merged-away layers live in [`crate::layers::LayerStack`]'s archive and
//! THIS child module shows them in the SAME window — one toggle button
//! flips between the layer list and the archive list. The archive row:
//! the letterboxed thumbnail (the shared [`thumbnail::paint_thumbnail`]
//! over the archive's own cache), the layer's name and the selection
//! fill — a click TOGGLES the row's membership in the multi-selection
//! (no eye, no slider, no rename, no drag, no context menu: the archive
//! is a restorable storage, not a working list). The archive toolbar:
//! Back (back to the layer list), Restore (every selected layer returns
//! to the stack's top) and Delete (every selected layer is deleted for
//! good) — the two action buttons the owner named, acting on the
//! selection. The canvas-size pseudo-row and the layer toolbar are the
//! LAYER list's furniture and do not render in this mode; the archive
//! toolbar measures the same below-scroll reserve the user-mode scroll
//! cap consumes ([`super::BELOW_SCROLL_RESERVE_FALLBACK`]).
//!
//! Child module of `layers_window` (the file-guard split pattern): it
//! touches `App`'s private fields like the rest of the window's parts.

use super::super::App;
use super::{
    LayerRequest, ROW_HEIGHT, THUMB_HEIGHT, THUMB_LEFT_INSET, THUMB_WIDTH,
    row_paint::{name_column_left, name_column_width},
    thumbnail::paint_thumbnail,
};
use eframe::egui;
use eframe::egui::{Rect, Sense, Vec2};

impl App {
    /// One archive row (owner request 2026-12-28): thumbnail + name at
    /// the layer rows' geometry (the same [`ROW_HEIGHT`] pitch, the same
    /// content column — the window reads as one list in both modes), the
    /// SELECTION fill while the row is in the multi-selection. A click
    /// toggles the membership; nothing else is interactive.
    pub(super) fn archive_row(
        &mut self,
        ui: &mut egui::Ui,
        index: usize,
        name: &str,
        row_w: f32,
        request: &mut LayerRequest,
    ) {
        let Some(layer) = self.layers.archived(index) else {
            return;
        };
        let selected = self.layers_archive_selected.contains(&index);
        // The same scoped-Ui strip the layer rows use: the row's own
        // allocations advance the CHILD's cursor, the parent gets exactly
        // one ROW_HEIGHT step.
        let strip_rect = Rect::from_min_size(ui.cursor().min, Vec2::new(row_w, ROW_HEIGHT));
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(strip_rect)
                .id_salt(("archive_row", index)),
            |ui| {
                let (rect, row) =
                    ui.allocate_exact_size(Vec2::new(row_w, ROW_HEIGHT), Sense::click());
                // The row background: the SELECTION fill while the row is
                // in the multi-selection, the plain window fill elsewhere
                // (the same colors the layer rows use — the thumbnail's
                // corner cutters blend into it).
                let row_fill = if selected {
                    ui.style().visuals.selection.bg_fill
                } else {
                    ui.style().visuals.window_fill
                };
                if selected {
                    ui.painter().rect_filled(rect, 3.0, row_fill);
                }
                // The row's hover cursor: the DEFAULT arrow (the layer
                // rows' convention — no special hand).
                if row.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Default);
                }
                // The thumbnail: the ARCHIVED layer's own pixmap
                // letterboxed into the same 4rem × 3rem box at the same
                // content column, over the archive's OWN cache (the
                // archived pixels never change, so the key is stable).
                let thumb_box = Rect::from_min_size(
                    egui::pos2(
                        rect.left() + THUMB_LEFT_INSET,
                        rect.center().y - THUMB_HEIGHT / 2.0,
                    ),
                    Vec2::new(THUMB_WIDTH, THUMB_HEIGHT),
                );
                let (width, height) = (layer.pixmap().width(), layer.pixmap().height());
                let key = (width, height, self.layers.archived_head(index));
                let pixmap = layer.pixmap();
                let cache = self.layer_arch_thumbs.get_mut(index);
                if let Some(cache) = cache {
                    paint_thumbnail(
                        ui,
                        pixmap,
                        key,
                        cache,
                        &format!("archive_thumbnail_{index}"),
                        thumb_box,
                        row_fill,
                    );
                }
                // The name: a wide clipped label at the layer rows' name
                // column — the name column math is shared.
                let name_rect = Rect::from_min_size(
                    egui::pos2(name_column_left(rect.left()), rect.top()),
                    Vec2::new(name_column_width(rect), ROW_HEIGHT),
                );
                ui.painter().with_clip_rect(name_rect).text(
                    egui::pos2(name_rect.left(), name_rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    name,
                    egui::TextStyle::Body.resolve(ui.style()),
                    ui.visuals().text_color(),
                );
                // The click: TOGGLE the row's membership in the
                // multi-selection (owner request 2026-12-28). Applied
                // post-pass like every other row request.
                if row.clicked() {
                    request.archive_select = Some(index);
                }
            },
        );
    }
    /// The archive view's toolbar (owner request 2026-12-28): Back (the
    /// same toggle the Archive button performed — the window returns to
    /// the layer list), Restore and Delete acting on the SELECTION — the
    /// archive's two action buttons. Both disable while nothing is
    /// selected. The below-scroll reserve is measured exactly like the
    /// layer toolbar measures it (the user-mode scroll cap consumes it).
    pub(super) fn archive_toolbar(
        &mut self,
        ui: &mut egui::Ui,
        below_scroll_top: f32,
        request: &mut LayerRequest,
    ) {
        ui.separator();
        ui.horizontal(|ui| {
            let selected = self.layers_archive_selected.len();
            // "Back": the archive toggle's other half — the SAME window
            // returns to the layer list (the owner's "кнопочку для
            // перехода в просмотр" reads both ways).
            let back = ui.button("Back").on_hover_text("Back to layers");
            if back.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if back.clicked() {
                request.archive_toggle = true;
            }
            // "Restore": every SELECTED archived layer returns to the
            // stack's top (the merge's way back — the archived layer is
            // restored whole, pixels + history).
            let restore = ui
                .add_enabled(selected > 0, egui::Button::new("Restore"))
                .on_hover_text("Restore the selected layers");
            if restore.hovered() && selected > 0 {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if restore.clicked() {
                request.archive_restore = true;
            }
            // "Delete": every SELECTED archived layer is deleted for
            // good (the owner's "удалить все выделенные").
            let delete = ui
                .add_enabled(selected > 0, egui::Button::new("Delete"))
                .on_hover_text("Delete the selected layers");
            if delete.hovered() && selected > 0 {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if delete.clicked() {
                request.archive_delete = true;
            }
        });
        self.layer_below_scroll_reserve = Some(ui.cursor().top() - below_scroll_top);
    }
}
