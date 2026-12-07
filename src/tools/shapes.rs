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

/// The outward tangents of a Bezier anchor chain: at the START away from
/// the segment's leaving control (`handle_out`, falling back to the chord
/// away from the next anchor when the segment runs straight), at the END
/// away from the arriving control.
fn bezier_outward(anchors: &[BezierAnchor]) -> (Option<CapAnchor>, Option<CapAnchor>) {
    let start = anchors.first().and_then(|a| {
        let at = a.pos;
        Some((
            at,
            outward_dir(a.pos - a.out_control()).or_else(|| {
                let next = anchors.get(1)?.pos;
                outward_dir(at - next)
            })?,
        ))
    });
    let end = anchors.last().and_then(|a| {
        let at = a.pos;
        Some((
            at,
            outward_dir(a.pos - a.in_control()).or_else(|| {
                let prev = anchors.get(anchors.len().checked_sub(2)?)?.pos;
                outward_dir(at - prev)
            })?,
        ))
    });
    (start, end)
}

/// The OPEN-path stroke painter shared by the polyline and the Bezier
/// commits (direct layer, masked scratch and preview scratch alike):
/// round JOINS (owner request 2026-12-05 — "smooth at the corners", the
/// miter spikes are gone) and the per-END caps ([`LineCaps`]). The whole
/// shape is ONE `LineCap::Round` stroke; every end WITHOUT a cap is cut
/// off by a half-plane CLIP mask sitting exactly on that end's cap plane
/// (through the endpoint, ⊥ the outward tangent, the inner side kept) —
/// so the flat cut survives and the rounded ends keep their caps.
///
/// One paint for the whole shape (owner report 2026-12-06: "когда выбран
/// только один Cap то происходит какой-то белый зазор между Cap и
/// линией"): the former scheme stroked with `LineCap::Butt` and filled an
/// outward half-disk per rounded end — two paints whose cut planes only
/// coincide for polylines (there the butt cut follows the last segment,
/// the same direction the cap tangent uses). A Bezier's butt cut follows
/// the FLATTENER's last chord, while the cap tangent follows the curve's
/// END DERIVATIVE — the two planes meet at the endpoint but fan apart
/// across the stroke width, and a wedge of unpainted canvas opened
/// between the body and the cap (the owner's screenshots). The clip cut
/// sits ON the cap's own plane, the shape is one continuous coverage —
/// no seam, no wedge, and a translucent color still blends exactly once.
///
/// A `None` direction on an uncapped end (a fully collapsed neighbor —
/// unreachable for a non-degenerate stroke, see `outward_*`) leaves that
/// end rounded rather than cut: a cap is the safer default there.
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
    let stroke = Stroke {
        width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    };
    let trim = end_trim_clip(pm.width(), pm.height(), ts, caps, start_dir, end_dir);
    pm.stroke_path(path, &paint, &stroke, ts, trim.as_ref());
}

/// The uncapped ends' half-plane clip mask: for every end whose cap is
/// OFF (and whose direction is known), one rectangular half-plane whose
/// edge runs THROUGH the endpoint ⊥ the outward tangent and whose body
/// covers the stroke's INNER side — clipping the single round stroke
/// there leaves exactly a flat butt cut (the old `LineCap::Butt` look,
/// the same plane the cap disk's chord would sit on). `None` = both caps
/// on (nothing to cut), or a degenerate intersection. The mask lives in
/// the pixmap's pixel space, so the anchors are transformed by `ts` first
/// (the stroke path itself is transformed the same way by `stroke_path`).
///
/// The region is the INTERSECTION of the inner half-planes, not their
/// union: each uncapped end's plane must cut ITS OWN round cap, and with
/// BOTH ends flat the two planes cross-clip each other's caps too — a
/// cap painted beyond its endpoint would otherwise survive on the other
/// end's inner side (the "both flat" checkbox case painted round caps
/// until this was an intersection). The intersection of half-planes is
/// convex, so its contour is rebuilt from the candidate vertices — the
/// inner corners of the work rect, each cut line's crossings with the
/// rect edges, and the cut lines' own crossing — ordered around their
/// centroid.
fn end_trim_clip(
    w: u32,
    h: u32,
    ts: Transform,
    caps: LineCaps,
    start_dir: Option<CapAnchor>,
    end_dir: Option<CapAnchor>,
) -> Option<tiny_skia::Mask> {
    // The cut lines: the endpoint anchor and the OUTWARD unit tangent, in
    // device space (ts is a translate for the direct layer and the scratch
    // alike; the tangent goes through as a VECTOR and is renormalized).
    let mut ends: Vec<(f32, f32, f32, f32)> = Vec::with_capacity(2);
    for (on, dir) in [(caps.start, start_dir), (caps.end, end_dir)] {
        let Some((at, (dx, dy))) = (!on).then_some(dir).flatten() else {
            continue;
        };
        let ax = ts.sx * at.x + ts.kx * at.y + ts.tx;
        let ay = ts.ky * at.x + ts.sy * at.y + ts.ty;
        let ddx = ts.sx * dx + ts.kx * dy;
        let ddy = ts.ky * dx + ts.sy * dy;
        let len = (ddx * ddx + ddy * ddy).sqrt();
        ends.push((ax, ay, ddx / len, ddy / len));
    }
    if ends.is_empty() {
        return None;
    }
    // Inside = on the INNER side of every cut plane (the outward tangent
    // points away from the body, so inner is dot ≤ 0).
    let inside = |x: f32, y: f32| {
        ends.iter()
            .all(|&(ax, ay, ux, uy)| ux * (x - ax) + uy * (y - ay) <= 1e-3)
    };
    // The work rect: far beyond the pixmap in every direction (the stroke
    // never reaches farther than its own bbox, well inside this).
    let b = (w.max(h) as f32) * 2.0;
    let rect = [
        (-b, -b),
        (w as f32 + b, -b),
        (w as f32 + b, h as f32 + b),
        (-b, h as f32 + b),
    ];
    let mut pts: Vec<(f32, f32)> = Vec::with_capacity(8);
    for &(x, y) in &rect {
        if inside(x, y) {
            pts.push((x, y));
        }
    }
    for &(ax, ay, ux, uy) in &ends {
        for i in 0..4 {
            let (x1, y1) = rect[i];
            let (x2, y2) = rect[(i + 1) % 4];
            let d1 = ux * (x1 - ax) + uy * (y1 - ay);
            let d2 = ux * (x2 - ax) + uy * (y2 - ay);
            if (d1 > 0.0) == (d2 > 0.0) {
                continue; // the edge stays on one side of the cut line
            }
            let t = d1 / (d1 - d2);
            let (x, y) = (x1 + (x2 - x1) * t, y1 + (y2 - y1) * t);
            if inside(x, y) {
                pts.push((x, y));
            }
        }
    }
    if ends.len() == 2 {
        let (ax1, ay1, ux1, uy1) = ends[0];
        let (ax2, ay2, ux2, uy2) = ends[1];
        let det = ux1 * uy2 - ux2 * uy1;
        if det.abs() > 1e-9 {
            // The two cut planes meet: that corner belongs to the region.
            let c1 = ux1 * ax1 + uy1 * ay1;
            let c2 = ux2 * ax2 + uy2 * ay2;
            let x = (c1 * uy2 - c2 * uy1) / det;
            let y = (ux1 * c2 - ux2 * c1) / det;
            if inside(x, y) {
                pts.push((x, y));
            }
        }
    }
    if pts.len() < 3 {
        // Degenerate (unreachable for a valid open stroke): leave the
        // stroke uncut rather than blank.
        return None;
    }
    // Convex order around the centroid, with near-duplicate vertices
    // dropped (a corner can arrive from several candidate rules).
    let cx = pts.iter().map(|p| p.0).sum::<f32>() / pts.len() as f32;
    let cy = pts.iter().map(|p| p.1).sum::<f32>() / pts.len() as f32;
    pts.sort_by(|a, b| {
        let ang = |p: &(f32, f32)| (p.1 - cy).atan2(p.0 - cx);
        ang(a).total_cmp(&ang(b))
    });
    pts.dedup_by(|a, b| (a.0 - b.0).hypot(a.1 - b.1) < 1e-3);
    if pts.len() < 3 {
        return None;
    }
    let mut builder = PathBuilder::new();
    for (i, (x, y)) in pts.iter().enumerate() {
        if i == 0 {
            builder.move_to(*x, *y);
        } else {
            builder.line_to(*x, *y);
        }
    }
    builder.close();
    let path = builder.finish()?;
    let mut mask = tiny_skia::Mask::new(w, h)?;
    mask.fill_path(&path, FillRule::Winding, true, Transform::identity());
    Some(mask)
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

    let path = polyline_path(points, min_x, min_y, max_x, max_y)?;
    let (start_dir, end_dir) = (outward_start(points), outward_end(points));
    paint_clipped(pixmap, dirty, clip, false, |pm, ts, _| {
        paint_open_stroke(pm, ts, &path, width, color, caps, start_dir, end_dir);
    })
}

/// The polyline's stroke path: the point chain, with the FINAL point
/// nudged by a subpixel epsilon when the chain is perfectly horizontal or
/// vertical (zero-height/width path bounds, which tiny-skia rejects — far
/// below one pixel, invisible at any zoom).
fn polyline_path(points: &[Pos2], min_x: f32, min_y: f32, max_x: f32, max_y: f32) -> Option<Path> {
    let (&first, rest) = points.split_first()?;
    let last_index = rest.len().saturating_sub(1);
    let mut builder = PathBuilder::new();
    builder.move_to(first.x, first.y);
    for (i, p) in rest.iter().enumerate() {
        let (x, y) = if i == last_index && (max_y - min_y) < 0.01 {
            (p.x, p.y + 0.01)
        } else if i == last_index && (max_x - min_x) < 0.01 {
            (p.x + 0.01, p.y)
        } else {
            (p.x, p.y)
        };
        builder.line_to(x, y);
    }
    builder.finish()
}

/// The Bezier chain's stroke path: one cubic per anchor pair, steered by
/// the anchors' handles (`None` = the anchor itself, a straight run).
fn bezier_path(anchors: &[BezierAnchor]) -> Option<Path> {
    let (&first, rest) = anchors.split_first()?;
    let mut builder = PathBuilder::new();
    builder.move_to(first.pos.x, first.pos.y);
    let mut prev = first;
    for a in rest {
        builder.cubic_to(
            prev.out_control().x,
            prev.out_control().y,
            a.in_control().x,
            a.in_control().y,
            a.pos.x,
            a.pos.y,
        );
        prev = *a;
    }
    builder.finish()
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

    let path = bezier_path(anchors)?;
    let (start_dir, end_dir) = bezier_outward(anchors);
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
        let Some(path) = polyline_path(points, min_x, min_y, max_x, max_y) else {
            return;
        };
        paint_open_stroke(
            pm,
            ts,
            &path,
            width,
            color,
            caps,
            outward_start(points),
            outward_end(points),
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
    let (start_dir, end_dir) = bezier_outward(anchors);
    build_stroke_scratch(dirty, |pm, ts| {
        if degenerate(min_x, min_y, max_x, max_y) {
            paint_degenerate_dot(pm, ts, first.pos, width, color, caps);
            return;
        }
        let Some(path) = bezier_path(anchors) else {
            return;
        };
        paint_open_stroke(pm, ts, &path, width, color, caps, start_dir, end_dir);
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
