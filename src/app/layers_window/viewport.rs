//! The Layers window's geometry: the list viewport's height cap (five
//! and a half rows, never half the screen), the drag's edge autoscroll
//! step, the pointer-row hit test and the window's HEIGHT-resize drag
//! (the edge latch + the pivot the dragged edge follows, owner request
//! 2026-12-15). Pure code motion out of the parent (the file-guard
//! split): every line moved verbatim, no behavior change.

use super::super::App;
use super::layers_window_id;
use super::{
    AUTO_SCROLL_MARGIN_PT, AUTO_SCROLL_SPEED_PT_PER_SEC, LAYERS_MIN_HEIGHT, LIST_ROWS_VISIBLE,
    LayerHeightDrag, LayerRequest, ROW_HEIGHT,
};
use eframe::egui;
use eframe::egui::{Context, Rect};

/// The Layers list's viewport height cap (owner request 2026-12-14): the
/// designed [`LIST_ROWS_VISIBLE`] rows, never taller than half the screen
/// height. The [`egui::ScrollArea`] shrinks BELOW this cap to the content
/// on its own (the y auto-shrink) — a list that fits keeps its natural
/// height instead of stretching to the cap, and the window hugs its
/// content every frame (the Resize content-hug rule,
/// `docs/agents/egui-quirks.md`). Pure — testable without a UI.
pub(super) fn layers_list_max_height(screen_height: f32) -> f32 {
    (LIST_ROWS_VISIBLE * ROW_HEIGHT).min(0.5 * screen_height)
}

/// The list's `max_height` for one frame (owner request 2026-12-15): in
/// AUTO mode (no user height drag yet) the designed cap applies and the
/// window hugs its content; in USER mode the viewport fills the offered
/// height MINUS the toolbar's reserve — the reserve is what keeps egui's
/// `Resize` from remeasuring a taller content every frame and growing the
/// window forever (the owner's re-expansion bug; the quirk lives in
/// `docs/agents/egui-quirks.md`). Pure — testable without a UI.
pub(super) fn layers_scroll_max_height(
    user_set: bool,
    screen_height: f32,
    available_height: f32,
    toolbar_reserve: f32,
) -> f32 {
    if user_set {
        (available_height - toolbar_reserve).max(0.0)
    } else {
        layers_list_max_height(screen_height)
    }
}

/// The per-frame autoscroll step of a live drag (owner request
/// 2026-12-15): the pointer within `margin` of the viewport's TOP edge
/// scrolls the list UP (the content moves DOWN — a positive step), the
/// bottom edge scrolls DOWN; elsewhere no scroll. `speed` is THIS
/// frame's step in points (the caller scales the points-per-second speed
/// by the frame's dt). Pure — testable without a UI.
pub(super) fn drag_scroll_step(pointer_y: f32, viewport: Rect, margin: f32, speed: f32) -> f32 {
    if pointer_y < viewport.top() + margin {
        speed
    } else if pointer_y > viewport.bottom() - margin {
        -speed
    } else {
        0.0
    }
}

/// The egui widget ids of the Layers window's vertical resize edges: egui
/// 0.37 resizes a window through edge-drag widgets its `window.rs`
/// registers under `Id::unique(window_layer_id).with("edge_drag").with(
/// "top"|"bottom")` (the inner `Resize` is forced non-resizable and its
/// requested-size state is `pub(crate)` — the responses are the only
/// app-visible handle). `Order::Middle` is every `egui::Window`'s layer.
pub(super) fn layers_window_edge_ids() -> (egui::Id, egui::Id) {
    let root = egui::Id::unique(egui::LayerId::new(egui::Order::Middle, layers_window_id()))
        .with("edge_drag");
    (root.with("top"), root.with("bottom"))
}

/// Which vertical resize edge the user is dragging (owner bug report
/// 2026-12-15 — the dragged edge must follow the pointer, which egui's
/// pivot re-anchor alone does not do).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HeightDragEdge {
    Top,
    Bottom,
}

/// The intended pivot y of the Layers window while a height drag is live
/// (owner bug report 2026-12-15): a bottom-edge drag pins the pivot at
/// the pointer — the pointer's PREVIOUS-frame position while the drag is
/// live (matching egui's one-frame size pipeline so the opposite edge
/// stays perfectly still) and its final position on the release frame —
/// clamped by the minimum height and the screen; a top-edge drag pins it
/// at the drag-start bottom edge. Pure-ish — reads the pointer through
/// `ctx`.
pub(super) fn height_drag_pivot_y(ctx: &Context, drag: &LayerHeightDrag, final_frame: bool) -> f32 {
    match drag.edge {
        HeightDragEdge::Top => drag.bottom_start,
        HeightDragEdge::Bottom => {
            let pointer_y = ctx
                .input(|i| {
                    i.pointer.latest_pos().map(|pos| {
                        if final_frame {
                            pos.y
                        } else {
                            pos.y - i.pointer.delta().y
                        }
                    })
                })
                .unwrap_or(drag.bottom_start);
            pointer_y
                .max(drag.top_start + LAYERS_MIN_HEIGHT)
                .min(ctx.content_rect().bottom())
        }
    }
}

/// The edge the user is dragging one of the Layers window's vertical
/// resize edges THIS frame ([`layers_window_edge_ids`]). Read right after
/// `Window::show` — the edge responses exist for the whole frame.
pub(super) fn layers_window_height_drag_edge(ctx: &Context) -> Option<HeightDragEdge> {
    let (top, bottom) = layers_window_edge_ids();
    if ctx.read_response(top).is_some_and(|r| r.dragged()) {
        Some(HeightDragEdge::Top)
    } else if ctx.read_response(bottom).is_some_and(|r| r.dragged()) {
        Some(HeightDragEdge::Bottom)
    } else {
        None
    }
}

/// The DISPLAY row under a pointer y: rows pitch [`ROW_HEIGHT`] from
/// `list_top`, display row 0 is the top of the list (= the LAST stack
/// index). None above or below the list.
pub(super) fn display_row_at(list_top: f32, y: f32, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let d = ((y - list_top) / ROW_HEIGHT).floor();
    if (0.0..count as f32).contains(&d) {
        Some(d as usize)
    } else {
        None
    }
}

impl App {
    /// The post-pass drag-reorder step (owner request 2026-12-11): the
    /// dragged row follows the pointer LIVE — each frame the pointer sits
    /// over another row's rect, the layer steps there. Ends when a pointer
    /// button comes up. Also decides the edge-autoscroll step (owner
    /// request 2026-12-15) the NEXT frame's scroll applies.
    pub(super) fn layers_drag_update(&mut self, ctx: &Context, request: &mut LayerRequest) {
        let Some(drag_index) = self.layer_drag.as_ref().map(|drag| drag.index) else {
            self.layer_drag_scroll = 0.0;
            return;
        };
        // The live drag shows the POINTER hand everywhere (owner request
        // 2026-12-15: the grab/grabbing hands and the four-way move
        // arrows were both out — the pointer matches the toolbar);
        // set after the pass, it wins over any in-pass icon (the eye's
        // PointingHand).
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        let Some(first_top) = self.layer_row_rects.first().map(|rect| rect.top()) else {
            // The list vanished (window closed/collapsed) — the session dies.
            self.layer_drag = None;
            self.layer_drag_scroll = 0.0;
            return;
        };
        let count = self.layer_row_rects.len();
        let pointer_y = ctx.input(|i| i.pointer.latest_pos()).map(|pos| pos.y);
        // The edge autoscroll: the pointer within [`AUTO_SCROLL_MARGIN_PT`]
        // of the viewport's top/bottom edge scrolls the list toward that
        // edge at [`AUTO_SCROLL_SPEED_PT_PER_SEC`] (dt-scaled — the step
        // rides the NEXT frame's scroll, see the pass's closure).
        let dt = ctx.input(|i| i.stable_dt);
        self.layer_drag_scroll = pointer_y
            .zip(self.layer_list_viewport)
            .map(|(y, viewport)| {
                drag_scroll_step(
                    y,
                    viewport,
                    AUTO_SCROLL_MARGIN_PT,
                    AUTO_SCROLL_SPEED_PT_PER_SEC * dt,
                )
            })
            .unwrap_or(0.0);
        if let Some(y) = pointer_y
            && let Some(d) = display_row_at(first_top, y, count)
        {
            let target = count - 1 - d;
            if target != drag_index {
                request.reorder = Some((drag_index, target));
            }
        }
        if ctx.input(|i| i.pointer.any_released()) {
            request.drag_end = true;
        }
    }
}
