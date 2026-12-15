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

use super::{BezierAnchor, DirtyRect, LineCaps, MAX_STROKE_SIZE, paint_clipped};
use crate::selection::Mask;
use eframe::egui::{Color32, Pos2};
use tiny_skia::{Pixmap, Transform};

mod open_stroke;
mod outline;

pub(crate) use open_stroke::Junction;
#[cfg(test)]
pub(crate) use open_stroke::disk_steps_for_test;
use open_stroke::{degenerate, paint_degenerate_dot, paint_open_stroke};
#[cfg(test)]
pub(crate) use outline::outline_stroke_bounds;
pub use outline::rasterize_shape;
pub(crate) use outline::shape_scratch;

/// An end's cap anchor: the ENDPOINT with its outward unit tangent (the
/// half-disk's center and orientation).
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
/// `pub(crate)`: the multi-calque preview flattens its PARTIAL anchor
/// windows through the same sampler, so a layer's chain starts and ends
/// on its window's anchors exactly like the whole chain does.
const BEZIER_FLATTEN_CHORD: f32 = 4.0;
pub(crate) fn flatten_bezier(anchors: &[BezierAnchor]) -> Option<Vec<Pos2>> {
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
    paint_clipped(pixmap, dirty, clip, false, |pm, ts, _| {
        paint_open_stroke(pm, ts, &pts, width, color, caps, None, None);
    })
}

/// Rasterizes a PARTIAL open chain into a fresh canvas-clipped bitmap
/// positioned at its own dirty rect — the multi-calque line preview's
/// layer builder (frozen prefix / tail / suffix, owner request
/// 2026-12-07). The same painter the commit runs, with the chain's two
/// junction ends carrying their [`Junction`] specs; a junction end never
/// carries a cap. A chain whose extent collapses draws NOTHING (the
/// caller falls back to the whole-chain scratch, whose degenerate branch
/// owns the dot).
#[allow(clippy::too_many_arguments)] // the chain's flat paint spec (junction pair + caps + ink)
pub(crate) fn open_chain_scratch(
    points: &[Pos2],
    width: f32,
    color: Color32,
    caps: LineCaps,
    canvas: (u32, u32),
    clip: Option<&Mask>,
    open_start: Option<Junction>,
    open_end: Option<Junction>,
) -> Option<StrokeScratch> {
    let width = width.clamp(1.0, MAX_STROKE_SIZE);
    let (min_x, min_y, max_x, max_y) = extent_of(points.iter().copied())?;
    if degenerate(min_x, min_y, max_x, max_y) {
        return None;
    }
    let dirty = padded_rect(min_x, min_y, max_x, max_y, width, canvas.0, canvas.1)?;
    let mut pts = points.to_vec();
    nudge_degenerate_chain(&mut pts, min_x, min_y, max_x, max_y);
    build_stroke_scratch(dirty, |pm, ts| {
        paint_open_stroke(pm, ts, &pts, width, color, caps, open_start, open_end);
    })
    .map(|mut s| {
        mask_scratch(&mut s.pm, s.x, s.y, clip);
        s
    })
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
    // The extent comes from the FLATTENED chain, not from the anchors and
    // handles: the curve always lives inside the handles' hull, but a
    // handle pulled far off the curve would inflate the dirty rect (and
    // the preview scratch that crops it) with a band the stroke never
    // touches — the owner's drag-lag on long-handle Beziers.
    let mut pts = flatten_bezier(anchors)?;
    let (min_x, min_y, max_x, max_y) = extent_of(pts.iter().copied())?;
    let dirty = dirty_rect_for(pixmap, min_x, min_y, max_x, max_y, width)?;

    if degenerate(min_x, min_y, max_x, max_y) {
        if !caps.start && !caps.end {
            return None;
        }
        return paint_clipped(pixmap, dirty, clip, false, |pm, ts, _| {
            paint_degenerate_dot(pm, ts, first.pos, width, color, caps);
        });
    }

    nudge_degenerate_chain(&mut pts, min_x, min_y, max_x, max_y);
    paint_clipped(pixmap, dirty, clip, false, |pm, ts, _| {
        paint_open_stroke(pm, ts, &pts, width, color, caps, None, None);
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
        paint_open_stroke(pm, ts, &pts, width, color, caps, None, None);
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
    // The same flattened-chain extent as the commit (a far-pulled handle
    // must not inflate the preview scratch).
    let mut pts = flatten_bezier(anchors).expect("the chain flattens");
    let (min_x, min_y, max_x, max_y) = extent_of(pts.iter().copied())?;
    let dirty = padded_rect(min_x, min_y, max_x, max_y, width, canvas.0, canvas.1)?;
    build_stroke_scratch(dirty, |pm, ts| {
        if degenerate(min_x, min_y, max_x, max_y) {
            paint_degenerate_dot(pm, ts, first.pos, width, color, caps);
            return;
        }
        nudge_degenerate_chain(&mut pts, min_x, min_y, max_x, max_y);
        paint_open_stroke(pm, ts, &pts, width, color, caps, None, None);
    })
    .map(|mut s| {
        mask_scratch(&mut s.pm, s.x, s.y, clip);
        s
    })
}
