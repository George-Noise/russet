//! The Layers window's canvas miniature: the letterboxed thumbnail
//! (premultiplied box-average resample, the transparency checker confined
//! to the fitted rect), its hard-edged corner cutters + border ring (the
//! meshes behind the 2026-12-14/15 stray-pixel fixes) and the fit math
//! behind both. Pure code motion out of the parent (the file-guard
//! split): every line moved verbatim, no behavior change.

use super::super::App;
use super::{
    CUTTER_PAD_PT, LayerThumb, MINIATURE_ARC_SAMPLES, MINIATURE_CORNER_RADIUS, THUMB_HEIGHT,
    THUMB_WIDTH,
};
use crate::history_tree::NodeId;
use eframe::egui;
use eframe::egui::{Color32, Rect, TextureOptions, Vec2};
use eframe::emath::GuiRounding as _;

/// The checker's square side in points (the §3.11 rem convention minus a
/// quarter: 16 pt / 4).
pub(super) const CHECKER_SQUARE_PT: f32 = 4.0;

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
pub(super) fn miniature_corner_cutters(fitted: Rect, radius: f32, color: Color32) -> egui::Mesh {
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
pub(super) fn miniature_border_ring(
    fitted: Rect,
    radius: f32,
    width: f32,
    color: Color32,
) -> egui::Mesh {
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

/// The checker shapes covering `area` EXACTLY — the fitted canvas
/// miniature's rect, never more (owner request 2026-12-14): `sq`-pt
/// squares tiled from the area's top-left corner, the edge tiles clipped
/// to the area, alternating the two tones. Pure — testable without a UI.
pub(super) fn checker_shapes(area: Rect, sq: f32, base: Color32, alt: Color32) -> Vec<egui::Shape> {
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
pub(super) fn checker_alt(base: Color32) -> Color32 {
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
pub(super) fn fit_size(width: u32, height: u32, box_w: f32, box_h: f32) -> (f32, f32) {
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
pub(super) fn thumbnail_image(
    pixmap: &tiny_skia::Pixmap,
    fitted_w: u32,
    fitted_h: u32,
) -> egui::ColorImage {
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

/// Builds/updates ONE cached thumbnail texture for `pixmap` under `key`
/// in `cache` and paints it letterboxed into `box_rect` (the fitted
/// picture centered in the box). The texture rebuilds only when the
/// (size, head node) key changes — see [`LayerThumb`]. Free function:
/// the stack rows and the archive rows (owner request 2026-12-28) share
/// it over their OWN caches (`App::layer_thumbs` /
/// `App::layer_arch_thumbs`) and their own pixmaps.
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
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_thumbnail(
    ui: &mut egui::Ui,
    pixmap: &tiny_skia::Pixmap,
    key: (u32, u32, Option<NodeId>),
    cache: &mut Option<LayerThumb>,
    tex_name: &str,
    box_rect: Rect,
    row_fill: Color32,
) {
    let (width, height) = (pixmap.width(), pixmap.height());
    let (fw, fh) = fit_size(width, height, THUMB_WIDTH, THUMB_HEIGHT);
    let (fw, fh) = (fw.round().max(1.0), fh.round().max(1.0));

    if !cache.as_ref().is_some_and(|t| t.key == key) {
        let image = thumbnail_image(pixmap, fw as u32, fh as u32);
        if let Some(t) = cache.as_mut() {
            t.key = key;
            t.tex.set(image, TextureOptions::LINEAR);
        } else {
            let tex = ui
                .ctx()
                .load_texture(tex_name.to_string(), image, TextureOptions::LINEAR);
            *cache = Some(LayerThumb { key, tex });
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
    if let Some(t) = cache.as_ref() {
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

impl App {
    /// Builds/updates the cached thumbnail texture for the layer at
    /// `index` and paints it letterboxed into `box_rect` — the stack-row
    /// wrapper over [`paint_thumbnail`] (the archive rows call the free
    /// function over their own cache, owner request 2026-12-28).
    pub(super) fn layer_thumbnail(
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
        let pixmap = layer.pixmap();
        let thumbs = &mut self.layer_thumbs;
        let slot = thumbs.get_mut(index);
        if let Some(slot) = slot {
            paint_thumbnail(
                ui,
                pixmap,
                key,
                slot,
                &format!("layers_thumbnail_{index}"),
                box_rect,
                row_fill,
            );
        }
    }
}
