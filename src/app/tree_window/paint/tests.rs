//! The row-label helpers of the graph painter (owner request 2026-11-21):
//! every row drops the node id, and the icon rows swap their words for
//! pictures — the tools' emblems, the shape rows the drawn kind's
//! square/circle preview (owner request 2026-12-03), and the line rows the
//! drawn mode's mark (owner request 2026-12-06). Pure functions over
//! [`TreeNode`], plus one headless-graph pass that pins the row icon's
//! pixel-grid snapping (owner request 2026-12-03, the blur fix).

use super::super::{Direction, TREE_ICON_GAP};
use super::{GraphMetrics, RowIcon, paint_graph, row_icon, row_label, row_swatch};
use crate::app::{App, tool_icons};
use crate::history_tree::{ActionKind, CropInfo, ResizeFilter, ResizeInfo, ResizeMode, TreeNode};
use crate::tools::{LineMode, ShapeKind, Tool};
use eframe::egui::{self, Color32, FontId, Id, Pos2, Rect, Shape, TextStyle};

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
