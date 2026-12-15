//! The rectangle/ellipse rasterizers and the outline-placement math
//! (pure code motion out of the parent): the three outline placements
//! (Outside / Centered / Inside — [`super::ShapeOutline`]) shift the
//! stroked path by half a stroke width, the silhouette band painter
//! keeps the fold holes out, and [`rasterize_shape`] is the Shape tool's
//! commit entry (the parent re-exports it under the same path).

use super::{
    DirtyRect, MAX_STROKE_SIZE, StrokeScratch, build_stroke_scratch, mask_scratch, padded_rect,
    paint_clipped,
};
use crate::selection::Mask;
use crate::tools::{ShapeKind, ShapeOutline};
use eframe::egui::{Color32, Pos2};
use tiny_skia::{
    BlendMode, FillRule, LineCap, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Stroke, Transform,
};

/// The bounds of the path the shape's outline stroke runs along. The stroke
/// straddles its path (half the width on each side), so each
/// [`ShapeOutline`] mode shifts the path accordingly: Outside shifts it half
/// a width outward (the stroke's inner edge lands exactly on the boundary),
/// Inside half a width inward (the outer edge lands on the boundary), Center
/// keeps the boundary itself. The inward shift is CLAMPED so a shape at most
/// a stroke wide keeps a valid non-degenerate path — the stroke then simply
/// covers the whole tiny shape. Pure — the panel's three modes and their
/// tests share this math.
pub(crate) fn outline_stroke_bounds(
    min_x: f32,
    min_y: f32,
    max_x: f32,
    max_y: f32,
    width: f32,
    pos: ShapeOutline,
) -> (f32, f32, f32, f32) {
    match pos {
        ShapeOutline::Center => (min_x, min_y, max_x, max_y),
        ShapeOutline::Outside => (
            min_x - width * 0.5,
            min_y - width * 0.5,
            max_x + width * 0.5,
            max_y + width * 0.5,
        ),
        ShapeOutline::Inside => {
            let ix = (width * 0.5).min((max_x - min_x - 0.1) * 0.5).max(0.0);
            let iy = (width * 0.5).min((max_y - min_y - 0.1) * 0.5).max(0.0);
            (min_x + ix, min_y + iy, max_x - ix, max_y - iy)
        }
    }
}

/// The shape's canvas-clipped dirty rect: an Outside outline reaches a FULL
/// width beyond the two points (the shared pad rule adds half a width + 2
/// for it); the other modes stay within the usual half-width reach. Shared
/// by the commit and the preview scratch (owner request 2026-12-06).
#[allow(clippy::too_many_arguments)] // the flat extent list the two callers share
fn shape_dirty_rect(
    min_x: f32,
    min_y: f32,
    max_x: f32,
    max_y: f32,
    width: f32,
    outline: Option<Color32>,
    outline_pos: ShapeOutline,
    canvas_w: u32,
    canvas_h: u32,
) -> Option<DirtyRect> {
    let reach = if outline.is_some() && outline_pos == ShapeOutline::Outside {
        width * 2.0
    } else {
        width
    };
    padded_rect(min_x, min_y, max_x, max_y, reach, canvas_w, canvas_h)
}

/// The shape's path between two opposite bounds (the shared builder of the
/// fill and the silhouette-band bodies).
fn shape_path(kind: ShapeKind, min_x: f32, min_y: f32, max_x: f32, max_y: f32) -> Option<Path> {
    let bounds = tiny_skia::Rect::from_xywh(min_x, min_y, max_x - min_x, max_y - min_y)?;
    let mut builder = PathBuilder::new();
    match kind {
        ShapeKind::Rectangle => builder.push_rect(bounds),
        ShapeKind::Ellipse => builder.push_oval(bounds),
    }
    builder.finish()
}

/// The outline band's reaches relative to the shape's bounds, per placement:
/// how far the band extends BEYOND the two mouse points (`.0`) and how far it
/// reaches INWARD (`.1`). The fold-safe silhouette route paints the band as
/// [the bounds expanded by `.0`] minus [the bounds shrunk by `.1`] — the same
/// reaches the stroked path's band has on the axes.
fn band_reaches(width: f32, pos: ShapeOutline) -> (f32, f32) {
    match pos {
        ShapeOutline::Center => (width * 0.5, width * 0.5),
        ShapeOutline::Inside => (0.0, width),
        ShapeOutline::Outside => (width, 0.0),
    }
}

/// Whether the stroker's INNER contour of an ELLIPSE path would fold: the
/// inward offset by half the width exceeds the flatter end's radius of
/// curvature (`b²/a`). tiny-skia then renders the folded contour as bogus
/// rings and lens holes instead of the true band (the owner's small-shape
/// hole at Size 100, 2026-12-06). Rectangles never fold — straight edges
/// offset cleanly — so only ellipses are checked.
fn stroke_folds(sx0: f32, sy0: f32, sx1: f32, sy1: f32, width: f32) -> bool {
    let (a, b) = (
        ((sx1 - sx0) * 0.5).max((sy1 - sy0) * 0.5),
        ((sx1 - sx0) * 0.5).min((sy1 - sy0) * 0.5),
    );
    if b <= 0.0 {
        return true; // a degenerate sliver — the inward offset collapses
    }
    b * b / a < width * 0.5
}

/// The fold-safe outline band (see [`stroke_folds`]): the outer silhouette
/// filled with the outline color, the inner silhouette cleared, the result
/// transferred onto `pm` — a scratch sandwich that never touches the
/// destination's existing content (the fill painted earlier shows through
/// the cleared hole). Smooth everywhere, exact on the axes and exact for
/// circles; when the inner reach swallows the bounds the inner silhouette
/// degenerates and the band becomes the SOLID outer silhouette — the owner's
/// "no hole at small sizes" (2026-12-06). `ts` is the transform the caller
/// paints with (identity on the canvas, the dirty-rect shift on a scratch).
#[allow(clippy::too_many_arguments)] // the flat paint list the gesture carries (same as layers_window.rs)
fn paint_silhouette_band(
    pm: &mut Pixmap,
    ts: Transform,
    kind: ShapeKind,
    min_x: f32,
    min_y: f32,
    max_x: f32,
    max_y: f32,
    width: f32,
    pos: ShapeOutline,
    outline: Color32,
) {
    let (out, inn) = band_reaches(width, pos);
    let Some(mut temp) = Pixmap::new(pm.width(), pm.height()) else {
        return;
    };
    if let Some(path) = shape_path(kind, min_x - out, min_y - out, max_x + out, max_y + out) {
        let mut paint = Paint::default();
        let [r, g, b, a] = outline.to_srgba_unmultiplied();
        paint.set_color_rgba8(r, g, b, a);
        paint.anti_alias = true;
        temp.fill_path(&path, &paint, FillRule::Winding, ts, None);
    }
    if let Some(path) = shape_path(kind, min_x + inn, min_y + inn, max_x - inn, max_y - inn) {
        let mut paint = Paint::default();
        paint.set_color_rgba8(0, 0, 0, 0);
        paint.blend_mode = BlendMode::Clear;
        paint.anti_alias = true;
        temp.fill_path(&path, &paint, FillRule::Winding, ts, None);
    }
    pm.draw_pixmap(
        0,
        0,
        temp.as_ref(),
        &PixmapPaint::default(),
        Transform::identity(),
        None,
    );
}

/// The shape's paint body (fill first, outline over it — the same order on
/// the direct surface and on the preview scratch; src-over's associativity
/// keeps the two pixel-identical). The bounds are rebuilt from the two
/// corners so the commit and the preview cannot drift apart (owner request
/// 2026-12-06: the shape preview runs the commit's own rasterizer — egui's
/// feathered stroke on a tight curvature spiked at huge widths).
#[allow(clippy::too_many_arguments)] // the flat paint list the gesture carries (same as layers_window.rs)
fn paint_shape(
    pm: &mut Pixmap,
    ts: Transform,
    kind: ShapeKind,
    from: Pos2,
    to: Pos2,
    width: f32,
    outline: Option<Color32>,
    fill: Option<Color32>,
    outline_pos: ShapeOutline,
) {
    let (min_x, max_x) = (from.x.min(to.x), from.x.max(to.x));
    let (min_y, max_y) = (from.y.min(to.y), from.y.max(to.y));
    if let (Some(fill), Some(path)) = (fill, shape_path(kind, min_x, min_y, max_x, max_y)) {
        let mut paint = Paint::default();
        let [r, g, b, a] = fill.to_srgba_unmultiplied();
        paint.set_color_rgba8(r, g, b, a);
        paint.anti_alias = true;
        pm.fill_path(&path, &paint, FillRule::Winding, ts, None);
    }
    if let Some(outline) = outline {
        let (sx0, sy0, sx1, sy1) =
            outline_stroke_bounds(min_x, min_y, max_x, max_y, width, outline_pos);
        // The stroker folds on a tight curvature (the owner's Size-100
        // small-shape hole): render the band as the silhouette difference
        // instead — smooth where the stroked path would sprout bogus rings
        // and lens holes. Rectangles never fold and keep the exact stroked
        // rendering at every width; fold-free ellipses (the classic widths)
        // keep the exact stroked rendering too.
        if kind == ShapeKind::Ellipse && stroke_folds(sx0, sy0, sx1, sy1, width) {
            paint_silhouette_band(
                pm,
                ts,
                kind,
                min_x,
                min_y,
                max_x,
                max_y,
                width,
                outline_pos,
                outline,
            );
            return;
        }
        // Unreachable None: the bounds were built from valid extents and
        // `outline_stroke_bounds` never shrinks a span below 0.1.
        let Some(path) = shape_path(kind, sx0, sy0, sx1, sy1) else {
            return;
        };
        let mut paint = Paint::default();
        let [r, g, b, a] = outline.to_srgba_unmultiplied();
        paint.set_color_rgba8(r, g, b, a);
        paint.anti_alias = true;
        let stroke = Stroke {
            width,
            line_cap: LineCap::Round,
            ..Default::default()
        };
        pm.stroke_path(&path, &paint, &stroke, ts, None);
    }
}

/// Rasterizes a rectangle or an ellipse between two opposite corners
/// (either orientation). `fill` fills the interior (the secondary color);
/// `outline` strokes the boundary with a `width`-wide antialiased stroke
/// (the primary color) — both may be enabled at once, then the fill goes
/// first and the stroke covers it. `outline_pos` decides where that stroke
/// band lies relative to the two mouse points (see [`ShapeOutline`]); the
/// fill always covers exactly the two points. The Tools window never lets
/// both colors be `None`; if they are, nothing is drawn. Returns the dirty
/// rectangle. (The rectangle's corners stay MITER on purpose — the round
/// joins of the open-path tools are a polyline/Bezier thing; a rectangle
/// with rounded corners would be a different shape.)
#[allow(clippy::too_many_arguments)] // the flat paint list the gesture carries (same as layers_window.rs)
pub fn rasterize_shape(
    pixmap: &mut Pixmap,
    kind: ShapeKind,
    from: Pos2,
    to: Pos2,
    width: f32,
    outline: Option<Color32>,
    fill: Option<Color32>,
    outline_pos: ShapeOutline,
    clip: Option<&Mask>,
) -> Option<DirtyRect> {
    let width = width.clamp(1.0, MAX_STROKE_SIZE);
    let (min_x, max_x) = (from.x.min(to.x), from.x.max(to.x));
    let (min_y, max_y) = (from.y.min(to.y), from.y.max(to.y));
    if max_x - min_x < 0.01 || max_y - min_y < 0.01 {
        return None;
    }
    if outline.is_none() && fill.is_none() {
        return None;
    }
    let dirty = shape_dirty_rect(
        min_x,
        min_y,
        max_x,
        max_y,
        width,
        outline,
        outline_pos,
        pixmap.width(),
        pixmap.height(),
    )?;
    paint_clipped(pixmap, dirty, clip, false, |pm, ts, _| {
        paint_shape(pm, ts, kind, from, to, width, outline, fill, outline_pos);
    })
}

/// The preview scratch of a shape commit (owner request 2026-12-06): the
/// SAME paint body, canvas crop and selection clip the commit runs — the
/// ellipse's huge-width preview cannot spike (egui no longer strokes the
/// curve) and the preview cannot differ from the commit. Mirrors the
/// commit's early-outs (a degenerate shape, no colors → nothing).
#[allow(clippy::too_many_arguments)] // the flat paint list the gesture carries (same as layers_window.rs)
pub(crate) fn shape_scratch(
    kind: ShapeKind,
    from: Pos2,
    to: Pos2,
    width: f32,
    outline: Option<Color32>,
    fill: Option<Color32>,
    outline_pos: ShapeOutline,
    canvas: (u32, u32),
    clip: Option<&Mask>,
) -> Option<StrokeScratch> {
    let width = width.clamp(1.0, MAX_STROKE_SIZE);
    let (min_x, max_x) = (from.x.min(to.x), from.x.max(to.x));
    let (min_y, max_y) = (from.y.min(to.y), from.y.max(to.y));
    if max_x - min_x < 0.01 || max_y - min_y < 0.01 {
        return None;
    }
    if outline.is_none() && fill.is_none() {
        return None;
    }
    let dirty = shape_dirty_rect(
        min_x,
        min_y,
        max_x,
        max_y,
        width,
        outline,
        outline_pos,
        canvas.0,
        canvas.1,
    )?;
    build_stroke_scratch(dirty, |pm, ts| {
        paint_shape(pm, ts, kind, from, to, width, outline, fill, outline_pos);
    })
    .map(|mut s| {
        mask_scratch(&mut s.pm, s.x, s.y, clip);
        s
    })
}
