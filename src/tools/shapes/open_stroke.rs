//! The open-stroke silhouette engine behind the polyline/Bezier commits
//! (pure code motion out of the parent): one silhouette fill per stroke —
//! per-sample quads joined with round-join disks at the kinks, half-disk
//! caps ([`super::LineCaps`]) and the junction disks shared by the
//! multi-calque preview's split pieces. The chord budgets
//! ([`MAX_CHORD_SAG`], [`DISK_CHORD_SAG`]) and the kink threshold
//! ([`KINK_ANGLE`]) keep the sampled polygons within a fraction of a
//! pixel of the true circles.

use super::LineCaps;
use eframe::egui::{Color32, Pos2};
use tiny_skia::{FillRule, Paint, Path, PathBuilder, Pixmap, Transform};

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
pub(super) fn paint_open_stroke(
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
pub(super) fn paint_degenerate_dot(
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
pub(super) fn degenerate(min_x: f32, min_y: f32, max_x: f32, max_y: f32) -> bool {
    (max_x - min_x) < 0.01 && (max_y - min_y) < 0.01
}
