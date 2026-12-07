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
    BlendMode, FillRule, LineCap, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Stroke, Transform,
};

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

/// The junction end of a PARTIAL open chain (the multi-calque line
/// preview's frozen-prefix / tail / suffix split, owner request
/// 2026-12-07): the chain butts at the shared anchor and the OTHER side's
/// sample-step direction there is all this side needs to extend its body
/// across the joint. Both sides of a junction receive the SAME pair of
/// steps (each passes its own to the other), so both compute the same
/// turn angle and their extensions meet on the same bisector; exactly
/// ONE side (`disk_mine` — the static one) draws the junction's full
/// disk, which keeps the split union gap-free at ANY turn angle even
/// where the extensions stop.
#[derive(Clone, Copy)]
pub(crate) struct Junction {
    /// The other side's forward sample-step at the shared anchor: for an
    /// `open_end` junction the step LEAVING it (the neighbor continues
    /// forward), for an `open_start` junction the step ARRIVING at it.
    pub step: eframe::egui::Vec2,
    /// This side draws the junction disk (the full half-width circle at
    /// the shared anchor).
    pub disk_mine: bool,
}

/// The open-path stroke painter shared by the polyline and the Bezier
/// commits (direct layer, masked scratch and preview scratch alike) and
/// by the multi-calque preview's partial chains: antialiased, round JOINS
/// (owner request 2026-12-05 — "smooth at the corners", the miter spikes
/// are gone) and the per-END caps ([`LineCaps`]).
///
/// EVERY caps combination paints as ONE `FillRule::Winding` fill of the
/// stroke's own SILHOUETTE ([`open_silhouette_path`]) — one kitchen for
/// cap and no-cap alike (owner request 2026-12-07, "нужно рисовать без
/// Cap и с Cap в одном месте, чтобы меньше плодить разного кода"): the
/// library stroker lane is gone entirely (it could not do per-END caps,
/// and it folds on tight curvature — the small-shape hole of 2026-12-06
/// was its work). The chain's stroke is EXACTLY the union of the
/// segments' half-width rectangles (their ends are the butt cuts) and
/// half-width disks (the round joins at the inner vertices, the cap
/// half-disks at the rounded ends), and winding merges the overlaps into
/// one coverage — the cap disk and the butt plane ADD UP (a pixel
/// straddling the plane reads c1 + c2 = 1), so the owner's two reports of
/// 2026-12-06 stay fixed: no single-cap wedge, no returning-segment cut
/// (a butt cut only trims the path's own end, and no clip masks exist),
/// a translucent color still blends exactly once. The paint runs
/// DIRECTLY on the layer — the owner's speed report 2026-12-07 ("теперь
/// алгоритм когда один из Cap выключен очень неэффективен"): the V99
/// one-cap lane zeroed a bbox-sized scratch, stroked it, disked it and
/// blitted the whole box back EVERY frame; the silhouette is one fill and
/// no intermediate buffer at all. The Bezier stays FLATTENED first
/// (`flatten_bezier`): the chain is what both the stroke and the
/// silhouette derive from, so the planes coincide by construction.
#[allow(clippy::too_many_arguments)] // the chain's flat paint spec (junction pair + caps + ink)
fn paint_open_stroke(
    pm: &mut Pixmap,
    ts: Transform,
    points: &[Pos2],
    width: f32,
    color: Color32,
    caps: LineCaps,
    open_start: Option<Junction>,
    open_end: Option<Junction>,
) {
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    let mut paint = Paint::default();
    paint.set_color_rgba8(r, g, b, a);
    paint.anti_alias = true;

    let Some(path) = open_silhouette_path(points, caps, width, open_start, open_end) else {
        return;
    };
    pm.fill_path(&path, &paint, FillRule::Winding, ts, None);
}

/// The ONE-cap open path as a single-fill silhouette (see
/// [`paint_open_stroke`]): the chain's samples are FOLDED into chords
/// whose sag stays under [`MAX_CHORD_SAG`] px (the strip ⊥ the group's
/// chord covers the group's samples exactly as a per-sample strip would —
/// the silhouette's edge stays on the stroker's edge), every group
/// contributes ONE half-width rectangle (⊥ its chord), every STEEP inner
/// joint (a turn steeper than [`KINK_ANGLE`]) contributes its half-width
/// disk (the round join the chain's own stroke would make), and every
/// CAPPED end contributes the cap disk (its far half is the cap, its near
/// half is covered by the body). `FillRule::Winding` unions the
/// overlapping subpaths into one coverage — including a self-crossing
/// chain's. The disks are wound the same direction as the rectangles
/// (`push_disk`) — opposite windings would zero the overlap.
///
/// The SMOOTH joints need no disks: each rectangle grows toward its
/// smooth joint by exactly the distance at which the neighbors' OUTER
/// edges meet on the joint's bisector (`r·tan(θ/2)`, plus a quarter
/// pixel of antialias margin), so the wedge-shaped gap between the edges
/// is closed by the rectangles themselves. This is what keeps the path
/// LIGHT: the gates lane charges ~50 us PER PATH SUBPATH (a one-rect fill
/// of a 1600×800 box costs 4.6 ms — measured 2026-12-07), so a Bezier
/// chain with a sample every couple of pixels is priced by its SUBPATH
/// count, not its length: a disk per sample (the V100 scheme) built a
/// ~40-thousand-node path and took 55 ms per frame; per-sample rectangles
/// (the V100 fix's first cut) still took ~19 ms for 768 subpaths. The
/// fold keeps the SAME coverage at ~1/3 the subpaths. Per-sample geometry
/// also SPILLED OVER the butt plane at the uncapped ends — a disk or a
/// strip centered a couple of pixels from the end reaches over it and
/// paints a round cap where the checkbox says butt (the owner's report
/// 2026-12-07: "не работает отключение Cap в безье если хотя бы один Cap
/// включён"). With the fold the uncapped ends stay exact butt cuts (a
/// rectangle end exactly at the endpoint, ⊥ its chord), and a steep
/// joint's disk may reach over an uncapped plane exactly as the stroker's
/// round JOIN would — that overhang is the body's own join, not a cap.
fn open_silhouette_path(
    points: &[Pos2],
    caps: LineCaps,
    width: f32,
    open_start: Option<Junction>,
    open_end: Option<Junction>,
) -> Option<Path> {
    const JOINT_ANGLE: f32 = 0.2094; // 12 degrees
    let radius = width * 0.5;
    let n = points.len();
    if n < 2 {
        return None;
    }

    // The junction ends (the multi-calque preview's partial chains): the
    // extension the junction's smooth turn needs, computed ONCE — both
    // sides of a junction derive it from the SAME fixed step pair, so
    // their extensions meet on the same bisector exactly as the fold's
    // own group-boundary extensions do. ZERO at a kink-steep turn (the
    // junction disk covers that wedge) and at a real line end (the butt
    // cut stays exact).
    let first_step = points[1] - points[0];
    let last_step = points[n - 1] - points[n - 2];
    let start_ext = open_start
        .map(|j| junction_ext(j.step, first_step, radius))
        .unwrap_or(0.0);
    let end_ext = open_end
        .map(|j| junction_ext(last_step, j.step, radius))
        .unwrap_or(0.0);

    // Fold the samples into chords: group [i, j] is valid while its sag
    // (the max deviation of the group's inner samples from the group's
    // chord) stays under MAX_CHORD_SAG, the chord stays short, and the
    // turn INTO the next sample stays under JOINT_ANGLE (a smoother-than-
    // 12° joint is bridged by the rectangles' extension; steeper turns
    // stop the group and get a disk). The sag budget pins the silhouette's
    // edge to the stroker's edge — the fold must not reshape the stroke.
    let mut groups: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i < n - 1 {
        let mut j = i + 1;
        while j < n - 1 {
            let chord = points[j + 1] - points[i];
            let len = chord.length();
            if len > 16.0 {
                break;
            }
            let u = chord / len;
            let mut dev = 0.0_f32;
            for p in &points[i + 1..=j] {
                let v = *p - points[i];
                dev = dev.max((v - u * v.dot(u)).length());
            }
            if dev > MAX_CHORD_SAG {
                break;
            }
            let next = points[j + 1] - points[j];
            let nlen = next.length();
            if nlen > 1e-6 {
                let cos = (u.dot(next) / nlen).clamp(-1.0, 1.0);
                if cos.acos() > JOINT_ANGLE {
                    break;
                }
            }
            j += 1;
        }
        groups.push((i, j));
        i = j;
    }
    // The steep joints: per-SAMPLE turn steeper than KINK_ANGLE (a real
    // kink — a polyline vertex or a handle-driven cusp).
    let mut kink = vec![false; n];
    for k in 1..n - 1 {
        let (d0, d1) = (points[k] - points[k - 1], points[k + 1] - points[k]);
        let (l0, l1) = (d0.length(), d1.length());
        if l0 < 1e-6 || l1 < 1e-6 {
            kink[k] = true;
            continue;
        }
        let cos = (d0.dot(d1) / (l0 * l1)).clamp(-1.0, 1.0);
        if cos.acos() > KINK_ANGLE {
            kink[k] = true;
        }
    }

    let mut builder = PathBuilder::new();
    for g in 0..groups.len() {
        let (i, j) = groups[g];
        let (a, b) = (points[i], points[j]);
        let d = b - a;
        let len = d.length();
        if len <= f32::EPSILON {
            continue; // a collapsed group: the joint disks cover it
        }
        let t = d / len;
        let (px, py) = (-t.y * radius, t.x * radius);
        // The extension at each end: the distance at which the NEXT
        // group's outer edge meets this one's on the joint's bisector —
        // zero at the outer ends (the butt cut stays exact; a capped
        // end's disk paints over it anyway).
        let prev_ext = |k: usize| -> f32 {
            // the turn INTO group g at its start point (between the
            // previous group's chord and this one's); the chain's own
            // start extends only for a junction (the neighbor's body
            // continues there) — a real end stays a butt cut
            if g == 0 {
                return start_ext;
            }
            if kink[groups[g - 1].1] {
                return 0.0;
            }
            let (d0, d1) = (points[k] - points[groups[g - 1].0], d);
            let (l0, l1) = (d0.length(), d.length());
            if l0 < 1e-6 {
                return 0.0;
            }
            let cos = (d0.dot(d1) / (l0 * l1)).clamp(-1.0, 1.0);
            radius * (cos.acos() / 2.0).tan() + 0.25
        };
        let da = if i == 0 { start_ext } else { prev_ext(i) };
        let db = if j == n - 1 {
            // the chain's own end: a junction extends it, a real end
            // keeps its exact butt cut (a capped end's half-disk paints
            // over it anyway)
            end_ext
        } else if g + 1 < groups.len() && kink[j] {
            0.0
        } else {
            // the turn OUT of group g at its end point — BOTH chords read
            // FORWARD (the next group's chord vs this one's): a reversed
            // chord reads as pi - theta and explodes tan(theta/2) to
            // ~1e16, stretching the rectangle across the coordinate space
            // (the fill then hammers a giant bbox — the 52 ms frame the
            // bench caught).
            let (d0, d1) = (points[groups[g + 1].1] - points[j], d);
            let (l0, l1) = (d0.length(), d.length());
            if l0 < 1e-6 {
                0.0
            } else {
                let cos = (d0.dot(d1) / (l0 * l1)).clamp(-1.0, 1.0);
                radius * (cos.acos() / 2.0).tan() + 0.25
            }
        };
        let (a2, b2) = (a - t * da, b + t * db);
        builder.move_to(a2.x + px, a2.y + py);
        builder.line_to(b2.x + px, b2.y + py);
        builder.line_to(b2.x - px, b2.y - py);
        builder.line_to(a2.x - px, a2.y - py);
        builder.close();
    }
    // The steep joints' round joins.
    for k in 1..n - 1 {
        if kink[k] {
            push_disk(&mut builder, points[k], radius);
        }
    }
    // The junction disks (the multi-calque preview's split chains): ONE
    // full half-width disk at a junction anchor, drawn by the static side
    // (`disk_mine`) — the union of the two butt-cut strips and the disk
    // is the true round join at ANY turn angle, so the split preview
    // never opens a gap where the whole-chain stroke is continuous (the
    // extensions above bridge the SMOOTH turns; the disk bridges the
    // rest). It also stands in for a static side that rendered nothing
    // (a fully collapsed sub-chain): its body is no strips, only disks,
    // and they all sit on the shared anchor.
    if open_start.is_some_and(|j| j.disk_mine) {
        push_disk(&mut builder, points[0], radius);
    }
    if open_end.is_some_and(|j| j.disk_mine) {
        push_disk(&mut builder, points[n - 1], radius);
    }
    // The cap HALF-disks: a semicircle bulging outward past the end's cap
    // plane, closed by the chord ON the plane — the plane coincides with
    // the body's own butt cut there, and one fill sums the plane coverage
    // to one. A JUNCTION end carries no cap (the cap belongs to the real
    // line end, which lives on the other side of the junction or at the
    // whole chain's far end). The outward direction is the chord of the
    // END group (the same plane the body's rectangle ends on — by
    // construction, not by coincidence). A FULL disk painted the near
    // half too: harmless on a body longer than the radius (the body
    // covered it), but on a dash SHORTER than the half-width the far half
    // reached over the OPPOSITE uncapped plane and painted a round bulge
    // past the flat cut — the "something crooked" of the owner's
    // stubby-dash report 2026-12-07.
    if caps.start && open_start.is_none() {
        let &first = points.first()?;
        push_cap_disk(
            &mut builder,
            first,
            radius,
            cap_outward(&groups, 0, points, -1.0),
        );
    }
    if caps.end && open_end.is_none() {
        let &last = points.last()?;
        push_cap_disk(
            &mut builder,
            last,
            radius,
            cap_outward(&groups, groups.len() - 1, points, 1.0),
        );
    }
    builder.finish()
}

/// The cap's outward unit direction: the chord of the FIRST (sign −1.0) or
/// LAST (+1.0) chord group, read AWAY from the body. The fold's end-group
/// chord is the same direction the body's end rectangle runs on, so the
/// half-disk's flat chord lands exactly on the body's butt cut.
fn cap_outward(
    groups: &[(usize, usize)],
    g: usize,
    points: &[Pos2],
    sign: f32,
) -> eframe::egui::Vec2 {
    let (i, j) = groups[g];
    let d = points[j] - points[i];
    let len = d.length();
    if len < 1e-6 {
        return eframe::egui::vec2(sign, 0.0);
    }
    let outward = d / len * sign;
    eframe::egui::vec2(outward.x, outward.y)
}

/// The junction's bisector extension (the same math the fold's smooth
/// group boundaries use): the distance at which this side's outer edge
/// meets the OTHER side's on the junction's bisector. The pair
/// `(arriving, leaving)` is the two fixed sample-steps at the shared
/// anchor in their own chains' forward directions; ZERO at a turn
/// steeper than [`KINK_ANGLE`] (the junction disk covers that wedge) or
/// a collapsed step (a coincident run: the neighbor has no body there,
/// only its disk). The proportional extra margin covers the gap the
/// fold's own chord steering can leave: a group's chord may point up to
/// its sag budget (~2.2° at a fully-loaded chord) away from the fixed
/// step this math reads, and an under-closed wedge is the one artifact
/// this scheme must never show.
fn junction_ext(arriving: eframe::egui::Vec2, leaving: eframe::egui::Vec2, radius: f32) -> f32 {
    let (l0, l1) = (arriving.length(), leaving.length());
    if l0 < 1e-6 || l1 < 1e-6 {
        return 0.0;
    }
    let cos = (arriving.dot(leaving) / (l0 * l1)).clamp(-1.0, 1.0);
    if cos.acos() > KINK_ANGLE {
        0.0
    } else {
        radius * (cos.acos() / 2.0).tan() + radius * 0.08 + 0.25
    }
}

/// The chord count of a sampled disk so the chord sag stays under
/// [`DISK_CHORD_SAG`] px at ANY radius — the owner's angularity report
/// 2026-12-07 ("ненастоящий круг... выглядит угловато"): the fixed chord
/// counts went visibly polygonal once a manually-typed size passed 100
/// (the width clamps at [`MAX_STROKE_SIZE`], so the radius is unbounded
/// in practice). A chord subtending Δ sags `r·(1−cos(Δ/2))`; a full
/// disk's chords subtend τ/steps, a half-disk's π/steps. The floor keeps
/// tiny disks smooth for free (their sag is sub-hundredth px anyway);
/// the 512 ceiling keeps even the hugest radius's sag at ~0.1 px.
const DISK_CHORD_SAG: f32 = 0.1;
fn disk_steps(radius: f32, half: bool) -> usize {
    let arc = if half {
        std::f32::consts::PI
    } else {
        std::f32::consts::TAU
    };
    let d_angle = 2.0 * (1.0 - DISK_CHORD_SAG / radius.max(DISK_CHORD_SAG)).acos();
    ((arc / d_angle).ceil() as usize).clamp(10, 512)
}

/// Test accessor for the disk sampler's chord-count rule (the parity
/// tests pin the sag contract against radii up to the width clamp).
#[cfg(test)]
pub(crate) fn disk_steps_for_test(radius: f32, half: bool) -> usize {
    disk_steps(radius, half)
}

/// The cap as a HALF-disk (the chord count follows the radius —
/// [`disk_steps`]), wound the same direction as the rectangles
/// (`push_disk`'s decreasing-angle convention — the flat chord closes the
/// subpath), bulging outward past the cap plane.
fn push_cap_disk(builder: &mut PathBuilder, at: Pos2, radius: f32, outward: eframe::egui::Vec2) {
    let angle = outward.y.atan2(outward.x);
    let steps = disk_steps(radius, true);
    let start = angle + std::f32::consts::FRAC_PI_2;
    let end = angle - std::f32::consts::FRAC_PI_2;
    for i in 0..=steps {
        let t = start + (end - start) * i as f32 / steps as f32;
        let px = at.x + t.cos() * radius;
        let py = at.y + t.sin() * radius;
        if i == 0 {
            builder.move_to(px, py);
        } else {
            builder.line_to(px, py);
        }
    }
    builder.close();
}

/// The fold's sag budget, px: the max deviation of a group's inner
/// samples from the group's chord. Half a sixth of a pixel — far under
/// the antialias half-tone, the silhouette's edge stays ON the stroker's
/// edge.
const MAX_CHORD_SAG: f32 = 0.15;

/// The kink threshold: a per-SAMPLE turn steeper than this (25 degrees)
/// is a real kink — a polyline vertex or a handle-driven cusp — and gets
/// its own round-join disk instead of the rectangles' bisector extension.
const KINK_ANGLE: f32 = 0.4363;

/// A full disk as a sampled closed subpath, wound the SAME direction as
/// the segments' rectangles (the rectangles run `a+perp → b+perp →
/// b−perp → a−perp` — a NEGATIVE shoelace in screen space — so the disk
/// walks its circle with DECREASING angle). The direction MATTERS: a
/// disk wound opposite to the rectangles zeroes the winding where they
/// overlap and punches holes into the coverage (the seam detector caught
/// it on the horizontal one-cap line; the four-combination probe pinned
/// rect-as-is + decreasing-angle disks as the only hole-free pairing).
fn push_disk(builder: &mut PathBuilder, at: Pos2, radius: f32) {
    // The chord count follows the radius ([`disk_steps`]) — the sag stays
    // under [`DISK_CHORD_SAG`] px at any size, so a join or a junction
    // disk reads as a true circle even at a manually-typed width in the
    // hundreds.
    let steps = disk_steps(radius, false);
    for i in 0..=steps {
        let t = 2.0 * std::f32::consts::PI * (steps - i) as f32 / steps as f32;
        let px = at.x + t.cos() * radius;
        let py = at.y + t.sin() * radius;
        if i == 0 {
            builder.move_to(px, py);
        } else {
            builder.line_to(px, py);
        }
    }
    builder.close();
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
