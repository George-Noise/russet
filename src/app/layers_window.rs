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
//! border — the owner's stray-pixels screenshot). A plain floating window that since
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
//! constant and literal moved verbatim; no behavior change.

use eframe::egui::{self, Color32, Context, Rect, Sense, TextureOptions, Vec2};
use eframe::emath::GuiRounding as _;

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

/// The toolbar's height reserve for the scroll viewport's user-mode cap
/// (owner bug report 2026-12-15): the list viewport may never eat the
/// toolbar's room — an unbounded viewport is remeasured by egui's
/// `Resize` as a TALLER content every frame and the window grows forever
/// (the re-expansion bug). The reserve rides the toolbar height measured
/// the previous frame ([`App::layer_toolbar_height`]); this fallback
/// covers the theoretical first frame (a drag before any toolbar was
/// drawn — the generous side, so the first frame can only UNDER-shoot
/// the viewport, never start the growth loop).
const TOOLBAR_RESERVE_FALLBACK: f32 = 48.0;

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
    rename_start: Option<usize>,
    rename_commit: Option<(usize, String)>,
    rename_cancel: bool,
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
        // First open: 0.5rem from the right edge; the bottom edge sits
        // 0.5rem + 1.75rem above the window's bottom edge so it never
        // covers the zoom % label painted in the canvas's bottom-right
        // corner (owner request 2026-11-10). Afterwards the same §3.11
        // magnetism and resize repositioning as Tools/Palette (owner
        // request 2026-11-11).
        let count = self.layers.count();
        let active = self.layers.active_layer();
        // Display snapshot (name, visible) — the closure only mutates the
        // rename buffer, the thumbnail cache and collects the request.
        let info: Vec<(String, bool)> = (0..count)
            .filter_map(|i| {
                self.layers
                    .layer(i)
                    .map(|layer| (layer.name().to_string(), layer.visible()))
            })
            .collect();
        let mut request = LayerRequest::default();
        // The thumbnail cache slots follow the stack length (the per-slot
        // keys decide the rebuilds).
        self.layer_thumbs.resize(count, None);
        // The smartphone compact rule (owner request 2026-11-25, SPEC
        // §3.11): the first-open gaps go FLUSH 0 on a phone web session —
        // the window hugs the right and bottom edges (the 1.75rem
        // zoom-label lift folds to 0 with the gap); since 2026-11-26 keyed
        // on the FROZEN startup latch (a rotation never re-decides it).
        let smartphone = self.smartphone_session();
        let shown = egui::Window::new("Layers")
            .id(layers_window_id())
            .open(&mut open)
            .pivot(egui::Align2::RIGHT_BOTTOM)
            .default_pos(egui::pos2(
                content.right() - first_open_gap(smartphone),
                content.bottom() - first_open_gap(smartphone) - layers_first_open_lift(smartphone),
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
                if info.is_empty() {
                    ui.weak("No layers.");
                }
                // The list scrolls (owner request 2026-12-14): until the
                // user resizes the window's height the viewport shows the
                // designed five-and-a-half rows, never taller than half
                // the screen ([`layers_list_max_height`] over the same
                // content_rect the placement rides); a list that fits
                // keeps its natural height (the y auto-shrink) — the
                // window hugs its content. AFTER the user's first height
                // drag the list FILLS the window ([`layers_scroll_max_height`]
                // caps the viewport at the offered height MINUS the
                // toolbar's room, the y auto-shrink turns off) — the
                // user's size wins from then on. The toolbar's room is
                // RESERVED, never eaten: an unbounded viewport is
                // remeasured by egui's `Resize` as a taller content every
                // frame and the window grows forever (the owner's
                // "shrinks itself back open" bug — see the egui quirk
                // file).
                egui::ScrollArea::vertical()
                    .auto_shrink([false, !self.layers_height_user_set])
                    .max_height(layers_scroll_max_height(
                        self.layers_height_user_set,
                        ctx.content_rect().height(),
                        ui.available_height(),
                        self.layer_toolbar_height
                            .unwrap_or(TOOLBAR_RESERVE_FALLBACK),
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
                        let mut rects = Vec::with_capacity(count);
                        for d in 0..count {
                            let index = count - 1 - d;
                            let (name, visible) = &info[index];
                            self.layer_row(
                                ui,
                                index,
                                name,
                                *visible,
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
                    });
                self.layer_toolbar(ui, count, active, &mut request);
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

    /// One Layers-window row: visibility eye, letterboxed thumbnail, name.
    /// The whole strip is the interaction target: left-click selects,
    /// double-click renames, a LEFT-button drag starts the reorder session
    /// ([`Self::layers_drag_update`] decides the target after the pass), a
    /// right-click opens the context menu. The eye keeps its own click and
    /// never changes the active layer.
    #[allow(clippy::too_many_arguments)]
    fn layer_row(
        &mut self,
        ui: &mut egui::Ui,
        index: usize,
        name: &str,
        visible: bool,
        is_active: bool,
        count: usize,
        row_w: f32,
        request: &mut LayerRequest,
        rects: &mut Vec<Rect>,
    ) {
        let renaming_this = self.layer_rename.as_ref().is_some_and(|(i, _)| *i == index);
        let renaming_any = self.layer_rename.is_some();

        // The whole row renders inside its own scoped Ui pinned to the
        // strip's rect: the eye's and the rename editor's allocations
        // advance the CHILD's cursor, never the parent's — a hand-
        // positioned `allocate_rect`/`put` between rows would drag the
        // next row's position (the eye advanced the parent cursor 36 pt
        // past the row top: measured pitch 36 instead of the uniform
        // ROW_HEIGHT). The parent gets exactly one ROW_HEIGHT step.
        let strip_rect = Rect::from_min_size(ui.cursor().min, Vec2::new(row_w, ROW_HEIGHT));
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(strip_rect)
                .id_salt(("layer_row", index)),
            |ui| {
                // The full strip senses clicks AND drags (select, rename,
                // reorder); while THIS row renames it is click-only — the
                // TextEdit must own the keyboard and a drag must not
                // restart under it.
                let (rect, row) = ui.allocate_exact_size(
                    Vec2::new(row_w, ROW_HEIGHT),
                    if renaming_this {
                        Sense::click()
                    } else {
                        Sense::click_and_drag()
                    },
                );
                rects.push(rect);

                // The row background: the selection fill for the active
                // layer, the pressed fill for the row being dragged (it
                // may not be active), the plain window fill elsewhere —
                // the same color the thumbnail's corner cutters blend into
                // (see [`App::layer_thumbnail`]).
                let row_fill = if is_active {
                    ui.style().visuals.selection.bg_fill
                } else if self
                    .layer_drag
                    .as_ref()
                    .is_some_and(|drag| drag.index == index)
                {
                    ui.style().visuals.widgets.active.bg_fill
                } else {
                    ui.style().visuals.window_fill
                };
                if is_active {
                    ui.painter()
                        .rect_filled(rect, 3.0, ui.style().visuals.selection.bg_fill);
                } else if self
                    .layer_drag
                    .as_ref()
                    .is_some_and(|drag| drag.index == index)
                {
                    ui.painter()
                        .rect_filled(rect, 3.0, ui.style().visuals.widgets.active.bg_fill);
                }

                // The row's drag cursor (owner request 2026-12-15): the
                // DEFAULT arrow while hovering — no special cursor (the
                // grab hand read as a text-drag and the four-way move
                // arrows were wrong); while a session is live the POINTER
                // hand is set after the pass and wins the frame. The
                // eye's own PointingHand (below) wins over the eye.
                if !renaming_any && row.hovered() && self.layer_drag.is_none() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Default);
                }

                // Visibility eye: a filled dot when visible, a ring when
                // hidden — painted, so no font glyph is needed. Allocated
                // AFTER the strip so the eye wins the hit-test tie (the
                // later widget is topmost); its allocation only moves the
                // CHILD cursor (the scope above).
                let eye_rect = Rect::from_center_size(
                    egui::pos2(rect.left() + 6.0 + 8.0, rect.center().y),
                    Vec2::splat(16.0),
                );
                let eye = ui.allocate_rect(eye_rect, Sense::click());
                let painter = ui.painter();
                let center = eye_rect.center();
                let eye_color = if visible {
                    ui.visuals().text_color()
                } else {
                    Color32::from_gray(120)
                };
                if visible {
                    painter.circle_filled(center, 5.0, eye_color);
                } else {
                    painter.circle_stroke(center, 5.0, egui::Stroke::new(1.5, eye_color));
                }
                if eye.clicked() {
                    request.toggle = Some(index);
                }
                if eye.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                eye.on_hover_text(if visible { "Hide layer" } else { "Show layer" });

                // The thumbnail: the layer's own pixmap letterboxed into the
                // fixed 4rem × 3rem box (empty space stays transparent — the
                // row's own background shows through).
                let thumb_box = Rect::from_min_size(
                    egui::pos2(
                        rect.left() + 6.0 + 16.0 + 6.0,
                        rect.center().y - THUMB_HEIGHT / 2.0,
                    ),
                    Vec2::new(THUMB_WIDTH, THUMB_HEIGHT),
                );
                self.layer_thumbnail(ui, index, thumb_box, row_fill);

                // The name column: the rest of the strip. Painted by hand (a
                // wide clipped label — the former fixed-width column fed the
                // auto-size growth loop, see LAYERS_DEFAULT_WIDTH), the
                // inline TextEdit while renaming (its `put` advances only
                // THIS row's child cursor — see the scope above).
                let name_left = thumb_box.right() + 6.0;
                let name_w = (rect.right() - 4.0 - name_left).max(60.0);
                let name_rect = Rect::from_min_size(
                    egui::pos2(name_left, rect.top()),
                    Vec2::new(name_w, ROW_HEIGHT),
                );
                if renaming_this {
                    if let Some((_, buffer)) = self.layer_rename.as_mut() {
                        let response = ui.put(
                            name_rect,
                            egui::TextEdit::singleline(buffer)
                                .desired_width(name_w)
                                .font(egui::TextStyle::Body)
                                .id(egui::Id::unique(("layer_rename", index))),
                        );
                        // Focus the editor on the frame it appears: a fresh
                        // TextEdit is never auto-focused, so without this the
                        // typing went nowhere until a manual click.
                        if !response.has_focus() && !response.lost_focus() {
                            response.request_focus();
                        }
                        let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                        let escape = ui.input(|i| i.key_pressed(egui::Key::Escape));
                        if (response.lost_focus() && !escape) || enter {
                            request.rename_commit = Some((index, buffer.trim().to_string()));
                        }
                        if escape {
                            request.rename_cancel = true;
                        }
                        if request.rename_commit.is_some() || request.rename_cancel {
                            self.layer_rename = None;
                        }
                    }
                } else {
                    ui.painter().with_clip_rect(name_rect).text(
                        egui::pos2(name_rect.left(), name_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        name,
                        egui::TextStyle::Body.resolve(ui.style()),
                        ui.visuals().text_color(),
                    );
                }

                // Row interactions: select on click, rename on double-click,
                // the left-drag session (the PRIMARY button only — a
                // right-drag is not a reorder), the right-click context
                // menu. A rename in progress owns the row: no
                // select/rename/drag retargeting while it runs.
                if !renaming_any {
                    if row.clicked() {
                        request.select = Some(index);
                    }
                    if row.double_clicked() {
                        request.rename_start = Some(index);
                    }
                    if row.drag_started_by(egui::PointerButton::Primary)
                        && self.layer_drag.is_none()
                    {
                        self.layer_drag = Some(LayerDrag {
                            index,
                            moved: false,
                        });
                    }
                }
                // The context menu (right-click, opens at the pointer): the
                // first cut of the actions over THIS row's layer (owner
                // request 2026-12-11 — the set will grow later).
                row.context_menu(|ui| {
                    if ui.button("Rename").clicked() {
                        request.rename_start = Some(index);
                    }
                    if ui
                        .button(if visible { "Hide layer" } else { "Show layer" })
                        .clicked()
                    {
                        request.toggle = Some(index);
                    }
                    if ui
                        .add_enabled(index + 1 < count, egui::Button::new("Move to Top"))
                        .clicked()
                    {
                        request.reorder = Some((index, count - 1));
                    }
                    if ui
                        .add_enabled(index > 0, egui::Button::new("Move to Bottom"))
                        .clicked()
                    {
                        request.reorder = Some((index, 0));
                    }
                    if ui
                        .add_enabled(count > 1, egui::Button::new("Delete layer…"))
                        .clicked()
                    {
                        request.delete = Some(index);
                    }
                });
            },
        );
    }

    /// Builds/updates the cached thumbnail texture for the layer at
    /// `index` and paints it letterboxed into `box_rect` (the fitted
    /// picture centered in the box). The texture rebuilds only when the
    /// layer's (size, head node) key changes — see [`LayerThumb`].
    ///
    /// The transparency checker sits UNDER THE FITTED PICTURE ONLY (owner
    /// request 2026-12-14): the checker area follows the letterboxed canvas
    /// miniature, never the whole 4rem × 3rem box — a box-wide checker read
    /// as canvas pixels on strongly non-square canvases (200×600 / 600×200:
    /// squares painted where the canvas miniature isn't). The letterbox
    /// margins show the plain row background instead — like the name column
    /// and the rest of the window; a fully transparent layer's miniature
    /// still shows the checker through it (the picture blends over it,
    /// premultiplied source-over).
    fn layer_thumbnail(
        &mut self,
        ui: &mut egui::Ui,
        index: usize,
        box_rect: Rect,
        row_fill: Color32,
    ) {
        let Some(layer) = self.layers.layer(index) else {
            return;
        };
        let (width, height) = (layer.pixmap().width(), layer.pixmap().height());
        let key = (width, height, self.layers.layer_head(index));
        let (fw, fh) = fit_size(width, height, THUMB_WIDTH, THUMB_HEIGHT);
        let (fw, fh) = (fw.round().max(1.0), fh.round().max(1.0));

        if !self
            .layer_thumbs
            .get(index)
            .is_some_and(|slot| slot.as_ref().is_some_and(|t| t.key == key))
            && let Some(layer) = self.layers.layer(index)
        {
            let image = thumbnail_image(layer.pixmap(), fw as u32, fh as u32);
            if let Some(t) = self.layer_thumbs[index].as_mut() {
                t.key = key;
                t.tex.set(image, TextureOptions::LINEAR);
            } else {
                let tex = ui.ctx().load_texture(
                    format!("layers_thumbnail_{index}"),
                    image,
                    TextureOptions::LINEAR,
                );
                self.layer_thumbs[index] = Some(LayerThumb { key, tex });
            }
        }

        // The fitted picture's rect: the canvas miniature inside the box —
        // BOTH the checker (below) and the picture itself cover exactly
        // this rect, 1:1 (the texture is built at exactly the fitted size).
        // Snapped to physical pixels: the hard-edged meshes below (the
        // cutters, the border ring) and the picture must share ONE rect —
        // a fractional edge would leave half-covered pixel columns.
        let fitted = Rect::from_center_size(box_rect.center(), Vec2::new(fw, fh))
            .round_to_pixels(ui.pixels_per_point());

        // The transparency checker under the CANVAS MINIATURE ONLY (owner
        // request 2026-12-14 — the letterbox margins stay the plain row
        // background; see this method's doc comment). The fully transparent
        // layer's miniature stays readable — the checker shows through it
        // (the picture blends over it, premultiplied source-over).
        let (base, alt) = checker_colors(ui);
        ui.painter().add(egui::Shape::Vec(checker_shapes(
            fitted,
            CHECKER_SQUARE_PT,
            base,
            alt,
        )));

        // The fitted picture over the checker.
        if let Some(t) = self.layer_thumbs[index].as_ref() {
            egui::Image::new((t.tex.id(), Vec2::new(fw, fh))).paint_at(ui, fitted);
        }

        // The corner CUTTERS (owner bug report 2026-12-14, hard-edged
        // since the follow-up round 2026-12-15): the content (checker +
        // picture) is square, the border rounds its corners — the tips
        // between the arc and the square corner stay content-colored and
        // on light miniatures they read as stray pixels past the border.
        // The cutters paint those tips in the row's own background color
        // (the fill above), so the miniature reads as rounded in BOTH
        // themes. Plain triangles — the former feathered `PathShape`
        // left the border band partially covered and the content bled
        // through (the egui quirk file).
        ui.painter().add(egui::Shape::mesh(miniature_corner_cutters(
            fitted,
            MINIATURE_CORNER_RADIUS,
            row_fill,
        )));

        // The thin rounded border OVER the miniature (owner request
        // 2026-12-14, a hard-edged mesh since the follow-up round
        // 2026-12-15): the canvas miniature reads as a bounded picture
        // against the letterbox margins — 1 pt, the theme's quiet
        // non-interactive stroke color, [`MINIATURE_CORNER_RADIUS`]
        // rounded corners, drawn INSIDE the rect so it never spills into
        // the margins. The former anti-aliased `rect_stroke` rendered a
        // ~50 %-alpha arc (the 1-pt-stroke quirk) and the content bled
        // through it at every corner — the mesh ring is full-alpha
        // everywhere.
        let border = ui.style().visuals.widgets.noninteractive.bg_stroke;
        ui.painter().add(egui::Shape::mesh(miniature_border_ring(
            fitted,
            MINIATURE_CORNER_RADIUS,
            border.width,
            border.color,
        )));
    }

    /// Paints the drag's insertion indicators (owner request 2026-12-14,
    /// the clamp PAIR from 2026-12-15): paint-only accent lines with NO
    /// layout height — the rows never shift for them (no jitter). The
    /// FIRST line rides the hovered display row's TOP edge — the boundary
    /// the dragged layer lands at; the SECOND rides the DRAGGED row's
    /// BOTTOM edge, so the dragged layer sits visually clamped between
    /// its own two lines (the top line follows the live swaps while the
    /// bottom one pins the row itself). Painted AFTER the rows through
    /// the SAME painter. No drag session, or the pointer outside the
    /// viewport or the list = no paint at all.
    fn paint_drag_insertion_line(&self, ui: &egui::Ui, rects: &[Rect]) {
        let Some(drag) = self.layer_drag.as_ref() else {
            return;
        };
        let Some(first) = rects.first() else {
            return;
        };
        let Some(pos) = ui.ctx().input(|i| i.pointer.latest_pos()) else {
            return;
        };
        if !ui.clip_rect().contains(pos) {
            return;
        }
        let count = rects.len();
        // The lines ride the SELECTION STROKE color — the theme pairs it
        // with the selection fill as its contrast partner, so a line
        // stays distinct from the selection fill of a neighboring ACTIVE
        // row in BOTH themes (a selection-colored line would merge into
        // the selected row right above it — caught by the 2026-12-14
        // headless probe).
        let color = ui.style().visuals.selection.stroke.color;
        let mut shapes = Vec::new();
        if let Some(d) = display_row_at(first.top(), pos.y, count) {
            shapes.extend(insertion_indicator_shapes(
                first.left(),
                first.right(),
                insertion_line_y(first.top(), d),
                color,
            ));
        }
        // The dragged row's bottom edge — the second line of the clamp
        // pair. The dragged layer may be scrolled out of the viewport:
        // the viewport-clipped painter paints nothing then.
        let dragged = count - 1 - drag.index;
        shapes.extend(insertion_indicator_shapes(
            first.left(),
            first.right(),
            insertion_line_y(first.top(), dragged + 1),
            color,
        ));
        if !shapes.is_empty() {
            ui.painter().add(egui::Shape::Vec(shapes));
        }
    }

    /// The bottom toolbar (owner request 2026-12-11): `+` adds a layer,
    /// `×` deletes the ACTIVE layer (the same confirm dialog as the former
    /// per-row ×), ▲/▼ move the ACTIVE layer — the per-row ×/▲/▼ are gone.
    /// The toolbar's full height reserve (its own rect plus the one
    /// item-spacing gap above it) is recorded for the NEXT frame's
    /// user-mode scroll cap ([`TOOLBAR_RESERVE_FALLBACK`]): the list
    /// viewport may never eat this room, or egui's `Resize` grows the
    /// window every frame forever (the owner's re-expansion bug).
    fn layer_toolbar(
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

    /// The post-pass drag-reorder step (owner request 2026-12-11): the
    /// dragged row follows the pointer LIVE — each frame the pointer sits
    /// over another row's rect, the layer steps there. Ends when a pointer
    /// button comes up. Also decides the edge-autoscroll step (owner
    /// request 2026-12-15) the NEXT frame's scroll applies.
    fn layers_drag_update(&mut self, ctx: &Context, request: &mut LayerRequest) {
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
    fn apply_layer_request(&mut self, request: LayerRequest) {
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
    fn add_layer(&mut self) {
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
    fn remove_layer_confirmed(&mut self, index: usize) {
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

/// The checker's square side in points (the §3.11 rem convention minus a
/// quarter: 16 pt / 4).
const CHECKER_SQUARE_PT: f32 = 4.0;

/// The Layers list's viewport height cap (owner request 2026-12-14): the
/// designed [`LIST_ROWS_VISIBLE`] rows, never taller than half the screen
/// height. The [`egui::ScrollArea`] shrinks BELOW this cap to the content
/// on its own (the y auto-shrink) — a list that fits keeps its natural
/// height instead of stretching to the cap, and the window hugs its
/// content every frame (the Resize content-hug rule,
/// `docs/agents/egui-quirks.md`). Pure — testable without a UI.
fn layers_list_max_height(screen_height: f32) -> f32 {
    (LIST_ROWS_VISIBLE * ROW_HEIGHT).min(0.5 * screen_height)
}

/// The list's `max_height` for one frame (owner request 2026-12-15): in
/// AUTO mode (no user height drag yet) the designed cap applies and the
/// window hugs its content; in USER mode the viewport fills the offered
/// height MINUS the toolbar's reserve — the reserve is what keeps egui's
/// `Resize` from remeasuring a taller content every frame and growing the
/// window forever (the owner's re-expansion bug; the quirk lives in
/// `docs/agents/egui-quirks.md`). Pure — testable without a UI.
fn layers_scroll_max_height(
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
fn drag_scroll_step(pointer_y: f32, viewport: Rect, margin: f32, speed: f32) -> f32 {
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
fn layers_window_edge_ids() -> (egui::Id, egui::Id) {
    let root = egui::Id::unique(egui::LayerId::new(egui::Order::Middle, layers_window_id()))
        .with("edge_drag");
    (root.with("top"), root.with("bottom"))
}

/// Which vertical resize edge the user is dragging (owner bug report
/// 2026-12-15 — the dragged edge must follow the pointer, which egui's
/// pivot re-anchor alone does not do).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HeightDragEdge {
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
fn height_drag_pivot_y(ctx: &Context, drag: &LayerHeightDrag, final_frame: bool) -> f32 {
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
fn layers_window_height_drag_edge(ctx: &Context) -> Option<HeightDragEdge> {
    let (top, bottom) = layers_window_edge_ids();
    if ctx.read_response(top).is_some_and(|r| r.dragged()) {
        Some(HeightDragEdge::Top)
    } else if ctx.read_response(bottom).is_some_and(|r| r.dragged()) {
        Some(HeightDragEdge::Bottom)
    } else {
        None
    }
}

/// One corner arc sampled from `start_angle` to `end_angle` (radians,
/// screen convention: +y points down, so 180°→270° is the top-left arc).
/// Pure.
fn arc_points(
    center: egui::Pos2,
    radius: f32,
    start_angle: f32,
    end_angle: f32,
) -> Vec<egui::Pos2> {
    (0..=MINIATURE_ARC_SAMPLES)
        .map(|i| {
            let a =
                start_angle + (end_angle - start_angle) * (i as f32 / MINIATURE_ARC_SAMPLES as f32);
            egui::pos2(center.x + radius * a.cos(), center.y + radius * a.sin())
        })
        .collect()
}

/// The top-left corner arc's center of a rounded rect with corner radius
/// `radius` (the concentric-anchor fact the border ring relies on: the
/// inner outline's arc centers coincide with the outer ones). Pure.
fn corner_arc_center(corner: egui::Pos2, dir: egui::Vec2, radius: f32) -> egui::Pos2 {
    egui::pos2(corner.x + dir.x * radius, corner.y + dir.y * radius)
}

/// The miniature's corner CUTTERS (owner bug report 2026-12-14, rebuilt
/// 2026-12-15): the miniature's content (checker + picture) paints SQUARE
/// while the border rounds its corners at `radius` — the region between
/// the border's outer arc and the square corner tip stays content-colored,
/// and on light miniatures (an opaque white layer, the light checker
/// squares) the tips read as stray pixels past the border. One polygon
/// per corner paints that region in the row's own background color,
/// cutting the tips back to the arc. The polygons are a HARD-EDGED MESH
/// (plain triangles, no epaint anti-aliasing): the former `PathShape`
/// fill feathered 1 pt INWARD from its boundary, leaving the border band
/// partially uncovered — with the border's own arc rendering at ~50 %
/// alpha (the 1-pt-stroke quirk in `docs/agents/egui-quirks.md`) the
/// content bled through and the owner still saw stray pixels. Each
/// polygon's straight edges sit [`CUTTER_PAD_PT`] OUTSIDE the rect (plain
/// row background there). Pure — testable without a UI.
fn miniature_corner_cutters(fitted: Rect, radius: f32, color: Color32) -> egui::Mesh {
    // egui clamps a rounded rect's radius to half its shortest side —
    // the cutters follow, and skip entirely when nothing sticks out.
    let radius = radius.min(0.5 * fitted.width()).min(0.5 * fitted.height());
    let mut mesh = egui::Mesh::default();
    if radius < 0.5 {
        return mesh;
    }
    // (corner, inward direction, arc start/end angle) per corner — the
    // same arc samples the border ring's outer outline uses, so the two
    // meshes tile without a seam.
    let half_pi = core::f32::consts::FRAC_PI_2;
    let corners = [
        (
            fitted.left_top(),
            egui::vec2(1.0, 1.0),
            core::f32::consts::PI,
            1.5 * core::f32::consts::PI,
        ),
        (
            fitted.right_top(),
            egui::vec2(-1.0, 1.0),
            1.5 * core::f32::consts::PI,
            2.0 * core::f32::consts::PI,
        ),
        (fitted.right_bottom(), egui::vec2(-1.0, -1.0), 0.0, half_pi),
        (
            fitted.left_bottom(),
            egui::vec2(1.0, -1.0),
            half_pi,
            core::f32::consts::PI,
        ),
    ];
    for (corner, dir, start_angle, end_angle) in corners {
        let center = corner_arc_center(corner, dir, radius);
        let arc = arc_points(center, radius, start_angle, end_angle);
        // The polygon: a point outside the corner, along the outside of
        // one edge to the arc's start, the arc samples, along the outside
        // of the other edge, close. Star-shaped from the first point —
        // the fan covers it exactly.
        let mut points = vec![egui::pos2(
            corner.x - dir.x * CUTTER_PAD_PT,
            corner.y - dir.y * CUTTER_PAD_PT,
        )];
        points.push(egui::pos2(corner.x - dir.x * CUTTER_PAD_PT, arc[0].y));
        let arc_last = arc[arc.len() - 1];
        points.extend(arc);
        points.push(egui::pos2(arc_last.x, corner.y - dir.y * CUTTER_PAD_PT));
        let first = mesh.vertices.len() as u32;
        for &point in &points {
            mesh.colored_vertex(point, color);
        }
        let n = points.len() as u32;
        for i in 1..n - 1 {
            mesh.add_triangle(first, first + i, first + i + 1);
        }
    }
    mesh
}

/// The miniature's border RING (owner request 2026-12-14, rebuilt
/// 2026-12-15): the thin rounded border over the canvas miniature — the
/// band between the rect's rounded outer outline and the same outline
/// inset by `width` (a concentric 1 pt annulus; the inner arc's center
/// coincides with the outer one's). A HARD-EDGED MESH, full alpha
/// everywhere: the former `rect_stroke` rendered a ~50 %-alpha arc (a
/// 1 pt stroke is one feathering width wide — epaint paints it as a
/// triangular ridge that pixel-aligns on the straight edges but stays
/// soft on the curve; the quirk lives in `docs/agents/egui-quirks.md`),
/// and the content bled through it at every corner. Pure — testable
/// without a UI.
fn miniature_border_ring(fitted: Rect, radius: f32, width: f32, color: Color32) -> egui::Mesh {
    let mut mesh = egui::Mesh::default();
    // egui clamps a rounded rect's radius to half its shortest side —
    // the ring follows.
    let radius = radius.min(0.5 * fitted.width()).min(0.5 * fitted.height());
    if radius < 0.5 || width <= 0.0 {
        return mesh;
    }
    let inner_radius = (radius - width).max(0.0);
    // The two concentric outlines, sampled clockwise with the SAME
    // per-corner sample count (the inner rect is `width` smaller on every
    // side, so its arcs share the outer arcs' centers).
    let outer = rounded_rect_outline(fitted, radius);
    let inner = rounded_rect_outline(fitted.shrink(width), inner_radius);
    if outer.len() != inner.len() || outer.len() < 2 {
        return mesh;
    }
    let first = mesh.vertices.len() as u32;
    for &point in &outer {
        mesh.colored_vertex(point, color);
    }
    let inner_base = mesh.vertices.len() as u32;
    for &point in &inner {
        mesh.colored_vertex(point, color);
    }
    let n = outer.len() as u32;
    for i in 0..n {
        let j = (i + 1) % n;
        mesh.add_triangle(first + i, first + j, inner_base + j);
        mesh.add_triangle(first + i, inner_base + j, inner_base + i);
    }
    mesh
}

/// The clockwise outline of a rounded rect: per corner the arc samples
/// ([`arc_points`], 180°→270°→360°→0°→90°→180° around the four corner
/// centers), joined by the straight edges. The last point does NOT repeat
/// the first. Pure.
fn rounded_rect_outline(rect: Rect, radius: f32) -> Vec<egui::Pos2> {
    if radius < 0.5 {
        return vec![
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
        ];
    }
    let pi = core::f32::consts::PI;
    let half_pi = core::f32::consts::FRAC_PI_2;
    let mut points = Vec::with_capacity(4 * (MINIATURE_ARC_SAMPLES + 1));
    // Top-left arc: from the left edge to the top edge.
    let tl = corner_arc_center(rect.left_top(), egui::vec2(1.0, 1.0), radius);
    points.extend(arc_points(tl, radius, pi, 1.5 * pi));
    // Top-right arc: from the top edge to the right edge.
    let tr = corner_arc_center(rect.right_top(), egui::vec2(-1.0, 1.0), radius);
    points.extend(arc_points(tr, radius, 1.5 * pi, 2.0 * pi));
    // Bottom-right arc: from the right edge to the bottom edge.
    let br = corner_arc_center(rect.right_bottom(), egui::vec2(-1.0, -1.0), radius);
    points.extend(arc_points(br, radius, 0.0, half_pi));
    // Bottom-left arc: from the bottom edge to the left edge.
    let bl = corner_arc_center(rect.left_bottom(), egui::vec2(1.0, -1.0), radius);
    points.extend(arc_points(bl, radius, half_pi, pi));
    points
}

/// The insertion line's y for display row `d`: the row's TOP edge (the
/// rows pitch [`ROW_HEIGHT`] from `list_top`; display row 0 is the top of
/// the list). Pure — testable without a UI.
fn insertion_line_y(list_top: f32, d: usize) -> f32 {
    list_top + d as f32 * ROW_HEIGHT
}

/// The insertion indicator's paint-only shapes (owner request 2026-12-14):
/// a 2 pt accent line across the row strip at `line_y` plus a 4 pt
/// triangular cap at each end pointing inward. Pure — testable without a
/// UI.
fn insertion_indicator_shapes(
    left: f32,
    right: f32,
    line_y: f32,
    color: Color32,
) -> Vec<egui::Shape> {
    let mut shapes = vec![egui::Shape::line_segment(
        [egui::pos2(left, line_y), egui::pos2(right, line_y)],
        egui::Stroke::new(2.0, color),
    )];
    let half = 3.0;
    let tip = 4.0;
    shapes.push(egui::Shape::convex_polygon(
        vec![
            egui::pos2(left, line_y - half),
            egui::pos2(left, line_y + half),
            egui::pos2(left + tip, line_y),
        ],
        color,
        egui::Stroke::NONE,
    ));
    shapes.push(egui::Shape::convex_polygon(
        vec![
            egui::pos2(right, line_y - half),
            egui::pos2(right, line_y + half),
            egui::pos2(right - tip, line_y),
        ],
        color,
        egui::Stroke::NONE,
    ));
    shapes
}

/// The checker shapes covering `area` EXACTLY — the fitted canvas
/// miniature's rect, never more (owner request 2026-12-14): `sq`-pt
/// squares tiled from the area's top-left corner, the edge tiles clipped
/// to the area, alternating the two tones. Pure — testable without a UI.
fn checker_shapes(area: Rect, sq: f32, base: Color32, alt: Color32) -> Vec<egui::Shape> {
    if area.width() <= 0.0 || area.height() <= 0.0 || sq <= 0.0 {
        return Vec::new();
    }
    let cols = (area.width() / sq).ceil() as i32;
    let rows = (area.height() / sq).ceil() as i32;
    let mut squares = Vec::with_capacity((cols * rows).max(0) as usize);
    for r in 0..rows {
        for c in 0..cols {
            let tl = egui::pos2(
                (area.left() + c as f32 * sq).min(area.right()),
                (area.top() + r as f32 * sq).min(area.bottom()),
            );
            let br = egui::pos2(
                (tl.x + sq).min(area.right()),
                (tl.y + sq).min(area.bottom()),
            );
            let color = if (r + c) % 2 == 0 { base } else { alt };
            squares.push(egui::Shape::rect_filled(
                Rect::from_two_pos(tl, br),
                0.0,
                color,
            ));
        }
    }
    squares
}

/// The two checker tones under a thumbnail: the theme's extreme
/// background plus one step of gray toward the middle — a visible but
/// quiet checker in BOTH themes (a light theme's near-white base steps
/// darker, a dark theme's near-black base steps lighter).
fn checker_colors(ui: &egui::Ui) -> (Color32, Color32) {
    let base = ui.visuals().extreme_bg_color;
    (base, checker_alt(base))
}

/// The second checker tone for a base gray (see [`checker_colors`]).
fn checker_alt(base: Color32) -> Color32 {
    let gray = ((base.r() as u16 + base.g() as u16 + base.b() as u16) / 3).clamp(8, 247);
    let step = if gray >= 128 { -24 } else { 24 };
    Color32::from_gray((gray as i16 + step).clamp(0, 255) as u8)
}

/// Fits a `width×height` picture inside a `box_w×box_h` rectangle
/// preserving the aspect ratio (the letterbox rule, owner request
/// 2026-12-11): the scale is the SMALLER axis ratio, so the fitted picture
/// touches one axis exactly and never exceeds either. Both fitted
/// dimensions come back integral (≥ 1) — the texture is built at exactly
/// this size and painted 1:1.
fn fit_size(width: u32, height: u32, box_w: f32, box_h: f32) -> (f32, f32) {
    let (w, h) = (width as f32, height as f32);
    let scale = (box_w / w).min(box_h / h);
    let fw = (w * scale).round().max(1.0).min(box_w);
    let fh = (h * scale).round().max(1.0).min(box_h);
    (fw, fh)
}

/// The source-pixel ranges of one axis for a `src → dst` resample: an
/// exact CEIL-TILED box average when shrinking (every source pixel is
/// counted exactly once — the boxes tile `[0, src)` edge to edge), a
/// center-nearest pick when growing (each target pixel samples the source
/// pixel at its center — thumbnails of tiny canvases read like the zoomed
/// canvas).
fn axis_boxes(src: u32, dst: u32) -> Vec<(u32, u32)> {
    if dst == 0 {
        return Vec::new();
    }
    if dst >= src {
        (0..dst)
            .map(|t| ((2 * t + 1) * src / (2 * dst), 1))
            .collect()
    } else {
        (0..dst)
            .map(|t| {
                let start = (t * src).div_ceil(dst); // ceil(t·src/dst)
                let end = ((t + 1) * src).div_ceil(dst); // ceil((t+1)·src/dst)
                (start, (end - start).max(1))
            })
            .collect()
    }
}

/// Box-average resample of a premultiplied pixmap into an
/// `fitted_w×fitted_h` [`egui::ColorImage`]. Premultiplied averaging is
/// the correct alpha-preserving filter: the average of premultiplied
/// samples IS the premultiplied average of the composited result (no
/// straight-alpha conversion, no halo at the transparent edges).
fn thumbnail_image(pixmap: &tiny_skia::Pixmap, fitted_w: u32, fitted_h: u32) -> egui::ColorImage {
    let (sw, sh) = (pixmap.width(), pixmap.height());
    let src = pixmap.data();
    let xs = axis_boxes(sw, fitted_w);
    let ys = axis_boxes(sh, fitted_h);
    let mut bytes = Vec::with_capacity((fitted_w * fitted_h * 4) as usize);
    for &(y0, yh) in &ys {
        for &(x0, xw) in &xs {
            let area = (xw * yh) as u64;
            let (mut r, mut g, mut b, mut a) = (0u64, 0u64, 0u64, 0u64);
            for y in y0..y0 + yh {
                let row = (y * sw) as usize * 4;
                for x in x0..x0 + xw {
                    let i = row + x as usize * 4;
                    r += src[i] as u64;
                    g += src[i + 1] as u64;
                    b += src[i + 2] as u64;
                    a += src[i + 3] as u64;
                }
            }
            bytes.push((r / area) as u8);
            bytes.push((g / area) as u8);
            bytes.push((b / area) as u8);
            bytes.push((a / area) as u8);
        }
    }
    egui::ColorImage::from_rgba_premultiplied([fitted_w as usize, fitted_h as usize], &bytes)
}

/// The DISPLAY row under a pointer y: rows pitch [`ROW_HEIGHT`] from
/// `list_top`, display row 0 is the top of the list (= the LAST stack
/// index). None above or below the list.
fn display_row_at(list_top: f32, y: f32, count: usize) -> Option<usize> {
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

#[cfg(test)]
mod tests;
