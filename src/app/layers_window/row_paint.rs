//! The Layers window's ROW painting: the layer rows (eye, letterboxed
//! thumbnail slot, the name, the selection fill, the inline rename), the
//! canvas-size PSEUDO-ROW at the list's very bottom (owner request
//! 2026-12-16 — a pinned, text-only, unmovable row that opens the same
//! "Resize Canvas" dialog as the Canvas menu; selectable since owner
//! request 2026-12-17 — a single LMB click highlights the row like a
//! layer and hands the history machinery to the canvas, while the
//! paint-active layer's row reads the SECONDARY still-drawable fill so
//! the "can still draw on it" state stays visible) and the drag's
//! paint-only insertion indicator (the hovered row's top edge plus the
//! dragged row's bottom edge — the clamp pair, owner request 2026-12-14).
//! Pure code motion out of the parent (the file-guard split).

use super::super::App;
use super::viewport::display_row_at;
use super::{
    CANVAS_ROW_HEIGHT, EYE_LEFT_MARGIN, EYE_SIZE, LayerDrag, LayerRequest, NAME_BAND_H,
    OPACITY_SLIDER_TOOLTIP, ROW_HEIGHT, THUMB_HEIGHT, THUMB_LEFT_INSET, THUMB_WIDTH,
};
use eframe::egui;
use eframe::egui::{Color32, Rect, Sense, Vec2};

/// The insertion line's y for display row `d`: the row's TOP edge (the
/// rows pitch [`ROW_HEIGHT`] from `list_top`; display row 0 is the top of
/// the list). Pure — testable without a UI.
pub(super) fn insertion_line_y(list_top: f32, d: usize) -> f32 {
    list_top + d as f32 * ROW_HEIGHT
}

/// The insertion indicator's paint-only shapes (owner request 2026-12-14):
/// a 2 pt accent line across the row strip at `line_y` plus a 4 pt
/// triangular cap at each end pointing inward. Pure — testable without a
/// UI.
pub(super) fn insertion_indicator_shapes(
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

/// The canvas-size pseudo-row's text (owner request 2026-12-16): WHAT
/// the row is plus the CURRENT canvas size — the only content the row
/// carries (no thumbnail, no eye, no editable name). Pure — testable
/// without a UI.
pub(super) fn canvas_row_label(width: u32, height: u32) -> String {
    format!("Canvas size: {width} × {height}")
}

/// The STILL-DRAWABLE fill of the paint-active layer's row while the
/// canvas-size pseudo-row holds the Layers window's selection (owner
/// request 2026-12-17: "сделаем его явно видимым что он всё ещё доступен
/// для рисования, но нужно сделать это другим цветом, каким нибудь
/// второстепенным цветом") — the selection fill at HALF its alpha: the
/// same hue family (a secondary weight of the theme's own selection
/// color, no hand-picked constant to carry through theme changes),
/// clearly DIFFERENT from the primary fill the pseudo-row paints, and
/// still clearly visible in BOTH themes — egui's selection fills are
/// opaque, so the halved one reads as a tinted strip against the plain
/// window fill (dark: the teal over the gray window; light: the light
/// blue over the near-white one) and stays distinct from the dragged
/// row's pressed gray too. Pure — testable without a UI.
pub(super) fn drawable_row_fill(selection: Color32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        selection.r(),
        selection.g(),
        selection.b(),
        selection.a() / 2,
    )
}

/// Stable response id of the canvas-size pseudo-row's strip: the row's
/// interaction response is a TWIN ([`egui::Ui::interact`]) over the strip's
/// allocated rect so the id stays deterministic across frames — the tests
/// read the painted rect back through `ctx.read_response` (the layout
/// places the row after the scroll, where no row-rect list tracks it).
pub(super) fn canvas_row_strip_id() -> egui::Id {
    egui::Id::unique("canvas_size_row_strip")
}

/// The name column's LEFT edge inside a row: the thumbnail box's right
/// edge plus a 6 pt gap. Pure — testable without a UI, and the
/// transparency slider shares it (the same column).
pub(super) fn name_column_left(row_left: f32) -> f32 {
    row_left + THUMB_LEFT_INSET + THUMB_WIDTH + 6.0
}

/// The name field's width inside a row (the former inline math of the
/// name label, named): the row's right edge minus a 4 pt inset, never
/// below 60 pt. Pure — the transparency slider's "the same width as the
/// name field" law (owner request 2026-12-18) reads exactly this.
pub(super) fn name_column_width(row: Rect) -> f32 {
    (row.right() - 4.0 - name_column_left(row.left())).max(60.0)
}

/// The transparency slider's rect inside a row (owner request
/// 2026-12-18): BELOW the name band — it starts at [`NAME_BAND_H`] and
/// owns the row's remainder — and exactly the NAME FIELD's width
/// ([`name_column_width`]). The band is taller than the 18-pt slider
/// itself; `Ui::put` centers the widget inside. Pure — testable without
/// a UI.
pub(super) fn opacity_slider_rect(row: Rect) -> Rect {
    Rect::from_min_size(
        egui::pos2(name_column_left(row.left()), row.top() + NAME_BAND_H),
        Vec2::new(name_column_width(row), row.height() - NAME_BAND_H),
    )
}

impl App {
    /// One Layers-window row: visibility eye, letterboxed thumbnail, the
    /// name with the layer's transparency slider below it (owner request
    /// 2026-12-18 — the slider is the name field's width, 0..=100, no
    /// labels, the hover tooltip names it). The whole strip is the
    /// interaction target: left-click selects, double-click renames, a
    /// LEFT-button drag starts the reorder session
    /// ([`Self::layers_drag_update`] decides the target after the pass),
    /// a right-click opens the context menu. The eye and the slider keep
    /// their own clicks and never change the active layer.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn layer_row(
        &mut self,
        ui: &mut egui::Ui,
        index: usize,
        name: &str,
        visible: bool,
        opacity: u8,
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

                // The row background: the SELECTION fill for the active
                // layer — or the SECONDARY still-drawable fill while the
                // canvas-size pseudo-row holds the selection (owner request
                // 2026-12-17: the paint-active layer keeps writing, and its
                // row makes that state visible in a dimmed selection tint
                // instead of losing the highlight entirely) — the pressed
                // fill for the row being dragged (it may not be active),
                // the plain window fill elsewhere — the same color the
                // thumbnail's corner cutters blend into (see
                // [`App::layer_thumbnail`]).
                let row_fill = if is_active && self.canvas_row_selected {
                    drawable_row_fill(ui.style().visuals.selection.bg_fill)
                } else if is_active {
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
                    ui.painter().rect_filled(rect, 3.0, row_fill);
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
                // CHILD cursor (the scope above). The eye sits centered in
                // its [`EYE_SIZE`] square after the [`EYE_LEFT_MARGIN`].
                let eye_rect = Rect::from_center_size(
                    egui::pos2(
                        rect.left() + EYE_LEFT_MARGIN + EYE_SIZE / 2.0,
                        rect.center().y,
                    ),
                    Vec2::splat(EYE_SIZE),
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
                // row's own background shows through). The box starts at the
                // row's content column ([`THUMB_LEFT_INSET`]) — the x the
                // canvas-size pseudo-row's text aligns to.
                let thumb_box = Rect::from_min_size(
                    egui::pos2(
                        rect.left() + THUMB_LEFT_INSET,
                        rect.center().y - THUMB_HEIGHT / 2.0,
                    ),
                    Vec2::new(THUMB_WIDTH, THUMB_HEIGHT),
                );
                self.layer_thumbnail(ui, index, thumb_box, row_fill);

                // The name column: the rest of the strip. Painted by hand (a
                // wide clipped label — the former fixed-width column fed the
                // auto-size growth loop, see LAYERS_DEFAULT_WIDTH), the
                // inline TextEdit while renaming (its `put` advances only
                // THIS row's child cursor — see the scope above). Since
                // owner request 2026-12-18 the column stacks TWO bands: the
                // name occupies the TOP half, the transparency slider the
                // bottom ([`opacity_slider_rect`]).
                let name_left = name_column_left(rect.left());
                let name_w = name_column_width(rect);
                let name_rect = Rect::from_min_size(
                    egui::pos2(name_left, rect.top()),
                    Vec2::new(name_w, NAME_BAND_H),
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

                // The layer's TRANSPARENCY slider (owner request
                // 2026-12-18): below the name, the NAME FIELD's exact width
                // ([`opacity_slider_rect`]), range 0..=100, no labels of
                // its own (no value shown, no caption — the Tolerance
                // slider's `show_value(false)` convention) — the hover
                // tooltip names it instead. Allocated after the strip so
                // IT wins the hit test over the row (the eye's rule): a
                // slider drag never starts a row reorder, a slider click
                // never selects or renames the row. The value edits the
                // layer's opacity (display state, not history — the model's
                // law): `changed` reports through the request and the
                // post-pass application re-blends the composite.
                let mut opacity_value = opacity;
                let slider = ui.put(
                    opacity_slider_rect(rect),
                    egui::Slider::new(&mut opacity_value, 0..=100).show_value(false),
                );
                if slider.changed() {
                    request.opacity = Some((index, opacity_value));
                }
                slider.on_hover_text(OPACITY_SLIDER_TOOLTIP);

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
    /// The canvas-size PSEUDO-ROW (owner request 2026-12-16; AFTER the
    /// scroll since the same request's rework): the list's pinned footer —
    /// the canvas itself, never a layer, always on screen (a resize is one
    /// click away however long the list is). It carries NO eye and NO
    /// thumbnail, only the text [`canvas_row_label`] (what the row is +
    /// the CURRENT canvas size, read from the size model), starting at the
    /// row's content column ([`THUMB_LEFT_INSET`] — the same x the
    /// regular rows' previews start at) and CENTERED vertically. The row
    /// is PINNED and inert toward the stack: it never starts a drag
    /// session and cannot be renamed — no rename path exists for it (its
    /// menu has no Rename item, the double-click opens the resize dialog,
    /// and it can never become the ACTIVE layer, so F2 §3.9 cannot reach
    /// it either). Since owner request 2026-12-17 a single left-click
    /// SELECTS the row (the selection is exclusive: the fill covers the
    /// strip and the active layer's row loses the PRIMARY fill while the
    /// row holds the selection — [`App::canvas_row_selected`]; the
    /// paint-active layer itself stays untouched, and any layer-row click
    /// hands the selection back). While selected the row reads "like a
    /// layer" the same primary fill, and the still-drawable active
    /// layer's row reads the SECONDARY [`drawable_row_fill`] tint instead
    /// — owner request 2026-12-17 keeps the "can still draw here" state
    /// visible. A double-click opens the
    /// SAME Resize Canvas dialog the Canvas menu opens (§3.8,
    /// [`App::open_resize_dialog`]) — and selects the row too, exactly
    /// like a layer row's double-click selects first; the context menu's
    /// "Resize Canvas…" item opens the same dialog and the "History
    /// Tree" item opens the canvas's personal, resize-only History Tree
    /// window ([`App::open_canvas_tree_window`]).
    pub(super) fn canvas_size_row(
        &mut self,
        ui: &mut egui::Ui,
        row_w: f32,
        request: &mut LayerRequest,
    ) {
        let strip_rect = Rect::from_min_size(ui.cursor().min, Vec2::new(row_w, CANVAS_ROW_HEIGHT));
        // The strip's allocation advances the cursor (the toolbar lands
        // below); the interaction runs through the TWIN response with the
        // stable id ([`canvas_row_strip_id`]) — the later widget wins the
        // hit test, like the rows' eyes do.
        ui.allocate_exact_size(Vec2::new(row_w, CANVAS_ROW_HEIGHT), Sense::click());
        let row = ui.interact(strip_rect, canvas_row_strip_id(), Sense::click());
        // The row's fill: the SELECTION fill while the row holds the
        // Layers window's selection (owner request 2026-12-17 — the row
        // highlights "like a layer"), the plain window fill otherwise;
        // never the pressed fill (no drag session can ride it).
        if self.canvas_row_selected {
            ui.painter()
                .rect_filled(strip_rect, 3.0, ui.style().visuals.selection.bg_fill);
        }
        if row.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Default);
        }
        // The text: at the content column, vertically centered —
        // hand-painted like the layer names (a clipped label). It reads
        // the LIVE model size (the canvas tree's head), so it follows a
        // resize AND a history jump in the same frame.
        let (width, height) = self.layers.canvas_size();
        ui.painter().with_clip_rect(strip_rect).text(
            egui::pos2(strip_rect.left() + THUMB_LEFT_INSET, strip_rect.center().y),
            egui::Align2::LEFT_CENTER,
            canvas_row_label(width, height),
            egui::TextStyle::Body.resolve(ui.style()),
            ui.visuals().text_color(),
        );
        // A single left-click SELECTS the row (owner request 2026-12-17):
        // the highlight lands here, the MAIN History Tree window turns to
        // the canvas's tree and undo/redo step the canvas tree. A
        // double-click ALSO fires the click (like every layer row — the
        // first click of the pair selects), so the dialog opens onto the
        // selected row.
        if row.clicked() {
            request.select_canvas = true;
        }
        // Double-click opens the SAME Resize Canvas dialog the
        // Canvas menu opens (owner request 2026-12-16).
        if row.double_clicked() {
            request.resize_canvas = true;
        }
        // The context menu: the resize dialog (the double-click's item)
        // plus the canvas's own History Tree window. No Rename (the row's
        // text is not a layer name), no Show/Hide, no Move (the row is
        // pinned), no Delete.
        row.context_menu(|ui| {
            if ui.button("Resize Canvas…").clicked() {
                request.resize_canvas = true;
            }
            if ui.button("History Tree").clicked() {
                request.canvas_history = true;
            }
        });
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
    pub(super) fn paint_drag_insertion_line(&self, ui: &egui::Ui, rects: &[Rect]) {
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
}
