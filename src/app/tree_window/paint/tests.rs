//! The row-label helpers of the graph painter (owner request 2026-11-21):
//! every row drops the node id, and the icon rows swap their words for
//! pictures — the tools' emblems, the shape rows the drawn kind's
//! square/circle preview (owner request 2026-12-03), and the line rows the
//! drawn mode's mark (owner request 2026-12-06). Pure functions over
//! [`TreeNode`], plus one headless-graph pass that pins the row icon's
//! pixel-grid snapping (owner request 2026-12-03, the blur fix).

use super::super::{Direction, Pin, TREE_ICON_GAP};
use super::{
    GraphMetrics, RowIcon, floating_bar_zone, needs_bottom_reserve, paint_graph, pin_target_rect,
    row_icon, row_label, row_swatch,
};
use crate::app::{App, tool_icons};
use crate::history_tree::{
    ActionKind, CropInfo, NodeId, ResizeAnchor, ResizeFilter, ResizeInfo, ResizeMode, Row,
    TreeLayout, TreeNode,
};
use crate::tools::{LineMode, ShapeKind, Tool};
use eframe::egui::{self, Align, Color32, FontId, Id, Pos2, Rect, Shape, TextStyle};

/// A bare node of `kind`: no snapshot bytes (the helpers never touch them),
/// WHITE color (the Start root's convention), id 12 — its digits must not
/// leak into any label.
fn node(kind: ActionKind) -> TreeNode {
    TreeNode {
        id: 12,
        parent: None,
        kind,
        color: Color32::WHITE,
        color2: None,
        pos: (0, 0),
        resize: None,
        crop: None,
        snapshot: Vec::new(),
    }
}

const ALL_KINDS: [ActionKind; 14] = [
    ActionKind::Start,
    ActionKind::Pencil,
    ActionKind::Brush,
    ActionKind::Eraser,
    ActionKind::Line(LineMode::Straight),
    ActionKind::Line(LineMode::Curve),
    ActionKind::Line(LineMode::Bezier),
    ActionKind::Shape(ShapeKind::Rectangle),
    ActionKind::Text,
    ActionKind::Resize,
    ActionKind::Crop,
    ActionKind::Cut,
    ActionKind::Paste,
    ActionKind::Move,
];

#[test]
fn row_labels_carry_no_node_id() {
    // Owner request 2026-11-21: the digit is gone from EVERY row — the
    // reading order is the id's context and the dot's hover carries the
    // node; a bare row prints ONLY the kind word.
    for kind in ALL_KINDS {
        let label = row_label(&node(kind));
        assert_eq!(label, kind.label(), "a bare {kind:?} row prints one word");
        assert!(
            !label.contains('1') && !label.contains('2'),
            "no digit of the node id 12 may survive in '{label}'"
        );
    }
}

#[test]
fn resize_and_crop_rows_keep_their_summary() {
    let mut resize = node(ActionKind::Resize);
    resize.resize = Some(ResizeInfo {
        mode: ResizeMode::Image,
        from_w: 800,
        from_h: 600,
        to_w: 1000,
        to_h: 800,
        anchor: None,
        filter: Some(ResizeFilter::Bicubic),
    });
    assert_eq!(
        row_label(&resize),
        "resize image 800×600→1000×800 (bicubic)"
    );

    let mut crop = node(ActionKind::Crop);
    crop.crop = Some(CropInfo {
        x: 100,
        y: 50,
        from_w: 800,
        from_h: 600,
        to_w: 300,
        to_h: 200,
    });
    assert_eq!(row_label(&crop), "crop 800×600→300×200 @(100,50)");
}

/// The kinds that draw an icon instead of the word: the owner's 2026-11-21
/// trio (pencil, brush, eraser) plus the 2026-12-03 five (fill, line,
/// text — their tools' emblems — and the shape rows, which draw the DRAWN
/// kind's preview).
const ICON_KINDS: [(ActionKind, RowIcon); 10] = [
    (ActionKind::Pencil, RowIcon::Tool(Tool::Pencil)),
    (ActionKind::Brush, RowIcon::Tool(Tool::Brush)),
    (ActionKind::Eraser, RowIcon::Tool(Tool::Eraser)),
    (ActionKind::Fill, RowIcon::Tool(Tool::Fill)),
    (
        ActionKind::Line(LineMode::Straight),
        RowIcon::Line(LineMode::Straight),
    ),
    (
        ActionKind::Line(LineMode::Curve),
        RowIcon::Line(LineMode::Curve),
    ),
    (
        ActionKind::Line(LineMode::Bezier),
        RowIcon::Line(LineMode::Bezier),
    ),
    (ActionKind::Text, RowIcon::Tool(Tool::Text)),
    (
        ActionKind::Shape(ShapeKind::Rectangle),
        RowIcon::Shape(ShapeKind::Rectangle),
    ),
    (
        ActionKind::Shape(ShapeKind::Ellipse),
        RowIcon::Shape(ShapeKind::Ellipse),
    ),
];

#[test]
fn icon_rows_map_every_kind_to_its_picture() {
    // Owner request 2026-11-21: "for now we'll do it only for pencil", then
    // the same-day follow-up "like pencil, let's have brush and eraser in
    // the history tree too"; owner request 2026-12-03 adds the fill, the
    // line, the text and the two shape kinds — the square and the circle.
    for (kind, icon) in ICON_KINDS {
        assert_eq!(row_icon(&node(kind)), Some(icon), "{kind:?} draws {icon:?}");
    }
    for kind in ALL_KINDS {
        if ICON_KINDS.iter().any(|(known, _)| *known == kind) {
            continue;
        }
        assert_eq!(row_icon(&node(kind)), None, "{kind:?} stays a word row");
    }
}

#[test]
fn the_eraser_row_paints_no_swatch() {
    // Owner request 2026-11-21: "for some reason the eraser has a color in the
    // history tree — that must not be" — the eraser erases, it does not
    // paint. The Start root and the resize rows carry no color either
    // (the resize choices live in the label); the painting tools do.
    assert!(!row_swatch(&node(ActionKind::Eraser)));
    assert!(!row_swatch(&node(ActionKind::Start)));
    assert!(row_swatch(&node(ActionKind::Pencil)));
    assert!(row_swatch(&node(ActionKind::Brush)));
    assert!(row_swatch(&node(ActionKind::Text)));

    let mut resize = node(ActionKind::Resize);
    resize.resize = Some(ResizeInfo {
        mode: ResizeMode::Canvas,
        from_w: 800,
        from_h: 600,
        to_w: 1000,
        to_h: 800,
        anchor: None,
        filter: None,
    });
    assert!(!row_swatch(&resize));
}

/// Paints the REAL graph once through an Area at the origin — the same
/// metrics tree_window.rs's paint_graph call site builds.
fn paint_tree_graph(ctx: &egui::Context, app: &App) {
    egui::Area::new(Id::unique("tree_icon_snap"))
        .fixed_pos(Pos2::ZERO)
        // The default fade-in ANIMATES new areas' opacity over their first
        // passes — no animation, the mesh must be deterministic.
        .fade_in(false)
        .show(ctx, |ui| {
            let layout = app.layers.layout();
            let row_height = ui
                .text_style_height(&TextStyle::Body)
                .max(tool_icons::TREE_ICON_PT + TREE_ICON_GAP);
            let body_font = ui
                .style()
                .text_styles
                .get(&TextStyle::Body)
                .cloned()
                .unwrap_or_else(|| FontId::proportional(row_height));
            let metrics = GraphMetrics {
                spans: &layout.spans,
                row_height,
                body_font,
                text_color: ui.visuals().text_color(),
            };
            paint_graph(
                app,
                ui,
                &layout.rows,
                Direction::TopDown,
                &metrics,
                None,
                Id::unique("tree_icon_snap_graph"),
                false,
            );
        });
}

/// The row icon's crispness contract (owner request 2026-12-03, "the icons
/// are blurry"), proven on the REAL graph path: `paint_graph` runs headless
/// at a fractional scale, and the row's icon mesh — what the GPU samples,
/// since egui passes image meshes through the tessellator verbatim — must
/// sit on integral PHYSICAL pixels and measure exactly the raster's pixel
/// count (one texel per pixel; the egui `Image::paint_at` recipe adapted to
/// the pre-rasterized atlas). The 1.1 scale is the discriminating one: the
/// unsnapped quad measured 16 pt × 1.1 = 17.6 px over the 18 px raster.
#[test]
fn the_tree_row_icon_mesh_lands_on_the_physical_pixel_grid() {
    let mut app = App::new_headless();
    app.ctx.set_pixels_per_point(1.1);
    // One pencil node: its row is an icon row (the Start root stays a word
    // row, so the pass paints exactly one icon mesh).
    app.layers
        .record_action(ActionKind::Pencil, Color32::RED, None)
        .expect("a pencil node records on the active layer");
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(600.0, 400.0))),
        ..egui::RawInput::default()
    };
    // The scale activates at the START of the next pass (the atlas
    // lifecycle test's convention); the warm pass also uploads the font
    // atlas — its deltas are cleared, like every headless pass.
    let mut warm = app.ctx.run_pass(input.clone(), |_| {});
    warm.textures_delta.clear();
    tool_icons::ensure(&mut app.tool_icons, &app.ctx, false);

    // egui sizes a fresh area on the frame after its first layout — the
    // first pass paints nothing (the headless-pass quirk), so the paint
    // pass runs TWICE and the settled one is read.
    let mut settle = app.ctx.run_pass(input.clone(), |ctx| {
        paint_tree_graph(ctx, &app);
    });
    settle.textures_delta.clear();
    let mut output = app.ctx.run_pass(input, |ctx| {
        paint_tree_graph(ctx, &app);
    });
    // The ensure() texture uploads ride THIS pass's deltas (the manager has
    // them either way; `app.tool_icons` keeps the handles alive).
    output.textures_delta.clear();

    let meshes: Vec<_> = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Mesh(mesh) => Some(mesh),
            _ => None,
        })
        .collect();
    assert_eq!(
        meshes.len(),
        1,
        "the pencil row's icon is the graph's only image mesh (rails and \
         backdrops are line/rect shapes)"
    );
    let mesh = &meshes[0];
    assert_eq!(mesh.vertices.len(), 4, "the icon quad has four corners");

    let ppp = app.ctx.pixels_per_point();
    for v in &mesh.vertices {
        let x = v.pos.x * ppp;
        let y = v.pos.y * ppp;
        assert!(
            (x - x.round()).abs() < 1e-3 && (y - y.round()).abs() < 1e-3,
            "every tree icon-mesh vertex must sit on an integral physical \
             pixel at ppp {ppp}, got ({x}, {y})"
        );
    }
    let mut rect = Rect::NOTHING;
    for v in &mesh.vertices {
        rect.extend_with(v.pos);
    }
    let raster_px = (tool_icons::TREE_ICON_PT * ppp).round();
    assert!(
        ((rect.width() * ppp) - raster_px).abs() < 1e-3,
        "the row quad must measure exactly the raster's width — one texel per pixel, \
         got {} vs {raster_px}",
        rect.width() * ppp
    );
    assert!(
        ((rect.height() * ppp) - raster_px).abs() < 1e-3,
        "the row quad must measure exactly the raster's height — one texel per pixel, \
         got {} vs {raster_px}",
        rect.height() * ppp
    );
}

/// The bottom reserve's bar condition mirrors egui's own horizontal
/// bar-visibility (`content_is_too_large.x`: the viewport's CEILED width
/// against the content) — the floating bar shows exactly then, so the
/// reserve must appear exactly then.
#[test]
fn the_reserve_applies_exactly_when_the_horizontal_bar_shows() {
    assert!(
        needs_bottom_reserve(240.0, 240.5),
        "content half a point past the viewport shows the bar — egui ceils \
         the viewport width before comparing"
    );
    assert!(
        !needs_bottom_reserve(240.0, 240.0),
        "an exact fit shows no bar and reserves nothing"
    );
    assert!(
        !needs_bottom_reserve(240.9, 240.5),
        "the ceiled viewport covers the content — no bar"
    );
    assert!(
        !needs_bottom_reserve(240.0, 32.0),
        "a short graph never reserves"
    );
}

/// The zone a floating horizontal scrollbar covers is the bar's bottom
/// band (`bar_outer_margin + bar_width`); a solid style allocates its own
/// space and covers nothing.
#[test]
fn the_floating_bar_zone_is_the_band_the_thumb_can_cover() {
    let floating = egui::style::ScrollStyle::default();
    assert!(floating.floating, "egui's default style floats its bars");
    assert_eq!(
        floating_bar_zone(&floating),
        floating.bar_outer_margin + floating.bar_width,
        "the covered band reaches from the outer bottom up by the bar width"
    );
    assert_eq!(
        floating_bar_zone(&floating),
        10.0,
        "the egui floating defaults: 0 outer margin + 10 bar width"
    );
    let solid = egui::style::ScrollStyle::solid();
    assert_eq!(
        floating_bar_zone(&solid),
        0.0,
        "solid bars allocate their own space — nothing is covered"
    );
}

/// Paints the REAL graph into a viewport of the given width (a fresh area
/// per probe — egui sizes a fresh area on the frame after its first
/// layout, so the pass runs TWICE and the settled one is read) and
/// reports the content width plus the painted content height. The
/// canvas-subject lookup is the canvas tree (the probe's rows come from
/// `canvas_layout`).
fn probe_graph_height(
    ctx: &eframe::egui::Context,
    app: &App,
    layout: &TreeLayout,
    screen_width: f32,
    probe: &str,
) -> (f32, f32) {
    let results = std::cell::Cell::new(None);
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(screen_width, 400.0),
        )),
        ..egui::RawInput::default()
    };
    for _ in 0..2 {
        let mut output = ctx.run_pass(input.clone(), |ctx| {
            let (content_width, height) = egui::Area::new(Id::unique(probe))
                .fixed_pos(Pos2::ZERO)
                // The default fade-in ANIMATES new areas' opacity over
                // their first passes — no animation, the pass is
                // deterministic (the icon-snapping test's convention).
                .fade_in(false)
                .show(ctx, |ui| {
                    // The graph paints inside a REAL scroll area — the
                    // x fill (`auto_shrink[0] = false`) keeps the viewport
                    // at the offered width exactly like the real window's
                    // scroll, whatever the content does (a bare Area hugs
                    // its content and a settled pass would never
                    // overflow).
                    egui::ScrollArea::both()
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            let row_height = ui
                                .text_style_height(&TextStyle::Body)
                                .max(tool_icons::TREE_ICON_PT + TREE_ICON_GAP);
                            let body_font = ui
                                .style()
                                .text_styles
                                .get(&TextStyle::Body)
                                .cloned()
                                .unwrap_or_else(|| FontId::proportional(row_height));
                            let metrics = GraphMetrics {
                                spans: &layout.spans,
                                row_height,
                                body_font,
                                text_color: ui.visuals().text_color(),
                            };
                            let (clicked, content_width) = paint_graph(
                                app,
                                ui,
                                &layout.rows,
                                Direction::TopDown,
                                &metrics,
                                None,
                                Id::unique((probe, "graph")),
                                true,
                            );
                            assert!(clicked.is_none(), "the probe clicks no dot");
                            (content_width, ui.min_rect().height())
                        })
                        .inner
                })
                .inner;
            results.set(Some((content_width, height)));
        });
        output.textures_delta.clear();
    }
    results.get().expect("the probe pass ran and reported")
}

/// The bottom reserve against the floating horizontal scrollbar (owner
/// report 2026-12-17: "if there is a horizontal scrollbar the thumb
/// covers the bottom-most node"), proven on the REAL graph path: a
/// canvas row too wide for the viewport grows the painted content by
/// EXACTLY the bar zone (the last row sits above the thumb), while the
/// same graph in a fitting viewport reserves nothing.
#[test]
fn a_wide_graph_reserves_the_scrollbar_zone_at_its_bottom() {
    let mut app = App::new_headless();
    // One canvas resize: its summary row ("resize canvas 800×600→1500×1200
    // (C)") is wider than the narrow probe's viewport; the canvas tree is
    // the lookup (canvas_subject — the probe's rows are canvas rows).
    app.apply_resize(
        ResizeMode::Canvas,
        1500,
        1200,
        ResizeAnchor::Center,
        ResizeFilter::Bicubic,
    );
    let layout = app.layers.canvas_layout();
    let zone = floating_bar_zone(&egui::style::ScrollStyle::default());

    // Narrow viewport: the summary row overflows — the bar shows and the
    // content grows the reserve. Wide viewport: the same graph fits —
    // nothing is added.
    let (narrow_width, narrow_height) =
        probe_graph_height(&app.ctx, &app, &layout, 120.0, "tree_reserve_narrow");
    let (_, wide_height) = probe_graph_height(&app.ctx, &app, &layout, 600.0, "tree_reserve_wide");

    assert!(
        narrow_width > 120.0,
        "the canvas resize summary must overflow the narrow viewport, got \
         {narrow_width}"
    );
    assert!(
        (narrow_height - wide_height - zone).abs() < 0.5,
        "the overflowing graph's content grows by exactly the bar's bottom \
         zone ({zone}): narrow {narrow_height} vs wide {wide_height}"
    );
    assert!(
        narrow_height > wide_height,
        "the reserve is strictly positive under the floating defaults"
    );
}

// ---- the scroll pins (owner request 2026-12-17) ----

/// A display row of the graph (the pin target's lookup list).
fn row(id: NodeId, top: f32) -> (Row, Rect) {
    (
        Row {
            id,
            parent: None,
            branch: 0,
            fork: false,
            is_head: false,
        },
        Rect::from_min_size(Pos2::new(100.0, top), egui::vec2(50.0, 10.0)),
    )
}

const SPACING: egui::Vec2 = egui::Vec2::new(8.0, 8.0);

/// `Pin::Node` insets the row's rect by the item spacing on both Y ends —
/// which cancels egui's own spacing term, so the align lands the row's
/// TOP exactly at the viewport's top edge (the old Align::Min landing).
/// The X range always spans the VIEWPORT width inset the same way — the
/// horizontal delta lands at offset 0 (the tend-left default) whatever
/// the align is. A stale id yields None — the view keeps its position.
#[test]
fn a_node_pin_targets_the_inset_row_and_the_viewport_width() {
    let (r1, rect1) = row(1, 0.0);
    let (r2, rect2) = row(2, 10.0);
    let rows = vec![r1, r2];
    let rects = vec![rect1, rect2];
    let content_min = Pos2::new(20.0, 500.0);

    let content = Rect::from_min_size(content_min, egui::vec2(0.0, 500.0));
    let (align, rect) = pin_target_rect(
        Pin::Node(2),
        Direction::TopDown,
        &rows,
        &rects,
        content,
        240.0,
        SPACING,
    )
    .expect("the pinned id is in the display rows");

    assert_eq!(
        align,
        Align::Min,
        "a node pin lands the row at the top edge"
    );
    assert_eq!(rect.top(), rect2.top() + SPACING.y);
    assert_eq!(rect.bottom(), rect2.bottom() - SPACING.y);
    assert_eq!(
        rect.left(),
        content_min.x + SPACING.x,
        "the X range opens at the content's left, inset by the spacing"
    );
    assert_eq!(
        rect.right(),
        content_min.x + 240.0 - SPACING.x,
        "the X range spans the VIEWPORT width — the X delta lands at 0"
    );

    assert!(
        pin_target_rect(
            Pin::Node(99),
            Direction::TopDown,
            &rows,
            &rects,
            content,
            240.0,
            SPACING,
        )
        .is_none(),
        "an unknown id never moves the view"
    );
}

/// `Pin::End` targets the WHOLE content inset by the spacing: top-down
/// (Align::Max) lands the content's bottom — the reserve included — on
/// the viewport's bottom edge (where `stick_to_bottom` re-engages, the
/// head row clear of the floating scrollbar); bottom-up (Align::Min)
/// lands the content's top edge at offset 0.
#[test]
fn the_end_pin_targets_the_whole_content_inset() {
    let (r1, rect1) = row(1, 0.0);
    let rows = vec![r1];
    let rects = vec![rect1];
    let content_min = Pos2::new(20.0, 500.0);

    let content = Rect::from_min_size(content_min, egui::vec2(0.0, 500.0));
    let (align, rect) = pin_target_rect(
        Pin::End,
        Direction::TopDown,
        &rows,
        &rects,
        content,
        240.0,
        SPACING,
    )
    .expect("the End pin needs no row");

    assert_eq!(align, Align::Max, "top-down's end is the content's bottom");
    assert_eq!(rect.top(), content_min.y + SPACING.y);
    assert_eq!(
        rect.bottom(),
        1000.0 - SPACING.y,
        "the content's bottom inset"
    );

    let (align, _) = pin_target_rect(
        Pin::End,
        Direction::BottomUp,
        &rows,
        &rects,
        content,
        240.0,
        SPACING,
    )
    .expect("the End pin needs no row");
    assert_eq!(align, Align::Min, "bottom-up's end is the content's top");
}
