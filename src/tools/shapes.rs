//! The polygon/shape rasterizers behind the Line and Shape tools' commits
//! (pure code motion, owner-approved 2026-11-21 file-guard split): the
//! polyline/Bezier stokers ([`rasterize_polyline`] / [`rasterize_bezier`]),
//! the rectangle/ellipse painter ([`rasterize_shape`]) and the
//! outline-placement math ([`outline_stroke_bounds`]) shared with the Shape
//! panel's placement tests. Everything draws through the parent's
//! [`super::paint_clipped`] pipeline, so an active selection clips these
//! commits the same way it clips the direct strokes; the dirty-rect helper
//! ([`dirty_rect_for`]) is shared with [`super::smooth`]. The preview
//! scratches ([`polyline_scratch`] / [`bezier_scratch`]) run the SAME path
//! builders and the SAME stroke painter the commit runs, so the on-canvas
//! preview is the commit's own output (owner request 2026-12-05: the
//! preview must not differ from the commit).

use super::{
    BezierAnchor, DirtyRect, LineCaps, MAX_STROKE_SIZE, ShapeKind, ShapeOutline, paint_clipped,
};
use crate::selection::Mask;
use eframe::egui::{Color32, Pos2};
use tiny_skia::{
    BlendMode, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Stroke,
    Transform,
};

/// An end's cap anchor: the ENDPOINT with its outward unit tangent (the
/// half-disk's center and orientation).
type CapAnchor = (Pos2, (f32, f32));

/// Padded, canvas-clipped dirty rectangle for a shape whose bounding box
/// (canvas coordinates, any orientation) was painted with `width`-wide
/// strokes — same padding rule as [`draw_segment`].
pub(crate) fn dirty_rect_for(
    pixmap: &Pixmap,
    min_x: f32,
    min_y: f32,
    max_x: f32,
    max_y: f32,
    width: f32,
) -> Option<DirtyRect> {
    padded_rect(
        min_x,
        min_y,
        max_x,
        max_y,
        width,
        pixmap.width(),
        pixmap.height(),
    )
}

/// The padding math of [`dirty_rect_for`] against explicit canvas bounds —
/// shared with the preview scratches (which are canvas-clipped too, so the
/// preview shows exactly what the commit will keep).
fn padded_rect(
    min_x: f32,
    min_y: f32,
    max_x: f32,
    max_y: f32,
    width: f32,
    canvas_w: u32,
    canvas_h: u32,
) -> Option<DirtyRect> {
    let pad = (width * 0.5).ceil() + 2.0;
    let x0 = (min_x - pad).floor().max(0.0) as u32;
    let y0 = (min_y - pad).floor().max(0.0) as u32;
    let x1 = (max_x + pad).ceil().min(canvas_w as f32) as u32;
    let y1 = (max_y + pad).ceil().min(canvas_h as f32) as u32;
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    Some(DirtyRect {
        x: x0,
        y: y0,
        w: x1 - x0,
        h: y1 - y0,
    })
}

/// The bounding box of a point cloud (anchors and control points alike).
fn extent_of(points: impl Iterator<Item = Pos2>) -> Option<(f32, f32, f32, f32)> {
    let mut it = points;
    let first = it.next()?;
    let mut e = (first.x, first.y, first.x, first.y);
    for p in it {
        e = (e.0.min(p.x), e.1.min(p.y), e.2.max(p.x), e.3.max(p.y));
    }
    Some(e)
}

/// A stroke rasterized OFF the layer for the preview overlay: the bitmap
/// covers the stroke's canvas-clipped dirty rect and carries its canvas
/// origin — the overlay uploads it as a texture, so the live preview IS
/// the commit's own rasterizer output (owner request 2026-12-05), canvas
/// crop and selection clip included.
pub(crate) struct StrokeScratch {
    pub pm: Pixmap,
    pub x: u32,
    pub y: u32,
}

/// Normalizes a direction into a unit tuple (`None` when it collapses).
fn outward_dir(d: eframe::egui::Vec2) -> Option<(f32, f32)> {
    let len = d.length();
    (len > 1e-6).then(|| (d.x / len, d.y / len))
}

/// The START endpoint with its outward unit tangent — away from the first
/// distinct neighbor (the entry tangent reversed). `None` when every point
/// collapses onto the first (no direction to hang a cap on).
fn outward_start(points: &[Pos2]) -> Option<CapAnchor> {
    let first = *points.first()?;
    let next = *points
        .iter()
        .skip(1)
        .find(|p| (**p - first).length_sq() > 1e-6)?;
    Some((first, outward_dir(first - next)?))
}

/// The END endpoint with its outward unit tangent — away from the last
/// distinct neighbor.
fn outward_end(points: &[Pos2]) -> Option<CapAnchor> {
    let last = *points.last()?;
    let prev = *points
        .iter()
        .rev()
        .skip(1)
        .find(|p| (**p - last).length_sq() > 1e-6)?;
    Some((last, outward_dir(last - prev)?))
}

/// The Bezier chain flattened into the POLYLINE's own representation — a
/// point chain (each cubic sampled into straight chords, the anchors
/// landing on their samples exactly). The caps scheme NEEDS this: the
/// butt cut of the stroke follows the flattened path's LAST CHORD, and
/// the cap tangent is derived from the same chain (`outward_*`), so the
/// two cut planes agree BY CONSTRUCTION — the owner's single-cap wedge
/// (2026-12-06) came from the stroker's own chord steering away from the
/// curve's derivative. A fully collapsed cubic (a duplicated anchor —
/// double-click commits drop it, but the chain may still carry one) adds
/// no points; a point-shaped cubic with far handles still draws.
const BEZIER_FLATTEN_CHORD: f32 = 4.0;
fn flatten_bezier(anchors: &[BezierAnchor]) -> Option<Vec<Pos2>> {
    let (&first, rest) = anchors.split_first()?;
    let mut pts = Vec::with_capacity(rest.len() * 33 + 1);
    pts.push(first.pos);
    let mut prev = first;
    for a in rest {
        let (p0, c1, c2, p3) = (prev.pos, prev.out_control(), a.in_control(), a.pos);
        if (p3 - p0).length_sq() <= 1e-6 && c1 == p0 && c2 == p3 {
            prev = *a;
            continue; // a fully collapsed cubic: nothing to sample
        }
        // The control-polygon length bounds the curve's length from above
        // — the chord budget follows it, clamped for tiny and huge hulls.
        let hull = (c1 - p0).length() + (c2 - c1).length() + (p3 - c2).length();
        let steps = ((hull / BEZIER_FLATTEN_CHORD).ceil() as usize).clamp(16, 128);
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let u = 1.0 - t;
            pts.push(Pos2::new(
                u * u * u * p0.x
                    + 3.0 * u * u * t * c1.x
                    + 3.0 * u * t * t * c2.x
                    + t * t * t * p3.x,
                u * u * u * p0.y
                    + 3.0 * u * u * t * c1.y
                    + 3.0 * u * t * t * c2.y
                    + t * t * t * p3.y,
            ));
        }
        prev = *a;
    }
    Some(pts)
}

/// The OPEN-path stroke painter shared by the polyline and the Bezier
/// commits (direct layer, masked scratch and preview scratch alike):
/// round JOINS (owner request 2026-12-05 — "smooth at the corners", the
/// miter spikes are gone) and the per-END caps ([`LineCaps`]).
///
/// Both caps on = one `LineCap::Round` stroke; both off = one
/// `LineCap::Butt` stroke — the trivial single-paint looks. ONE cap = a
/// `LineCap::Butt` stroke plus the rounded end's OUTWARD half-disk, with
/// the two paints' COVERAGE ADDED UP (the owner's two reports of
/// 2026-12-06 drove the scheme):
///
/// 1. The single-cap WEDGE ("когда выбран только один Cap то происходит
///    какой-то белый зазор между Cap и линией"): the disk and the stroke
///    partition coverage at the shared butt plane, so a pixel straddling
///    the plane must read c1 + c2 = 1 — two SEQUENTIAL source-over paints
///    leave it at 0.75 and a translucent seam shows through. The paints
///    land on a transparent SCRATCH instead, the disk with
///    [`BlendMode::Plus`] (premultiplied coverage saturates to the
///    union), and the finished coverage transfers to the layer in ONE
///    step — a translucent color still blends with the canvas exactly
///    once. The Bezier is FLATTENED first (`flatten_bezier`), so the
///    stroke's butt plane and the disk's chord are derived from the SAME
///    point chain and coincide exactly (the stroker's own chord and the
///    curve's derivative used to fan apart).
/// 2. The returning-segment CUT ("отключение Cap обрезает и то что не
///    следовало бы" — a kinked line whose second segment comes back): the
///    intermediate round-stroke + half-plane CLIP scheme ate the body
///    BEYOND the cap zone wherever another segment passed behind the
///    plane. The butt cut trims only the path's own end — a returning
///    segment is never touched — and the disk paints ONLY the half-disk
///    beyond the plane, so no clip masks exist anywhere.
///
/// The scratch covers the stroke's own bbox padded by the cap radius, in
/// the pixmap's device space (ts is a translate there). A `None`
/// direction on a rounded end (a fully collapsed neighbor — unreachable
/// for a non-degenerate stroke, see `outward_*`) simply skips the disk:
/// the end stays a butt cut.
#[allow(clippy::too_many_arguments)] // the flat paint list the open-path commit carries
fn paint_open_stroke(
    pm: &mut Pixmap,
    ts: Transform,
    path: &Path,
    width: f32,
    color: Color32,
    caps: LineCaps,
    start_dir: Option<CapAnchor>,
    end_dir: Option<CapAnchor>,
) {
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    let mut paint = Paint::default();
    paint.set_color_rgba8(r, g, b, a);
    paint.anti_alias = true;

    let both = caps.start && caps.end;
    let neither = !caps.start && !caps.end;
    if both || neither {
        // The trivial looks: one paint, no scratch.
        let stroke = Stroke {
            width,
            line_cap: if both { LineCap::Round } else { LineCap::Butt },
            line_join: LineJoin::Round,
            ..Default::default()
        };
        pm.stroke_path(path, &paint, &stroke, ts, None);
        return;
    }

    // ONE cap: the butt stroke and the rounded end's half-disk share a
    // transparent scratch, their coverages ADD UP on it, and the union
    // transfers to the layer as one paint.
    let b = path.bounds();
    let pad = width * 0.5 + 2.0;
    let x0 = ((b.left() + ts.tx - pad).floor().max(0.0) as u32).min(pm.width().saturating_sub(1));
    let y0 = ((b.top() + ts.ty - pad).floor().max(0.0) as u32).min(pm.height().saturating_sub(1));
    let x1 = ((b.right() + ts.tx + pad)
        .ceil()
        .min(pm.width() as f32)
        .max(0.0) as u32)
        .clamp(x0 + 1, pm.width());
    let y1 = ((b.bottom() + ts.ty + pad)
        .ceil()
        .min(pm.height() as f32)
        .max(0.0) as u32)
        .clamp(y0 + 1, pm.height());
    let mut scratch = Pixmap::new(x1 - x0, y1 - y0).expect("the scratch builds");
    // Device space minus the scratch's origin (ts stays a translate).
    let ts_scr = Transform::from_row(
        ts.sx,
        ts.kx,
        ts.ky,
        ts.sy,
        ts.tx - x0 as f32,
        ts.ty - y0 as f32,
    );
    let stroke = Stroke {
        width,
        line_cap: LineCap::Butt,
        line_join: LineJoin::Round,
        ..Default::default()
    };
    scratch.stroke_path(path, &paint, &stroke, ts_scr, None);

    let radius = width * 0.5;
    let mut cap_paint = paint.clone();
    cap_paint.blend_mode = BlendMode::Plus; // premultiplied coverage ADDS
    for (on, dir) in [(caps.start, start_dir), (caps.end, end_dir)] {
        let Some((at, (dx, dy))) = dir else {
            continue;
        };
        if !on {
            continue;
        }
        // The outward half-disk: a sampled 180° arc closed by the flat
        // chord that sits exactly ON the butt cut — the two coverages
        // partition at the chord and ADD to a full pixel.
        let mut builder = PathBuilder::new();
        let steps = 24;
        for i in 0..=steps {
            let t = std::f32::consts::PI * i as f32 / steps as f32 - std::f32::consts::FRAC_PI_2;
            let (c, s) = (t.cos(), t.sin());
            let x = dx * c - dy * s;
            let y = dy * c + dx * s;
            let px = at.x + x * radius;
            let py = at.y + y * radius;
            if i == 0 {
                builder.move_to(px, py);
            } else {
                builder.line_to(px, py);
            }
        }
        builder.close();
        let Some(cap_path) = builder.finish() else {
            continue;
        };
        scratch.fill_path(&cap_path, &cap_paint, FillRule::Winding, ts_scr, None);
    }
    pm.draw_pixmap(
        x0 as i32,
        y0 as i32,
        scratch.as_ref(),
        &PixmapPaint::default(),
        Transform::identity(),
        None,
    );
}

/// The dot the degenerate cases draw (every point collapsed): a filled
/// circle of the stroke diameter — exactly what a round cap leaves. Both
/// caps OFF draw nothing (a zero-length butt stroke is nothing — the no-op
/// gesture rule then keeps the commit away).
fn paint_degenerate_dot(
    pm: &mut Pixmap,
    ts: Transform,
    at: Pos2,
    width: f32,
    color: Color32,
    caps: LineCaps,
) {
    if !caps.start && !caps.end {
        return;
    }
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    let mut builder = PathBuilder::new();
    builder.push_circle(at.x, at.y, width * 0.5);
    let Some(path) = builder.finish() else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_color_rgba8(r, g, b, a);
    paint.anti_alias = true;
    pm.fill_path(&path, &paint, FillRule::Winding, ts, None);
}

/// Whether the extent collapses to a point in both dimensions.
fn degenerate(min_x: f32, min_y: f32, max_x: f32, max_y: f32) -> bool {
    (max_x - min_x) < 0.01 && (max_y - min_y) < 0.01
}

/// Rasterizes a polyline with ANTIALIASING, round JOINS (owner request
/// 2026-12-05: smooth corners — the former miter spikes are gone) and the
/// per-END caps ([`LineCaps`], owner request 2026-12-05). One point draws
/// a dot — or nothing when both caps are off; two points draw a straight
/// line — both used by the Line tool to commit its preview (owner request
/// 2026-11-10). Returns the dirty rectangle.
pub fn rasterize_polyline(
    pixmap: &mut Pixmap,
    points: &[Pos2],
    width: f32,
    color: Color32,
    caps: LineCaps,
    clip: Option<&Mask>,
) -> Option<DirtyRect> {
    let width = width.clamp(1.0, MAX_STROKE_SIZE);
    let &first = points.first()?;
    let (min_x, min_y, max_x, max_y) = extent_of(points.iter().copied())?;
    let dirty = dirty_rect_for(pixmap, min_x, min_y, max_x, max_y, width)?;

    // A single point (or a fully degenerate bbox) cannot be stroked:
    // tiny-skia rejects paths whose bounds have zero width/height. Draw a
    // round dot instead — unless both caps are off, when nothing is drawn.
    if degenerate(min_x, min_y, max_x, max_y) {
        if !caps.start && !caps.end {
            return None;
        }
        return paint_clipped(pixmap, dirty, clip, false, |pm, ts, _| {
            paint_degenerate_dot(pm, ts, first, width, color, caps);
        });
    }

    let mut pts = points.to_vec();
    nudge_degenerate_chain(&mut pts, min_x, min_y, max_x, max_y);
    let path = chain_path(&pts)?;
    let (start_dir, end_dir) = (outward_start(&pts), outward_end(&pts));
    paint_clipped(pixmap, dirty, clip, false, |pm, ts, _| {
        paint_open_stroke(pm, ts, &path, width, color, caps, start_dir, end_dir);
    })
}

/// The point chain's stroke path: straight segments through the points —
/// the SAME chain the cap tangents are derived from (`outward_*`), which
/// is the whole point of the caps scheme (the two cut planes must agree).
fn chain_path(points: &[Pos2]) -> Option<Path> {
    let (&first, rest) = points.split_first()?;
    let mut builder = PathBuilder::new();
    builder.move_to(first.x, first.y);
    for p in rest {
        builder.line_to(p.x, p.y);
    }
    builder.finish()
}

/// Nudges the chain's FINAL point by a subpixel epsilon when the chain is
/// perfectly horizontal or vertical (zero-height/width path bounds, which
/// tiny-skia rejects — far below one pixel, invisible at any zoom). Runs
/// on the chain BEFORE both the path and the cap tangents are derived, so
/// the butt cut and the cap chord keep agreeing even here.
fn nudge_degenerate_chain(points: &mut [Pos2], min_x: f32, min_y: f32, max_x: f32, max_y: f32) {
    let Some(last) = points.last_mut() else {
        return;
    };
    if (max_y - min_y) < 0.01 {
        last.y += 0.01;
    } else if (max_x - min_x) < 0.01 {
        last.x += 0.01;
    }
}

/// The Bezier chain's hull extent: every anchor AND every control point
/// (the curve stays inside its control hull, so the hull bounds it).
fn bezier_extent(anchors: &[BezierAnchor]) -> Option<(f32, f32, f32, f32)> {
    extent_of(
        anchors
            .iter()
            .flat_map(|a| [a.pos, a.in_control(), a.out_control()]),
    )
}

/// Rasterizes a Bezier line ([`LineMode::Bezier`], owner request
/// 2026-12-05): the cubic chain through the anchors' handles, antialiased,
/// round JOINS, per-END caps ([`LineCaps`]). One anchor draws a dot (or
/// nothing when both caps are off). Returns the dirty rectangle.
pub fn rasterize_bezier(
    pixmap: &mut Pixmap,
    anchors: &[BezierAnchor],
    width: f32,
    color: Color32,
    caps: LineCaps,
    clip: Option<&Mask>,
) -> Option<DirtyRect> {
    let width = width.clamp(1.0, MAX_STROKE_SIZE);
    let (&first, _) = anchors.split_first()?;
    let (min_x, min_y, max_x, max_y) = bezier_extent(anchors)?;
    let dirty = dirty_rect_for(pixmap, min_x, min_y, max_x, max_y, width)?;

    if degenerate(min_x, min_y, max_x, max_y) {
        if !caps.start && !caps.end {
            return None;
        }
        return paint_clipped(pixmap, dirty, clip, false, |pm, ts, _| {
            paint_degenerate_dot(pm, ts, first.pos, width, color, caps);
        });
    }

    let mut pts = flatten_bezier(anchors)?;
    nudge_degenerate_chain(&mut pts, min_x, min_y, max_x, max_y);
    let path = chain_path(&pts)?;
    let (start_dir, end_dir) = (outward_start(&pts), outward_end(&pts));
    paint_clipped(pixmap, dirty, clip, false, |pm, ts, _| {
        paint_open_stroke(pm, ts, &path, width, color, caps, start_dir, end_dir);
    })
}

/// Rasterizes the stroke into a fresh canvas-clipped bitmap positioned at
/// the dirty rect's origin — the shared body of the preview scratches (the
/// commit's own path builders and stroke painter, owner request
/// 2026-12-05).
fn build_stroke_scratch(
    dirty: DirtyRect,
    paint: impl FnOnce(&mut Pixmap, Transform),
) -> Option<StrokeScratch> {
    let mut pm = Pixmap::new(dirty.w.max(1), dirty.h.max(1))?;
    let ts = Transform::from_translate(-(dirty.x as f32), -(dirty.y as f32));
    paint(&mut pm, ts);
    Some(StrokeScratch {
        pm,
        x: dirty.x,
        y: dirty.y,
    })
}

/// The selection clip on a preview scratch: the commit transfers only
/// masked pixels, so the preview must not show paint where the mask is
/// off — clear every masked-out pixel (the same rule `stamp_masked`
/// applies at the transfer).
fn mask_scratch(pm: &mut Pixmap, x: u32, y: u32, clip: Option<&Mask>) {
    let Some(mask) = clip else {
        return;
    };
    let (w, h) = (pm.width() as i64, pm.height() as i64);
    let pixels = pm.pixels_mut();
    for py in 0..h {
        for px in 0..w {
            if !mask.get(x as i64 + px, y as i64 + py) {
                let idx = (py * w + px) as usize;
                pixels[idx] = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 0)
                    .expect("zero color is always valid");
            }
        }
    }
}

/// The preview scratch of a polyline commit: the SAME path builder, stroke
/// painter, canvas crop and selection clip the commit runs — rasterized
/// off the layer for the overlay texture (owner request 2026-12-05).
pub(crate) fn polyline_scratch(
    points: &[Pos2],
    width: f32,
    color: Color32,
    caps: LineCaps,
    canvas: (u32, u32),
    clip: Option<&Mask>,
) -> Option<StrokeScratch> {
    let width = width.clamp(1.0, MAX_STROKE_SIZE);
    let &first = points.first()?;
    let (min_x, min_y, max_x, max_y) = extent_of(points.iter().copied())?;
    let dirty = padded_rect(min_x, min_y, max_x, max_y, width, canvas.0, canvas.1)?;
    build_stroke_scratch(dirty, |pm, ts| {
        if degenerate(min_x, min_y, max_x, max_y) {
            paint_degenerate_dot(pm, ts, first, width, color, caps);
            return;
        }
        let mut pts = points.to_vec();
        nudge_degenerate_chain(&mut pts, min_x, min_y, max_x, max_y);
        let Some(path) = chain_path(&pts) else {
            return;
        };
        paint_open_stroke(
            pm,
            ts,
            &path,
            width,
            color,
            caps,
            outward_start(&pts),
            outward_end(&pts),
        );
    })
    .map(|mut s| {
        mask_scratch(&mut s.pm, s.x, s.y, clip);
        s
    })
}

/// The preview scratch of a Bezier commit — the Bezier twin of
/// [`polyline_scratch`].
pub(crate) fn bezier_scratch(
    anchors: &[BezierAnchor],
    width: f32,
    color: Color32,
    caps: LineCaps,
    canvas: (u32, u32),
    clip: Option<&Mask>,
) -> Option<StrokeScratch> {
    let width = width.clamp(1.0, MAX_STROKE_SIZE);
    let &first = anchors.first()?;
    let (min_x, min_y, max_x, max_y) = bezier_extent(anchors)?;
    let dirty = padded_rect(min_x, min_y, max_x, max_y, width, canvas.0, canvas.1)?;
    build_stroke_scratch(dirty, |pm, ts| {
        if degenerate(min_x, min_y, max_x, max_y) {
            paint_degenerate_dot(pm, ts, first.pos, width, color, caps);
            return;
        }
        let mut pts = flatten_bezier(anchors).expect("the chain flattens");
        nudge_degenerate_chain(&mut pts, min_x, min_y, max_x, max_y);
        let Some(path) = chain_path(&pts) else {
            return;
        };
        paint_open_stroke(
            pm,
            ts,
            &path,
            width,
            color,
            caps,
            outward_start(&pts),
            outward_end(&pts),
        );
    })
    .map(|mut s| {
        mask_scratch(&mut s.pm, s.x, s.y, clip);
        s
    })
}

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
