//! The graph painter of the "History Tree" windows: branch rails, fork
//! connectors, dots, labels and the color chip — one row per action,
//! exactly one text line tall. Since owner request 2026-11-13 the row's
//! DOT is interactive: a LEFT click on it (the hit area is the dot plus a
//! small margin — never the label) asks for a head jump, returned to the
//! caller as [`NodeId`]. The chip is one fill for a single-color gesture
//! and splits into outline|fill halves when the gesture used both colors
//! (a Shape commit with the Fill+Outline paint on — owner request
//! 2026-11-16; the explicit third radio choice since 2026-11-20).
//!
//! The scroll PINS are not here: since the owner's 2026-12-17 cosmetic
//! round they run through the ScrollArea builder's per-axis offset
//! setters in the parent module (egui's `scroll_to_me_animation` applies
//! one align to BOTH axes and used to drag the horizontal scroll along
//! with every vertical pin). What stayed here is the graph's own
//! geometry fact the pins key on — the node dots hug the LEFT edge of
//! the gutter (`lane_x`) — and the bottom reserve against the floating
//! horizontal scrollbar (owner report 2026-12-17: with the bar visible
//! its thumb covered the bottom-most node).
//!
//! Pure painting + the one hit-test; no state, no scroll logic. The window
//! chrome, the toolbar, the scroll bookkeeping and the per-window view
//! state live in the parent module ([`super`]); the data model and the
//! branch/lane assignment live in [`crate::history_tree`]. Child module of
//! `app::tree_window`, so it can read `App`'s private fields (it only ever
//! needs the shared layer stack).

use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, FontId, Id, PointerButton, Pos2, Rect, Sense, Shape,
    Stroke, Vec2,
};

use super::{Direction, Pin};
use crate::app::App;
use crate::app::tool_icons;
use crate::history_tree::{ActionKind, NodeId, Row, TreeNode};
use crate::tools::{LineMode, ShapeKind, Tool};

/// Graph geometry (VS Code-graph-like lanes).
const GRAPH_PAD_X: f32 = 12.0;
const LANE_STEP: f32 = 14.0;
const NODE_RADIUS: f32 = 3.5;
const HEAD_RING_EXTRA: f32 = 2.0;
const LABEL_GAP: f32 = 10.0;
/// The icon row's tightened gap between the emblem and its color chip
/// (owner request 2026-11-21: "so there is a bit less space between
/// the icon and the color" — word rows keep [`LABEL_GAP`]).
const ICON_CHIP_GAP: f32 = 6.0;
/// Quarter-ellipse radius of a fork connector: half the lane step, so two
/// adjacent arcs never overlap (owner request 2026-11-13: the fork path is
/// a straight run, a quarter ellipse, then a straight rail to the node).
const ARC_RADIUS: f32 = 7.0;
/// Padding after the deepest lane (the gutter's minimum width).
const GUTTER_TAIL_PAD: f32 = 6.0;
/// The color chip of a row, one text line tall: ONE fill for a
/// single-color gesture; for a two-color one the SAME chip splits into
/// outline|fill halves (owner request 2026-11-16: a tool that used two
/// colors shows both — the 2026-11-13 single-color rule stays for the
/// single-color tools). The width never changes, so the row layout is
/// identical for both cases.
const SWATCH_WIDTH: f32 = 10.0;

/// Rail colors per branch (GitHub-graph palette; readable on both themes).
const BRANCH_COLORS: [Color32; 6] = [
    Color32::from_rgb(0x4c, 0x8d, 0xff),
    Color32::from_rgb(0x3f, 0xb9, 0x50),
    Color32::from_rgb(0xa3, 0x71, 0xf7),
    Color32::from_rgb(0xdb, 0x6d, 0x28),
    Color32::from_rgb(0xdb, 0x61, 0xa2),
    Color32::from_rgb(0x39, 0xc5, 0xcf),
];

fn branch_color(branch: usize) -> Color32 {
    BRANCH_COLORS[branch % BRANCH_COLORS.len()]
}

/// The dot's click hit area: the circle plus a small margin on every side
/// — a 7 px dot is too small a target — while staying clear of the label
/// that hugs the node (owner request 2026-11-13: the LABEL is never a
/// click target).
const DOT_HIT_MARGIN: f32 = 5.0;

/// The vertical zone a floating horizontal scrollbar covers at the scroll
/// area's bottom edge, measured up from the outer rect's bottom:
/// `bar_outer_margin + bar_width` (read against egui 0.37 scroll_area.rs:
/// `max_cross = outer_rect.max[1-d] - bar_outer_margin`, and the bar's
/// cross range spans `bar_width` at most — the hover-expanded width — so
/// the covered band never reaches higher). Floating bars paint OVER the
/// content; solid bars allocate their own space and cover nothing
/// (`0.0`). Used by the bottom reserve in [`paint_graph`] and by the pin
/// overshoot in the parent module.
pub(super) fn floating_bar_zone(scroll: &egui::style::ScrollStyle) -> f32 {
    if scroll.floating {
        scroll.bar_outer_margin + scroll.bar_width
    } else {
        0.0
    }
}

/// Mirrors egui's own horizontal bar-visibility condition
/// (`content_is_too_large.x` in scroll_area.rs: the viewport's CEILED
/// width against the content size) — the floating bar shows exactly then,
/// so the bottom reserve must too.
fn needs_bottom_reserve(viewport_width: f32, content_width: f32) -> bool {
    viewport_width.ceil() < content_width
}

/// The target rect a one-shot pin scrolls to (the owner's 2026-12-17
/// cosmetic round — see the scroll-pin note in [`paint_graph`]): the rect
/// is INSET by the item spacing on every side — egui's scroll-target
/// formula adds a spacing term along each axis (scroll_area.rs:
/// `spacing *= remap(center_factor, 0.0..=1.0, -1.0..=1.0)`), so the
/// inset cancels it and the alignment lands EXACTLY where the pin
/// intends:
/// - `Pin::Node`: the row's top at the viewport's top edge;
/// - `Pin::End` top-down (`Align::Max`): the whole content's bottom edge —
///   the reserve included — which is also where `stick_to_bottom`
///   re-engages;
/// - `Pin::End` bottom-up (`Align::Min`): the content's top edge.
///
/// The X range spans the VIEWPORT width, inset the same way, so the
/// horizontal delta always lands at offset 0 — the tend-left default —
/// instead of egui's default both-axis `scroll_to_me`, which applied the
/// SAME align to X as to Y and threw the viewport hard right on every
/// top-down End pin (the owner's "everything is shifted right and the
/// node dots are invisible"). `None` for a `Pin::Node` id outside the
/// display rows — the view keeps its position (the old miss behavior).
fn pin_target_rect(
    pin: Pin,
    direction: Direction,
    rows: &[Row],
    rects: &[Rect],
    content: Rect,
    clip_width: f32,
    spacing: Vec2,
) -> Option<(Align, Rect)> {
    let x_range = (content.min.x + spacing.x)..=(content.min.x + clip_width - spacing.x);
    let (align, y_range) = match pin {
        Pin::End => (
            match direction {
                Direction::TopDown => Align::Max,
                Direction::BottomUp => Align::Min,
            },
            (content.min.y + spacing.y)..=(content.max.y - spacing.y),
        ),
        Pin::Node(id) => {
            let (_, rect) = rows
                .iter()
                .zip(rects.iter())
                .find(|(row, _)| row.id == id)?;
            (
                Align::Min,
                (rect.top() + spacing.y)..=(rect.bottom() - spacing.y),
            )
        }
    };
    Some((align, Rect::from_x_y_ranges(x_range, y_range)))
}

/// Everything the graph painter needs besides the rows themselves.
pub(super) struct GraphMetrics<'a> {
    pub(super) spans: &'a [crate::history_tree::BranchSpan],
    pub(super) row_height: f32,
    pub(super) body_font: FontId,
    pub(super) text_color: Color32,
}

/// The word the row prints next to its dot. Owner request 2026-11-21: the
/// node id is GONE from every row — the reading order IS the id's context
/// and the dot's hover already carries the node. A resize row appends the
/// dialog's choices (owner request 2026-11-17: "canvas 800×600→1000×800
/// (TL)"), a crop row the selection's rect (owner request 2026-11-20).
fn row_label(node: &TreeNode) -> String {
    match (node.resize, node.crop) {
        (Some(info), _) => format!("{} {}", node.kind.label(), info.summary()),
        // CropInfo::summary already OPENS with the kind word ("crop …") —
        // with the label prepended the row read "crop crop …" once the
        // node id (which used to separate the two) left every row (owner
        // request 2026-11-21) — the summary alone carries both words.
        (None, Some(info)) => info.summary(),
        (None, None) => node.kind.label().to_string(),
    }
}

/// The picture a row draws instead of its word (owner request 2026-11-21:
/// the pencil row shows the tool's emblem from the small second atlas at
/// [`tool_icons::TREE_ICON_PT`] — sized up from 12 pt the same day, the
/// `--atlas-test` rings showing how much room the row had left; the
/// same-day follow-up extends the set: "like pencil, let's have brush and
/// eraser in the history tree too"). The 2026-12-03 pass adds the owner's
/// five: the FILL, LINE and TEXT rows draw their TOOLS' emblems, and a
/// SHAPE row draws the DRAWN KIND's preview — the square or the circle the
/// Shape panel's kind buttons show (the node's payload carries the kind).
/// The 2026-12-06 pass does the same for the LINE rows: the DRAWN MODE's
/// mark — the unbent segment / the sharp zigzag / the smooth emblem, the
/// Line panel's mode-button pictures (the node's payload carries the mode).
/// `None` = print [`row_label`]. New tools join one row at a time — the
/// next on the owner's word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowIcon {
    /// A tool's own emblem from the tree atlas (same order as `TOOLS`).
    Tool(Tool),
    /// A Shape commit's drawn kind — the square/circle preview pair from
    /// the tree atlas's kind entries.
    Shape(ShapeKind),
    /// A Line commit's drawn mode — the Straight/Curve/Bezier marks the
    /// Line panel's mode buttons draw, from the tree atlas's line trio
    /// (owner request 2026-12-06: the row must say WHICH line drew it).
    Line(LineMode),
}

/// The icon (if any) the row draws instead of the word.
fn row_icon(node: &TreeNode) -> Option<RowIcon> {
    match node.kind {
        ActionKind::Pencil => Some(RowIcon::Tool(Tool::Pencil)),
        ActionKind::Brush => Some(RowIcon::Tool(Tool::Brush)),
        ActionKind::Eraser => Some(RowIcon::Tool(Tool::Eraser)),
        ActionKind::Line(mode) => Some(RowIcon::Line(mode)),
        ActionKind::Text => Some(RowIcon::Tool(Tool::Text)),
        ActionKind::Fill => Some(RowIcon::Tool(Tool::Fill)),
        ActionKind::Shape(kind) => Some(RowIcon::Shape(kind)),
        _ => None,
    }
}

/// Whether the row paints the stroke-color chip. The Start root carries
/// no stroke color; a resize node's choices live in the label instead
/// (owner request 2026-11-17); the ERASER shows none since 2026-11-21 —
/// it erases, it does not paint (owner: "for some reason the eraser has a color
/// in the history tree — that must not be"); a MERGE row shows none either
/// (owner request 2026-12-28) — a merge is a structural operation over TWO
/// layers, no single stroke color belongs to it (the row prints the kind
/// word "merge" without a chip, the resize/crop convention).
fn row_swatch(node: &TreeNode) -> bool {
    !matches!(
        node.kind,
        ActionKind::Start | ActionKind::Eraser | ActionKind::Merge
    ) && node.resize.is_none()
}

/// The graph itself: one row per action, exactly one text line tall —
/// branch rails, fork connectors, the commit circle (LEFT-click = jump
/// there), the label (the seven icon rows draw the TOOL'S icon or the
/// shape kind's preview — owner requests 2026-11-21 and 2026-12-03) and
/// the single color swatch (chipless rows: Start, resize, eraser — see
/// [`row_swatch`]). Returns the id of the node whose dot was clicked this
/// frame, if any, plus the CONTENT width the rows span (the widest row or
/// the gutter — the parent module's horizontal tend-left keys on its
/// growth; see `tree_content`).
///
/// Geometry (owner request 2026-11-13): all rails and dots live inside a
/// gutter of `lanes * LANE_STEP` pixels; every connector is a straight
/// horizontal run, a quarter ellipse, then the branch's straight rail,
/// and ALL runs leaving one node share the node's center height (the runs
/// may overlap — not a problem). Branches never merge, so rails are ONE
/// segment each — no per-row stubs, no seams, nothing crossing the
/// parent's row. Labels hug their own node with an opaque backdrop.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_graph(
    app: &App,
    ui: &mut egui::Ui,
    rows: &[Row],
    direction: Direction,
    metrics: &GraphMetrics<'_>,
    pin: Option<Pin>,
    window_id: Id,
    canvas_subject: bool,
) -> (Option<NodeId>, f32) {
    if rows.is_empty() {
        ui.weak("No actions yet.");
        return (None, 0.0);
    }
    // The row lookups read the SUBJECT's tree (owner request 2026-12-17
    // fix): a canvas-subject window's rows are CANVAS-tree nodes — the
    // former lookup went through the ACTIVE layer's tree, missed every
    // canvas id and degraded every row to the "action" fallback (no kind
    // word, no resize summary, no icon/chip decision). The layer-subject
    // windows read the active layer's tree as before.
    let node_of = |id: NodeId| -> Option<&TreeNode> {
        if canvas_subject {
            app.layers.canvas_node(id)
        } else {
            app.layers.node(id)
        }
    };

    let row_height = metrics.row_height;
    let text_color = metrics.text_color;
    // Per-row labels (owner request 2026-11-13, simplified 2026-11-21):
    // the kind word — the node id is gone from EVERY row; an ICON row
    // (see [`row_icon`]) reserves the small icon's width instead of
    // a word (the icon replaces it). A resize node appends the dialog's choices (owner request
    // 2026-11-17: "canvas 800×600→1000×800 (TL)" / "image … (bicubic)"), a
    // crop node the selection's rect (owner request 2026-11-20: "crop
    // 800×600→300×200 @(100,50)") — jumping a layer back beyond the node
    // shows what it did. Measured up front so the row width can fit the
    // widest row.
    let labels: Vec<(String, f32)> = rows
        .iter()
        .map(|row| {
            let node = node_of(row.id);
            let icon_row = node.is_some_and(|node| row_icon(node).is_some());
            let text = node.map_or_else(|| "action".to_string(), row_label);
            let width = if icon_row {
                tool_icons::TREE_ICON_PT
            } else {
                ui.painter()
                    .layout_no_wrap(text.clone(), metrics.body_font.clone(), metrics.text_color)
                    .size()
                    .x
            };
            (text, width)
        })
        .collect();

    // Gutter width from the deepest lane; a label sits right after its
    // OWN dot, so the widest row — not the gutter — sets the content
    // width.
    let lane_count = metrics
        .spans
        .iter()
        .map(|span| span.branch + 1)
        .max()
        .unwrap_or(1);
    let gutter_end = GRAPH_PAD_X + lane_count as f32 * LANE_STEP + GUTTER_TAIL_PAD;
    let label_offset = |branch: usize| -> f32 {
        GRAPH_PAD_X + branch as f32 * LANE_STEP + NODE_RADIUS + LABEL_GAP
    };
    let content_width = rows
        .iter()
        .zip(&labels)
        .map(|(row, (_, width))| {
            let node = node_of(row.id);
            let icon_row = node.is_some_and(|node| row_icon(node).is_some());
            // Only rows that PAINT the chip reserve its room: word rows
            // the word gap, icon rows the tightened one (owner request
            // 2026-11-21); chipless rows (Start, resize, eraser) reserve
            // just the tail margin.
            let chip = match node {
                Some(node) if row_swatch(node) => {
                    (if icon_row { ICON_CHIP_GAP } else { LABEL_GAP }) + SWATCH_WIDTH
                }
                _ => 0.0,
            };
            label_offset(row.branch) + width + chip + 8.0
        })
        .fold(gutter_end, f32::max);
    // The viewport width, captured before any row consumes the available
    // rect — the bottom reserve's bar condition compares THIS against the
    // content width exactly like egui's own `content_is_too_large.x`.
    let viewport_width = ui.available_width();
    let row_width = content_width.max(viewport_width);

    // Pass 1: allocate the rows (content size; the trailing reserve
    // follows below).
    let mut rects: Vec<Rect> = Vec::with_capacity(rows.len());
    for _row in rows {
        let (rect, _response) =
            ui.allocate_exact_size(egui::vec2(row_width, row_height), Sense::hover());
        rects.push(rect);
        // The rows sit BACK-TO-BACK: the row height already IS the pitch —
        // icon + TREE_ICON_GAP of air between two consecutive icons
        // (owner request 2026-11-21: «0.0625rem») — so egui's default
        // inter-item spacing is canceled after every row.
        ui.add_space(-ui.spacing().item_spacing.y);
    }

    // The bottom reserve against the floating horizontal scrollbar (owner
    // report 2026-12-17: with the bar visible its thumb covered the
    // bottom-most node — egui paints floating bars ON TOP of the
    // content). When this graph is wider than the viewport — the same
    // condition egui's own bar visibility uses ([`needs_bottom_reserve`])
    // — a trailing spacer of exactly the bar's covered zone
    // ([`floating_bar_zone`]) pushes the last allocated row above it.
    // Both reading directions win: the content's bottom edge is the last
    // allocated row either way, and `stick_to_bottom` / the end-follow
    // land the head row just above the zone; with the y `auto_shrink` the
    // window simply grows the pad when the graph is short. A solid-bar
    // style reserves nothing (its bars allocate their own space).
    if needs_bottom_reserve(viewport_width, row_width) {
        ui.add_space(floating_bar_zone(&ui.spacing().scroll));
    }

    // Scroll pins (the owner's 2026-12-17 cosmetic round — the target
    // rect's geometry is [`pin_target_rect`]; the short version: the Y
    // lands where the old align-based pin did, the X ALWAYS lands at
    // offset 0 — the tend-left default — and the jump rides egui's own
    // timing, the delta applied in the pass's end, no blank intermediate
    // frame. The dots hug the LEFT edge today (see `lane_x`); when a
    // right-dots layout ever lands, this X landing must follow the dots).
    if let Some(target) = pin
        && let Some((align, rect)) = pin_target_rect(
            target,
            direction,
            rows,
            &rects,
            ui.min_rect(),
            ui.clip_rect().width(),
            ui.spacing().item_spacing,
        )
    {
        ui.scroll_to_rect_animation(rect, Some(align), egui::style::ScrollAnimation::none());
    }

    // Creation row -> display row (BottomUp reverses the list).
    let display_of: Vec<usize> = (0..rows.len())
        .map(|creation| match direction {
            Direction::TopDown => creation,
            Direction::BottomUp => rows.len() - 1 - creation,
        })
        .collect();
    let center_y = |creation: usize| rects[display_of[creation]].center().y;
    let lane_x = |lane: usize| rects[0].left() + GRAPH_PAD_X + lane as f32 * LANE_STEP;
    let painter = ui.painter();

    // Pass 2: one rail (and connector) per branch, painted BEFORE the dots.
    for span in metrics.spans {
        let color = branch_color(span.branch);
        let x = lane_x(span.branch);
        let Some(parent_row) = span.parent_row else {
            // Root branch (the main line or a detached root): one straight
            // rail from its first to its last node.
            painter.line_segment(
                [
                    egui::pos2(x, center_y(span.start_row)),
                    egui::pos2(x, center_y(span.end_row)),
                ],
                Stroke::new(2.0, color),
            );
            continue;
        };

        // Fork connector: straight run, quarter ellipse, straight rail.
        // EVERY branch leaving one node exits at the SAME height — the
        // parent dot's center line (owner request 2026-11-13); sibling
        // runs may overlap, that is fine.
        let parent_display = display_of[parent_row];
        let parent_branch = rows[parent_display].branch;
        let parent_x = lane_x(parent_branch);
        let parent_y = rects[parent_display].center().y;
        let child_y = center_y(span.start_row);
        let sign = (child_y - parent_y).signum();
        // Clamped so the arc always bends toward the child row.
        let arc = ARC_RADIUS.min((child_y - parent_y).abs() * 0.5).max(1.0);
        let y_run = parent_y;

        // Straight horizontal run from the parent's rail to the arc.
        painter.line_segment(
            [egui::pos2(parent_x, y_run), egui::pos2(x - arc, y_run)],
            Stroke::new(2.0, color),
        );
        // Quarter ellipse: horizontal entry, vertical exit toward the row
        // of the fork's first node (kappa = best cubic fit for a quarter
        // circle; an ellipse of radius LANE_STEP/2 fits the lane width).
        let k = 0.552_3;
        let center = egui::pos2(x - arc, y_run + sign * arc);
        painter.add(Shape::CubicBezier(
            egui::epaint::CubicBezierShape::from_points_stroke(
                [
                    egui::pos2(center.x, y_run),
                    egui::pos2(center.x + k * arc, y_run),
                    egui::pos2(x, center.y + sign * (arc - k * arc)),
                    egui::pos2(x, center.y),
                ],
                false,
                Color32::TRANSPARENT,
                Stroke::new(2.0, color),
            ),
        ));
        // Straight rail down (up in bottom-up mode) to the branch's tip.
        painter.line_segment(
            [
                egui::pos2(x, y_run + sign * arc),
                egui::pos2(x, center_y(span.end_row)),
            ],
            Stroke::new(2.0, color),
        );
    }

    // Pass 3: dots (clickable), labels, color swatches.
    let window_fill = ui.visuals().window_fill;
    let mut clicked = None;
    for (i, row) in rows.iter().enumerate() {
        let rect = rects[i];
        let cy = rect.center().y;
        let center = egui::pos2(lane_x(row.branch), cy);
        painter.circle_filled(center, NODE_RADIUS, branch_color(row.branch));
        if row.is_head {
            painter.circle_stroke(
                center,
                NODE_RADIUS + HEAD_RING_EXTRA,
                Stroke::new(1.5, text_color),
            );
        }

        // The dot is the LEFT-click switch (owner request 2026-11-13: the
        // canvas shows the clicked node's PNG). The hit area is the dot
        // plus DOT_HIT_MARGIN — never reaching the label. The id is salted
        // with the window id: clones show the same tree and egui ids must
        // not collide across windows.
        let hit_rect =
            Rect::from_center_size(center, Vec2::splat((NODE_RADIUS + DOT_HIT_MARGIN) * 2.0));
        let dot = ui.interact(
            hit_rect,
            window_id.with(("node_dot", row.id)),
            Sense::click(),
        );
        if dot.clicked_by(PointerButton::Primary) {
            clicked = Some(row.id);
        }
        if dot.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            ui.ctx().request_repaint();
        }
        let node = node_of(row.id);
        // The hover text is node-aware: a resize or crop node explains what
        // that commit did to THIS layer (mode/sizes/anchor/filter, or the
        // crop rect).
        let detail = node.and_then(|node| {
            node.resize
                .map(|i| i.summary())
                .or(node.crop.map(|i| i.summary()))
        });
        let hover = detail.map_or_else(
            || "Left-click: switch the canvas to this node".to_string(),
            |summary| format!("Left-click: switch the canvas to this node\n{summary}"),
        );
        dot.on_hover_text(hover);

        let (label, label_width) = &labels[i];
        // The label hugs THIS row's node (owner request 2026-11-13); the
        // opaque backdrop keeps it readable over rails it crosses.
        let label_x = rect.left() + label_offset(row.branch);
        let backdrop = Rect::from_min_size(
            egui::pos2(label_x - 3.0, rect.top() + 1.0),
            egui::vec2(label_width + 6.0, row_height - 2.0),
        );
        painter.rect_filled(backdrop, 2.0, window_fill);
        // An icon row (see [`row_icon`]; the line rows split by mode) draws the
        // picture from the small second atlas (owner request 2026-11-21;
        // the fill/line/text/shape rows joined 2026-12-03, the line rows
        // split by mode 2026-12-06): the tool's own emblem, the shape
        // kind's square/circle preview, or the line mode's mark. The word
        // stays the fallback for the
        // frame before the atlas exists (unreachable: ensure() runs before
        // the windows paint).
        let icon = node.and_then(row_icon);
        let texture = icon.and_then(|icon| match icon {
            RowIcon::Tool(tool) => tool_icons::tree_texture_id(&app.tool_icons, tool),
            RowIcon::Shape(kind) => tool_icons::tree_shape_texture_id(&app.tool_icons, kind),
            RowIcon::Line(mode) => tool_icons::tree_line_texture_id(&app.tool_icons, mode),
        });
        match texture {
            Some(texture) => {
                let icon_rect = Rect::from_min_size(
                    Pos2::new(label_x, cy - tool_icons::TREE_ICON_PT / 2.0),
                    Vec2::splat(tool_icons::TREE_ICON_PT),
                );
                // The quad snaps to the physical pixel grid at the raster's
                // exact pixel size (owner request 2026-12-03 —
                // `tool_icons::paint_icon`'s contract; the unsnapped quad
                // blurred at fractional scales).
                tool_icons::paint_icon(painter, texture, icon_rect, Color32::WHITE);
            }
            None => {
                painter.text(
                    egui::pos2(label_x, cy),
                    Align2::LEFT_CENTER,
                    label,
                    metrics.body_font.clone(),
                    text_color,
                );
            }
        }
        if let Some(node) = node {
            // Chipless rows — see row_swatch: the Start root (no stroke
            // color), a resize node (the choices live in the label — owner
            // request 2026-11-17) and the ERASER (it erases, it does not
            // paint — owner request 2026-11-21). Icon rows pull the chip
            // in to ICON_CHIP_GAP (owner request 2026-11-21: "a bit less space
            // between the icon and the color"); word rows keep the
            // label gap.
            let chip_gap = if icon.is_some() {
                ICON_CHIP_GAP
            } else {
                LABEL_GAP
            };
            if row_swatch(node) {
                let swatch = Rect::from_min_size(
                    egui::pos2(label_x + label_width + chip_gap, rect.top() + 2.0),
                    egui::vec2(SWATCH_WIDTH, row_height - 4.0),
                );
                // A two-color gesture (a Shape commit with outline AND
                // fill) splits the chip into halves — outline left, fill
                // right (owner request 2026-11-16); a single-color gesture
                // stays one fill. The halves stay inside the border that
                // is drawn over them below, so the corners read the same.
                match node.color2 {
                    Some(fill) => {
                        let mid_x = swatch.center().x;
                        painter.rect_filled(
                            Rect::from_min_max(
                                swatch.left_top(),
                                egui::pos2(mid_x, swatch.bottom()),
                            ),
                            0.0,
                            node.color,
                        );
                        painter.rect_filled(
                            Rect::from_min_max(
                                egui::pos2(mid_x, swatch.top()),
                                swatch.right_bottom(),
                            ),
                            0.0,
                            fill,
                        );
                    }
                    None => {
                        painter.rect_filled(swatch, 2.0, node.color);
                    }
                }
                painter.rect_stroke(
                    swatch,
                    2.0,
                    Stroke::new(1.0, Color32::from_gray(90)),
                    egui::StrokeKind::Inside,
                );
            }
        }
    }

    (clicked, content_width)
}

#[cfg(test)]
mod tests;
