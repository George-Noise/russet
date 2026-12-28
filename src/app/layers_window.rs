//! The "Layers" window: the REAL layer system's control panel (owner
//! request 2026-11-13, paying functional debt F1) — rows in display order
//! (top layer first): a visibility eye, the layer's THUMBNAIL and the name
//! (left-click selects, double-click renames). The rework (owner request
//! 2026-12-11): ONE uniform row height per layer regardless of the canvas
//! aspect — the thumbnail LETTERBOXES into a fixed 4rem × 3rem box instead
//! of stretching the row; the per-row ×/▲/▼ are gone (the toolbar at the
//! window's BOTTOM owns add / delete / move, acting on the ACTIVE layer);
//! a left-button drag on a row reorders the stack live; a right-click
//! opens a context menu at the pointer. The owner request 2026-12-14
//! polish pass: the list SCROLLS (five and a half rows in the viewport,
//! capped at half the screen; a list that fits keeps its natural height),
//! the canvas miniature carries a thin 0.25rem-rounded border whose corner
//! arcs the content's square tips are CUT back to, the drag paints
//! layout-free INSERTION LINES (the hovered row's top edge plus the
//! dragged row's bottom edge — the clamp pair), the toolbar buttons show
//! the pointer cursor, and a live drag autoscrolls the list at the
//! viewport's edges. The owner round 2026-12-15: the window's HEIGHT is
//! user-resizable (width stays fixed — [`LAYERS_DEFAULT_WIDTH`]; after
//! the first height drag the list fills the window instead of hugging),
//! a row hover keeps the DEFAULT arrow and a live drag the POINTER hand
//! (the grab/grabbing hands and the four-way move arrows are both out),
//! and F2 (§3.9) starts the inline rename of the ACTIVE layer. The owner
//! round 2026-12-15 (the follow-up bug report): the height drag has NO
//! half-screen ceiling anymore — the window grows to any height the
//! user wants (the screen is the only limit) and the DRAGGED EDGE
//! follows the pointer (a height resize used to pin the pivot corner
//! and move the window body instead — the egui quirk recorded in
//! `docs/agents/egui-quirks.md`); a shrunk window STAYS shrunk (the
//! former user-mode list could eat the toolbar's room every frame and
//! egui's `Resize` grew the window back forever); and the miniature's
//! border + corner cutters are HARD-EDGED meshes (an anti-aliased 1 pt
//! stroke renders a ~50 %-alpha arc that let the content bleed past the
//! border — the owner's stray-pixels screenshot). The canvas-size
//! PSEUDO-ROW (owner request 2026-12-16, reworked the same day per the
//! follow-up): the canvas is no longer read through the bottom layer's
//! row — a dedicated, PINNED text-only row sits AFTER the scroll (always
//! on screen, so a resize is one click away however long the list is; no
//! thumbnail, no eye, never movable, never renamable) that states the
//! current canvas size (read from the size model) and opens the SAME
//! "Resize Canvas" dialog as the Canvas menu (§3.8) on a double-click or
//! its context menu; the menu's second item, "History Tree", spawns the
//! canvas's personal, resize-only History Tree window
//! ([`super::tree_window`]). Since owner request 2026-12-17 the row is
//! also SELECTABLE: a single left-click highlights it like a layer row
//! (the selection is exclusive — the active layer's row loses the
//! PRIMARY fill while the pseudo-row holds it and reads the SECONDARY
//! still-drawable tint instead, owner request 2026-12-17: the layer
//! keeps being drawable and the row says so), the MAIN History Tree
//! window turns to
//! the canvas's resize-only tree, and undo/redo (hotkeys, Edit menu,
//! Mouse4/Mouse5) step the CANVAS tree; the paint-active layer and the
//! toolbar stay untouched. The ARCHIVE view (owner request 2026-12-28):
//! the toolbar's "Merge" button merges the ACTIVE layer into the one
//! BELOW it ([`crate::layers::LayerStack::merge_down`] — the survivor's
//! tree records ONE `merge` node, the merged-away layer moves WHOLE to
//! the stack's archive) and the second toolbar row's "Archive (N)"
//! button flips THIS window to the archived-layers view — the same row
//! geometry (thumbnail + name, the shared [`thumbnail::paint_thumbnail`]
//! over the archive's own cache), a click toggling a row's membership in
//! the multi-selection, and the Back / Restore / Delete toolbar
//! ([`archive_view`]; Restore returns the selected layers to the stack's
//! top, Delete drops them for good). A plain floating window that since
//! the owner request 2026-11-11 follows the same §3.11 placement as
//! "Tools" and "Palette" (drop-time edge anchoring + resize repositioning,
//! via [`place_floating_window`]); its FIRST-open position stays the
//! bottom-right anchor below. Child module of `app`, so it can touch
//! `App`'s private fields; `app.rs` stays the orchestrator. The layer
//! MODEL itself lives in `crate::layers` — this file only drives the
//! window and its dialogs.
//!
//! Split history (owner request 2026-11-17, pure code motion — the
//! 500-line file guard): the former `app/panels.rs` (Tool Log + Layers in
//! one file) is now this file + [`super::tool_log`]. Every method,
//! constant and literal moved verbatim; no behavior change. The owner's
//! 2026-12-15 split round took the grown window apart along its task
//! seams: [`row_paint`] (the row + the insertion indicator),
//! [`thumbnail`] (the miniature, its meshes and the checker),
//! [`toolbar`] (the bottom bar + the layer mutations),
//! [`viewport`] (the list cap, the autoscroll, the height drag). This
//! parent keeps the window shell, the shared constants/structs and the
//! app-facing frame entries.

use eframe::egui::{self, Context};

use super::App;
use super::dialogs::dialog_button_row;
use super::placement::{
    first_open_gap, layers_first_open_lift, place_floating_window, set_window_pivot_y,
};
use crate::history_tree::NodeId;

/// Stable ids, same idea as `windows.rs`: independent of the title text so
/// placement / area state lookups stay stable.
fn layers_window_id() -> egui::Id {
    egui::Id::unique("layers_window")
}

/// Outer width of the Layers window. The window used to be `.auto_sized()`
/// while its rows derived their width from `ui.available_width()` — and an
/// auto-sized window's FIRST layout pass sees `available_width` = the whole
/// `content_rect` (its `Resize` default size is INFINITY clamped to the
/// screen) while `desired_size` never shrinks below the first frame. The
/// row widths then fed themselves every frame: the window opened screen-
/// wide and grew ~one row-overflow per frame FOREVER, spilling past the
/// main window (owner report 2026-11-13). A fixed `default_width` with
/// fixed-width rows cannot feed itself — the quirk is recorded in
/// `docs/agents/egui-quirks.md` (the former AGENTS.md quirks section).
const LAYERS_DEFAULT_WIDTH: f32 = 240.0;

/// Row height: ONE height for every layer row regardless of the canvas
/// aspect (owner request 2026-12-11: "вне зависимости от полотна один слой
/// занимал одинаковое пространство в строчке по высоте" — the thumbnail
/// letterboxes INSIDE its fixed box instead of stretching the row).
const ROW_HEIGHT: f32 = 56.0;

/// The NAME band's height inside a row (owner request 2026-12-18): the
/// name (and the inline rename editor) occupies the row's TOP half, the
/// transparency slider owns the bottom band ([`row_paint::opacity_slider_rect`]
/// — below the name, the name field's exact width).
const NAME_BAND_H: f32 = ROW_HEIGHT / 2.0;

/// The transparency slider's hover tooltip (owner request 2026-12-18:
/// no labels on the widget itself, but hovering must say what the slider
/// is) — the only text the slider carries.
const OPACITY_SLIDER_TOOLTIP: &str = "Layer opacity";

/// The canvas-size pseudo-row's height (owner request 2026-12-16): about
/// TWO THIRDS of a layer row — the row has no thumbnail, so it reads
/// smaller than [`ROW_HEIGHT`], but never cramped (a text-only strip
/// still needs breathing room; 36 pt ≈ 2.25rem at the §3.11 rem
/// convention). The exact ratio law lives in the canvas-row tests.
const CANVAS_ROW_HEIGHT: f32 = 36.0;

/// The visibility eye's layout inside a row: a 6 pt left margin, a 16 pt
/// square, a 6 pt gap — the next column (the thumbnail) starts right
/// after, at [`THUMB_LEFT_INSET`]. The eye itself is painted centered in
/// its square (the 8.0 offsets in `layer_row` are half of [`EYE_SIZE`]).
const EYE_LEFT_MARGIN: f32 = 6.0;
const EYE_SIZE: f32 = 16.0;
const EYE_RIGHT_GAP: f32 = 6.0;

/// Where a row's CONTENT column starts, from the row's left edge: the
/// regular rows' thumbnail box and the canvas-size pseudo-row's text
/// share it — the pseudo-row has no eye and no thumbnail, but its text
/// starts at the same x as the previews above it so the column reads
/// aligned (owner request 2026-12-16).
const THUMB_LEFT_INSET: f32 = EYE_LEFT_MARGIN + EYE_SIZE + EYE_RIGHT_GAP;

/// The thumbnail box: 4rem wide × 3rem tall (the §3.11 rem convention —
/// 1rem = the 16 pt default body text size, so 64 × 48 pt). A picture of
/// any aspect FITS into the box: it scales to touch one axis exactly and
/// letterboxes along the other (owner request 2026-12-11).
const THUMB_WIDTH: f32 = 64.0; // 4rem
const THUMB_HEIGHT: f32 = 48.0; // 3rem

/// How many rows the list viewport is designed to show: five and a HALF
/// (owner request 2026-12-14 — the cut-off sixth row hints that the list
/// scrolls). The viewport never exceeds half the screen height either
/// ([`layers_list_max_height`]).
const LIST_ROWS_VISIBLE: f32 = 5.5;

/// The canvas miniature's border corner radius: 0.25rem = 4 pt (the
/// §3.11 rem convention; owner request 2026-12-14).
const MINIATURE_CORNER_RADIUS: f32 = 4.0;

/// The Layers window's MINIMUM outer height — the floor of the height
/// resize (owner request 2026-12-15): the title bar, the frame margins,
/// the toolbar row and one list row. An estimate; egui clamps the drag
/// against it.
const LAYERS_MIN_HEIGHT: f32 = 140.0;

/// The below-scroll height reserve for the scroll viewport's user-mode
/// cap (owner bug report 2026-12-15): the list viewport may never eat the
/// room BELOW the list — an unbounded viewport is remeasured by egui's
/// `Resize` as a TALLER content every frame and the window grows forever
/// (the re-expansion bug). Since the canvas-size pseudo-row moved OUT of
/// the scroll (owner request 2026-12-16) the reserve rides the whole
/// below-scroll block measured the previous frame
/// ([`App::layer_below_scroll_reserve`]): the pinned canvas row, the
/// toolbar and their spacing. This fallback covers the theoretical first
/// frame (a drag before anything was drawn — the generous side, so the
/// first frame can only UNDER-shoot the viewport, never start the growth
/// loop).
const BELOW_SCROLL_RESERVE_FALLBACK: f32 = 96.0;

/// How many straight samples each corner arc of the miniature's border
/// ring and corner cutters gets. The shapes are HARD-EDGED meshes (an
/// anti-aliased 1 pt stroke renders a ~50 %-alpha arc — see the egui
/// quirk file), so the arc is a polygon: 8 samples per 90° keep the
/// chord sagitta (~0.02 pt) far below a pixel.
const MINIATURE_ARC_SAMPLES: usize = 8;

/// The edge-autoscroll margin of a live drag (owner request 2026-12-15):
/// the pointer within this distance of the list viewport's top/bottom
/// edge scrolls the list toward that edge.
const AUTO_SCROLL_MARGIN_PT: f32 = 24.0;

/// The edge-autoscroll speed in points per second at the edge; a frame's
/// step is this times the frame's `stable_dt`. Doubled on the owner
/// request 2026-12-15 (the follow-up round: «автопрокрутка должна работать
/// быстрее») — the former 240 pt/s (~4 rows/s) read as too slow.
const AUTO_SCROLL_SPEED_PT_PER_SEC: f32 = 480.0;

/// How far the miniature's corner cutters reach BEYOND the fitted rect:
/// the cutter polygon's straight edges sit outside the picture so the
/// anti-aliased fill seals the square corner tip completely (the strip
/// it paints past the rect is the plain row background anyway).
const CUTTER_PAD_PT: f32 = 1.5;

/// What one frame of the Layers window asked for. The rows are rendered
/// from a CLONED snapshot of the layer list, so every mutation applies
/// AFTER the window closes its layout pass (no borrow fights inside the
/// egui closure).
#[derive(Default)]
struct LayerRequest {
    add: bool,
    select: Option<usize>,
    toggle: Option<usize>,
    up: Option<usize>,
    down: Option<usize>,
    /// Reorder (the drag's live step AND the context menu's Move to
    /// Top/Bottom): (from, to) STACK indices — the dragged layer steps
    /// one swap at a time.
    reorder: Option<(usize, usize)>,
    delete: Option<usize>,
    /// The toolbar's "Dup" button asked for a copy of the ACTIVE layer
    /// (owner request 2026-12-18): the stack index to duplicate.
    duplicate: Option<usize>,
    /// The toolbar's "Merge" button asked for a MERGE-DOWN of the ACTIVE
    /// layer into the one below (owner request 2026-12-28): the stack
    /// index to merge. The survivor's tree records ONE `merge` node, the
    /// merged-away layer moves to the archive.
    merge: Option<usize>,
    /// The toolbar's "Archive" button asked to SWITCH the window between
    /// the layer list and the archive view (owner request 2026-12-28 —
    /// the archive lives in the SAME window, the button flips it).
    archive_toggle: bool,
    /// An archive row was CLICKED (owner request 2026-12-28): toggle that
    /// archive index's membership in the multi-selection.
    archive_select: Option<usize>,
    /// The archive view's "Restore" button (owner request 2026-12-28):
    /// every SELECTED archived layer returns to the stack's top.
    archive_restore: bool,
    /// The archive view's "Delete" button (owner request 2026-12-28):
    /// every SELECTED archived layer is deleted for good.
    archive_delete: bool,
    /// The transparency slider of the row's layer asked for a new value
    /// (owner request 2026-12-18): (stack index, opacity 0..=100).
    opacity: Option<(usize, u8)>,
    rename_start: Option<usize>,
    rename_commit: Option<(usize, String)>,
    rename_cancel: bool,
    /// The canvas-size pseudo-row asked for the SAME "Resize Canvas"
    /// dialog the Canvas menu opens (owner request 2026-12-16): its
    /// double-click and its context menu both set this.
    resize_canvas: bool,
    /// The canvas-size pseudo-row asked for ITS OWN History Tree window
    /// (owner request 2026-12-16): the canvas's personal, resize-only
    /// tree (the row's context menu's second item).
    canvas_history: bool,
    /// The canvas-size pseudo-row was single-left-CLICKED (owner request
    /// 2026-12-17): the row becomes the Layers window's selection — the
    /// highlight moves onto it, the MAIN History Tree window shows the
    /// canvas's resize-only tree, and undo/redo step the canvas tree. The
    /// paint-active layer is untouched.
    select_canvas: bool,
    /// The drag session ended (a pointer button came up).
    drag_end: bool,
}

/// An in-flight left-button drag of a Layers-window row (owner request
/// 2026-12-11): `index` is the dragged layer's CURRENT stack index (it
/// follows every live reorder), `moved` records whether any reorder
/// actually applied — the drag pushes ONE "Layer moved" Tool Log row at
/// its end, not one per crossed row. `pub(super)`: the `App` fields in
/// `app.rs` carry this state.
pub(super) struct LayerDrag {
    index: usize,
    moved: bool,
}

/// A live HEIGHT-resize drag of the Layers window (owner bug report
/// 2026-12-15): the edge being dragged plus the window's TOP and BOTTOM
/// edges at the drag start. The pivot correction needs the start
/// geometry because it sets the pivot ABSOLUTELY every drag frame (see
/// the `layers_window` comment): a bottom-edge drag keeps the top edge
/// at `top_start`, a top-edge drag keeps the bottom edge at
/// `bottom_start`. `pub(super)`: the `App` fields in `app.rs` carry it.
pub(super) struct LayerHeightDrag {
    edge: HeightDragEdge,
    top_start: f32,
    bottom_start: f32,
}

/// The cached thumbnail texture of ONE stack slot: the key is the layer's
/// own (width, height, head node id). Node ids are document-wide unique
/// and every pixel change goes through a tree node (the head's snapshot IS
/// the buffer), so an equal key IS equal pixels; a different key rebuilds
/// the texture in place — including after a reorder (the swapped-in
/// layer's key never matches the swapped-out one's). `pub(super)`: the
/// `App` fields in `app.rs` carry this cache.
#[derive(Clone)]
pub(super) struct LayerThumb {
    key: (u32, u32, Option<NodeId>),
    tex: egui::TextureHandle,
}

impl App {
    /// The Layers window (owner request 2026-11-13, real layers; reworked
    /// 2026-12-11): one row per layer, TOP layer first — eye, letterboxed
    /// thumbnail, name. The bottom toolbar owns add / delete / move for
    /// the ACTIVE layer. Fixed width, no resize handle — see
    /// [`LAYERS_DEFAULT_WIDTH`] for why the former `.auto_sized()` could
    /// not stay narrow.
    pub(super) fn layers_window(&mut self, ctx: &Context) {
        if !self.layers_window_open {
            return;
        }
        let mut open = true;
        let content = ctx.content_rect();
        // First open: 0.5rem from the right edge; the bottom edge keeps the
        // zoom % label's breathing room SYMMETRIC — the gap between the
        // window and the label's top edge equals the label's own inset from
        // the panel's bottom edge (owner request 2026-12-16, amending the
        // static 0.5rem + 1.75rem lift of 2026-11-10; the lift reads the
        // label's painted galley rect — the canvas painted it earlier THIS
        // frame, see `draw_canvas`). Afterwards the same §3.11 magnetism
        // and resize repositioning as Tools/Palette (owner request
        // 2026-11-11).
        let count = self.layers.count();
        let active = self.layers.active_layer();
        // Display snapshot (name, visible, opacity) — the closure only
        // mutates the rename buffer, the thumbnail cache and collects the
        // request.
        let info: Vec<(String, bool, u8)> = (0..count)
            .filter_map(|i| {
                self.layers
                    .layer(i)
                    .map(|layer| (layer.name().to_string(), layer.visible(), layer.opacity()))
            })
            .collect();
        // The ARCHIVE view's snapshot (owner request 2026-12-28): archive
        // index + name per archived layer — read OUTSIDE the closure, the
        // same borrow discipline the layer rows follow. Display order:
        // NEWEST first (the reverse of the chronological archive vec), the
        // same top-latest convention the layer list follows.
        let archive_len = self.layers.archive_len();
        let archive_info: Vec<(usize, String)> = (0..archive_len)
            .filter_map(|i| {
                self.layers
                    .archived(i)
                    .map(|layer| (i, layer.name().to_string()))
            })
            .collect();
        let mut request = LayerRequest::default();
        // The thumbnail cache slots follow the stack length (the per-slot
        // keys decide the rebuilds).
        self.layer_thumbs.resize(count, None);
        // The smartphone compact rule (owner request 2026-11-25, SPEC
        // §3.11): the first-open gaps go FLUSH 0 on a phone web session —
        // the window hugs the right and bottom edges (the zoom-label lift
        // folds to 0 with the gap); since 2026-11-26 keyed
        // on the FROZEN startup latch (a rotation never re-decides it).
        let smartphone = self.smartphone_session();
        let shown = egui::Window::new("Layers")
            .id(layers_window_id())
            .open(&mut open)
            .pivot(egui::Align2::RIGHT_BOTTOM)
            .default_pos(egui::pos2(
                content.right() - first_open_gap(smartphone),
                content.bottom()
                    - first_open_gap(smartphone)
                    - layers_first_open_lift(smartphone, content, self.zoom_label_rect),
            ))
            .default_width(LAYERS_DEFAULT_WIDTH)
            // Height only (owner request 2026-12-15: "resize по высоте") —
            // egui 0.37 resizes the window through its own edge widgets
            // (the inner `Resize` is forced non-resizable); the width
            // stays fixed, see [`LAYERS_DEFAULT_WIDTH`] for why it must.
            // The floor brackets the drag; there is NO ceiling — the owner
            // follow-up round 2026-12-15: the window grows to any height
            // the user wants (egui's own screen constrain is the only
            // limit; the former half-screen builder cap stopped the
            // growth and read as a bug).
            .resizable([false, true])
            .min_height(LAYERS_MIN_HEIGHT)
            .show(ctx, |ui| {
                ui.set_min_width(190.0);
                if self.layers_archive_mode {
                    if archive_info.is_empty() {
                        ui.weak("No archived layers.");
                    }
                } else if info.is_empty() {
                    ui.weak("No layers.");
                }
                // The pinned canvas row's width: the body's available
                // width (the row lives OUTSIDE the scroll — owner request
                // 2026-12-16). The rows INSIDE the scroll derive their own
                // width from the scroll's child Ui, which is narrower when
                // a vertical scrollbar takes its share.
                let pinned_row_w = ui.available_width();
                // The list scrolls (owner request 2026-12-14): until the
                // user resizes the window's height the viewport shows the
                // designed five-and-a-half rows, never taller than half
                // the screen ([`layers_list_max_height`] over the same
                // content_rect the placement rides); a list that fits
                // keeps its natural height (the y auto-shrink) — the
                // window hugs its content. AFTER the user's first height
                // drag the list FILLS the window ([`layers_scroll_max_height`]
                // caps the viewport at the offered height MINUS the
                // below-scroll room, the y auto-shrink turns off) — the
                // user's size wins from then on. The below-scroll room
                // (the pinned canvas row + the toolbar) is RESERVED,
                // never eaten: an unbounded viewport is remeasured by
                // egui's `Resize` as a taller content every frame and the
                // window grows forever (the owner's "shrinks itself back
                // open" bug — see the egui quirk file).
                egui::ScrollArea::vertical()
                    .auto_shrink([false, !self.layers_height_user_set])
                    .max_height(layers_scroll_max_height(
                        self.layers_height_user_set,
                        ctx.content_rect().height(),
                        ui.available_height(),
                        self.layer_below_scroll_reserve
                            .unwrap_or(BELOW_SCROLL_RESERVE_FALLBACK),
                    ))
                    .show(ui, |ui| {
                        // The live drag's edge autoscroll (owner request
                        // 2026-12-15): the step was decided by the PREVIOUS
                        // frame's post-pass drag update; pushed HERE, the
                        // scroll consumes it at ITS OWN end — before the
                        // later windows render, so the delta can never leak
                        // into another window's scroll area.
                        if self.layer_drag_scroll != 0.0 {
                            ui.scroll_with_delta(egui::vec2(0.0, self.layer_drag_scroll));
                        }
                        // The drag's edge zones read THIS viewport (the
                        // content clip rect) after the pass.
                        self.layer_list_viewport = Some(ui.clip_rect());
                        // Rows sit BACK-TO-BACK (one uniform pitch — the
                        // list look and the drag's row math depend on it).
                        // The mutation stays inside the scroll's child Ui;
                        // the parent keeps its own spacing.
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let row_w = ui.available_width();
                        if self.layers_archive_mode {
                            // The ARCHIVE view's rows (owner request
                            // 2026-12-28): the archived layers, newest
                            // first, one uniform pitch — thumbnail +
                            // name, a click TOGGLES the row's membership
                            // in the multi-selection. No eye, no slider,
                            // no rename, no drag — the archive is a
                            // restorable storage, not a working list.
                            self.layer_arch_thumbs.resize(archive_len, None);
                            // The layer-mode drag machinery's inputs go
                            // stale here — the archive has no drag.
                            self.layer_row_rects.clear();
                            for (index, name) in &archive_info {
                                self.archive_row(ui, *index, name, row_w, &mut request);
                            }
                        } else {
                            // The layer rows' rects (the drag machinery's
                            // input) exist only in the LAYER mode — the
                            // archive has no drag.
                            let mut rects = Vec::with_capacity(count);
                            for d in 0..count {
                                let index = count - 1 - d;
                                let (name, visible, opacity) = &info[index];
                                self.layer_row(
                                    ui,
                                    index,
                                    name,
                                    *visible,
                                    *opacity,
                                    // The ACTIVENESS is honest here: the ACTIVE
                                    // layer holds it, always. The FILL decides
                                    // inside [`Self::layer_row`] — the primary
                                    // selection fill normally, the SECONDARY
                                    // still-drawable fill while the canvas-size
                                    // pseudo-row holds the selection (owner
                                    // request 2026-12-17: the paint-active layer
                                    // stays the same and its row keeps painting
                                    // a highlight so "can still draw here" is
                                    // visible at a glance).
                                    index == active,
                                    count,
                                    row_w,
                                    &mut request,
                                    &mut rects,
                                );
                            }
                            // The drag's insertion indicator (owner request
                            // 2026-12-14): paint-only, no layout height — the
                            // rows never shift for it (no jitter).
                            self.paint_drag_insertion_line(ui, &rects);
                            // The post-pass drag step reads THESE rects (below).
                            self.layer_row_rects = rects;
                        }
                    });
                // The canvas-size pseudo-row sits AFTER the scroll (owner
                // request 2026-12-16: not in the scroll — the row is always
                // on screen, so a resize is always one click away). Its
                // rect never joins [`App::layer_row_rects`]: the
                // drag-reorder machinery maps rows onto stack indices by
                // uniform [`ROW_HEIGHT`] pitch inside the viewport, and the
                // pseudo-row is not a stack member (unmovable by
                // construction — no drag target, no menu move, no reorder
                // line ever lands inside it).
                let below_scroll_top = ui.cursor().top();
                if self.layers_archive_mode {
                    // The archive view's own toolbar (owner request
                    // 2026-12-28): Back + Restore + Delete — the canvas
                    // row and the layer toolbar are the LAYER list's
                    // furniture, not the archive's.
                    self.archive_toolbar(ui, below_scroll_top, &mut request);
                } else {
                    self.canvas_size_row(ui, pinned_row_w, &mut request);
                    self.layer_toolbar(ui, count, active, below_scroll_top, &mut request);
                }
            });
        if let Some(response) = &shown {
            // A height drag flips the list to FILL the window (the user's
            // size wins over the auto hug) — egui registers the edge drag
            // widgets itself, so the drag is read through the responses
            // ([`layers_window_height_drag_edge`]).
            let drag_edge = layers_window_height_drag_edge(ctx);
            if !self.layers_height_user_set && drag_edge.is_some() {
                self.layers_height_user_set = true;
            }
            // The DRAGGED EDGE follows the pointer (owner bug report
            // 2026-12-15: the window body moved instead). egui's own edge
            // drag re-derives the area position through `set_left_top_pos`,
            // which converts through the stored RIGHT_BOTTOM pivot with the
            // LAGGING size — a bottom-edge drag pinned the pivot corner
            // (the window grew upward, the dragged edge never followed) and
            // a top-edge drag doubled the per-frame delta. The fix pins the
            // pivot to its ABSOLUTE intended position every drag frame,
            // from the drag-start geometry latched at [`LayerHeightDrag`]:
            // a bottom-edge drag pins the pivot at the pointer (the top
            // edge stays), a top-edge drag pins it at the drag-start bottom
            // edge (the top edge follows). Absolute, not incremental: egui
            // recomputes the pivot from its own lagged geometry every drag
            // frame (and a sizing pass can run the pass twice), so only a
            // target recomputed from the latch is stable. While the drag is
            // live the pivot rides the pointer's PREVIOUS-frame position —
            // the same one-frame lag egui's own size pipeline has (the
            // requested size renders next frame), so the opposite edge
            // stays perfectly still instead of wiggling by one frame's
            // pointer movement; the release frame catches the pivot up to
            // the pointer's final position. The egui quirk is recorded in
            // `docs/agents/egui-quirks.md`.
            let released = ctx.input(|i| i.pointer.any_released());
            let drag = self.layer_height_drag.take();
            match (drag_edge, drag) {
                (Some(edge), None) => {
                    // The drag starts: latch THIS frame's rendered rect —
                    // the pre-drag geometry.
                    let rect = response.response.rect;
                    let drag = LayerHeightDrag {
                        edge,
                        top_start: rect.top(),
                        bottom_start: rect.bottom(),
                    };
                    set_window_pivot_y(
                        ctx,
                        layers_window_id(),
                        height_drag_pivot_y(ctx, &drag, released),
                    );
                    if !released {
                        self.layer_height_drag = Some(drag);
                    }
                }
                (Some(edge), Some(mut drag)) => {
                    if drag.edge != edge {
                        // Switched edges: re-latch at the current geometry.
                        let rect = response.response.rect;
                        drag = LayerHeightDrag {
                            edge,
                            top_start: rect.top(),
                            bottom_start: rect.bottom(),
                        };
                    }
                    set_window_pivot_y(
                        ctx,
                        layers_window_id(),
                        height_drag_pivot_y(ctx, &drag, released),
                    );
                    if !released {
                        self.layer_height_drag = Some(drag);
                    }
                }
                (None, Some(drag)) => {
                    // The drag just ended: the last drag frame's pivot rode
                    // the previous-frame pointer (matching egui's one-frame
                    // size lag) — catch it up to the pointer's final
                    // position.
                    set_window_pivot_y(
                        ctx,
                        layers_window_id(),
                        height_drag_pivot_y(ctx, &drag, true),
                    );
                }
                (None, None) => {}
            }
            place_floating_window(
                ctx,
                layers_window_id(),
                response.response.rect,
                ctx.content_rect(),
                self.last_content_rect,
                &mut self.layers_placement,
            );
        }
        if !open {
            self.layers_window_open = false;
            self.layer_drag = None;
            self.layer_drag_scroll = 0.0;
            self.layer_list_viewport = None;
            self.layer_height_drag = None;
        }
        // The drag decision runs AFTER the layout pass: it reads THIS
        // frame's rendered row rects ([`Self::layer_row_rects`]) and the
        // live pointer.
        self.layers_drag_update(ctx, &mut request);
        self.apply_layer_request(request);
    }
    /// "Delete layer?" confirmation (mirrors the unsaved-changes dialog):
    /// deleting removes the layer's WHOLE history, so it asks first.
    pub(super) fn layer_delete_dialog(&mut self, ctx: &Context) {
        let Some(index) = self.layer_delete_confirm else {
            return;
        };
        let name = self
            .layers
            .layer(index)
            .map(|layer| layer.name().to_string())
            .unwrap_or_else(|| "?".to_string());
        let mut confirmed = false;
        let mut cancel = false;
        let id = super::dialogs::dialog_id("delete_layer");
        super::dialogs::dialog_window("Delete Layer", id, ctx).show(ctx, |ui| {
            ui.label(format!("Delete layer \"{name}\"?"));
            ui.weak("Its pixels and history will be removed for good.");
            let (ok_hit, cancel_hit) = dialog_button_row(ui, "OK", "Cancel");
            confirmed = ok_hit;
            cancel = cancel_hit;
        });
        if confirmed {
            self.layer_delete_confirm = None;
            super::dialogs::forget_dialog_position(ctx, id);
            self.remove_layer_confirmed(index);
        } else if cancel {
            self.layer_delete_confirm = None;
            super::dialogs::forget_dialog_position(ctx, id);
        }
    }
}

use viewport::{
    HeightDragEdge, height_drag_pivot_y, layers_scroll_max_height, layers_window_height_drag_edge,
};

mod archive_view;
mod row_paint;
mod thumbnail;
mod toolbar;
mod viewport;

#[cfg(test)]
mod tests;
