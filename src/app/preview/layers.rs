//! The multi-calque line preview (owner request 2026-12-07): the pending
//! multi-point line paints through SPLIT layers instead of one whole-line
//! scratch rebuilt and re-uploaded on every pointer move — the owner's
//! "почему бы не перерисовывать только ту часть, которая изменяется, а
//! остальное держать в отдельной кальке". The stable pieces live in
//! CACHED canvas-resolution textures ([`LineLayers`]): the prefix (the
//! line's head up to the split anchor) and, while a vertex/handle grab
//! moves a MIDDLE anchor, the suffix (the line's tail past the moved
//! piece) — each rebuilt ONCE per click / grab start. The live TAIL (the
//! split anchor .. the moving end) re-renders per frame into a small
//! scratch whose box stays a fraction of the whole line's.
//!
//! The split rules, all owner-driven:
//! - the junction never sits next to a MOVING piece: a junction anchor's
//!   two adjacent segments must both be stable, so the tail's window
//!   [a..=b] always covers the grabbed piece with one spare segment on
//!   each side ([`plan_layers`]) — dragging an existing node or handle
//!   (owner request 2026-12-07) rebuilds prefix+suffix around it once and
//!   re-renders only the little window;
//! - the rubber anchor does not paint while an existing node/handle is
//!   grabbed (owner request: "нужно чтобы при перетаскивании уже
//!   созданного узла линии не рисовалось предполагаемое место нового
//!   узла, потому что он мешает видеть перетаскиваемое") — and it never
//!   paints during a fresh Bezier pull (the pre-existing rule);
//! - junction ends butt-cut and carry no caps; the static side draws ONE
//!   full junction disk ([`Junction`]) and both sides extend across the
//!   smooth turns from the same fixed step pair, so the split union
//!   matches the whole-chain stroke (the commit's own render);
//! - translucent ink blends exactly ONCE in the whole-chain fill — the
//!   split would double-blend at the junctions, so it falls back to the
//!   whole-line scratch;
//! - the commit is UNTOUCHED: it still paints the finished line in one
//!   fill straight on the layer, so the preview keeps being the commit's
//!   own output.

use eframe::egui::{self, Color32, Pos2, Rect, TextureHandle, Vec2};

use super::{App, Grab};
use crate::selection::Mask;
use crate::tools::{
    BezierAnchor, Junction, LineCaps, LineMode, StrokeScratch, bezier_scratch, flatten_bezier,
    open_chain_scratch, polyline_scratch,
};

/// The frozen layers of a pending multi-point line (see the module doc).
pub(in crate::app) struct LineLayers {
    /// The cached prefix texture's canvas rect (None = no prefix — the
    /// plan put the split at the line's head, or the prefix chain
    /// collapsed and the tail's junction disk stands in for it).
    prefix: Option<(u32, u32, u32, u32)>,
    /// The cached suffix texture's canvas rect (same rules).
    suffix: Option<(u32, u32, u32, u32)>,
    /// The tail's junction specs: the STATIC sides' steps, reused every
    /// frame (`disk_mine` false — the disks belong to the static sides;
    /// `build_layers` flips a flag when that side rendered nothing).
    tail_start: Option<Junction>,
    tail_end: Option<Junction>,
    /// What the layers were built for — a field-wise match decides the
    /// per-layer rebuild (the plan can move one side without moving the
    /// other). The gesture-immutable pieces (color, width, caps, the
    /// clip snapshot) are not keys: the Polyline state snapshots them at
    /// gesture start and the input FSM never touches them mid-gesture.
    key: LayerKey,
}

#[derive(PartialEq)]
struct LayerKey {
    prefix_end: Option<usize>,
    suffix_start: Option<usize>,
    mode: LineMode,
    canvas: (u32, u32),
}

/// The SEGMENT range (anchor i → anchor i+1) whose geometry may change
/// THIS frame: idle = the rubber segment (the last anchor → the rubber;
/// it may be a virtual index when the line has one anchor); a grab = the
/// segments the grabbed piece steers (a vertex moves both adjacent ones;
/// a handle steers only its own; a fresh pull steers the incoming one).
/// A grab with no adjacent segment at all (an end handle with no line
/// beyond it) falls back to the idle range — nothing paints differently,
/// and the idle split stays exactly valid.
fn unstable_range(n: usize, grab: Option<Grab>) -> (usize, usize) {
    let idle = (n.saturating_sub(1), n.saturating_sub(1));
    match grab {
        None => idle,
        Some(Grab::Vertex(k)) => {
            let lo = k.saturating_sub(1);
            let hi = k.min(n.saturating_sub(2));
            if lo > hi { idle } else { (lo, hi) }
        }
        Some(Grab::HandleOut(k)) => {
            let hi = k.min(n.saturating_sub(2));
            if k > hi { idle } else { (k, hi) }
        }
        Some(Grab::HandleIn(k)) | Some(Grab::NewPull(k)) => {
            if k == 0 {
                idle
            } else {
                (k - 1, k - 1)
            }
        }
    }
}

/// The layer split for the gesture state: the junction anchor `a` (the
/// prefix paints anchors [0..=a]) and `b` (the suffix paints anchors
/// [b..=n-1]). Both junctions keep their two adjacent segments STABLE:
/// `a = first-unstable − 1` (a junction anchor whose own outgoing segment
/// is unstable would freeze a moving piece), `b = last-unstable + 2` (its
/// incoming segment likewise). A side exists only with a body: the prefix
/// needs two anchors ([0..=a], a ≥ 1), the suffix two anchors
/// ([b..=n-1], b + 2 ≤ n); otherwise it is None and that end of the tail
/// is the line's real end (its cap applies).
fn plan_layers(n: usize, grab: Option<Grab>) -> (Option<usize>, Option<usize>) {
    let (lo, hi) = unstable_range(n, grab);
    let a = lo.saturating_sub(1);
    let prefix = (a >= 1).then_some(a);
    let b = (hi + 2).min(n.saturating_sub(1));
    let suffix = (b + 2 <= n).then_some(b);
    (prefix, suffix)
}

/// The two FIXED sample-steps at the junction anchor `at` (both of its
/// adjacent segments are stable by [`plan_layers`]): the step ARRIVING at
/// it and the step LEAVING it, each side's last/first flatten step. The
/// flatten is per-cubic, so a side's step is the same whether it renders
/// its whole chain or just the junction's own segment — both sides of a
/// junction derive the SAME pair without reading each other's renders.
/// A collapsed segment (both anchors coincident) has no step →
/// [`Vec2::ZERO`], which [`crate::tools::Junction`] extension math reads
/// as "no extension, the junction disk covers it".
fn junction_steps(mode: LineMode, anchors: &[BezierAnchor], at: usize) -> (Vec2, Vec2) {
    let first_step = |p: &[Pos2]| {
        p.first()
            .zip(p.get(1))
            .map(|(a, b)| *b - *a)
            .unwrap_or(Vec2::ZERO)
    };
    let last_step = |p: &[Pos2]| {
        let n = p.len();
        if n >= 2 {
            p[n - 1] - p[n - 2]
        } else {
            Vec2::ZERO
        }
    };
    match mode {
        LineMode::Bezier => {
            let left = flatten_bezier(&anchors[at - 1..=at]).unwrap_or_default();
            let right = flatten_bezier(&anchors[at..=at + 1]).unwrap_or_default();
            (last_step(&left), first_step(&right))
        }
        // The Curve chain is the anchors themselves (Straight never
        // builds a Polyline state, but it paints through the same
        // positions path).
        _ => {
            let pos = |i: usize| anchors[i].pos;
            (pos(at) - pos(at - 1), pos(at + 1) - pos(at))
        }
    }
}

/// A window's paint chain: the anchors' positions, flattened through the
/// SAME sampler the commit uses for a Bezier (a layer's chain starts and
/// ends on its window's anchors exactly like the whole chain does).
fn window_chain(mode: LineMode, window: &[BezierAnchor]) -> Vec<Pos2> {
    match mode {
        LineMode::Bezier => flatten_bezier(window).unwrap_or_default(),
        _ => window.iter().map(|a| a.pos).collect(),
    }
}

impl App {
    /// Draws the pending multi-point line's paint through the frozen
    /// layers + the live tail, falling back to the whole-line scratch
    /// where the split doesn't apply (translucent ink, a collapsed tail).
    /// `rubber` arrives ALREADY filtered by the overlay's visibility rule
    /// (no rubber during an existing-piece grab or a fresh pull).
    #[allow(clippy::too_many_arguments)] // the flat paint list the Polyline state carries
    pub(in crate::app) fn draw_line_preview(
        &mut self,
        painter: &egui::Painter,
        canvas_rect: Rect,
        anchors: &[BezierAnchor],
        rubber: Option<Pos2>,
        grab: Option<Grab>,
        color: Color32,
        width: f32,
        mode: LineMode,
        caps: LineCaps,
        clip: Option<Mask>,
    ) {
        // Translucent ink blends exactly once in the whole-chain fill —
        // the split layers would double-blend where they overlap at the
        // junctions. The rare case pays the whole render.
        if color.a() < 255 {
            self.line_layers = None;
            self.draw_whole_line_preview(
                painter,
                canvas_rect,
                anchors,
                rubber,
                color,
                width,
                mode,
                caps,
                clip,
            );
            return;
        }

        let canvas = (self.canvas.width, self.canvas.height);
        let n = anchors.len();
        let (prefix_end, suffix_start) = plan_layers(n, grab);
        let key = LayerKey {
            prefix_end,
            suffix_start,
            mode,
            canvas,
        };
        let stale = match &self.line_layers {
            Some(l) => l.key != key,
            None => true,
        };
        if stale {
            let options = self.canvas_texture_options();
            // Two mutable handle borrows of DISJOINT fields; the anchors
            // are the caller's parameter, not self's.
            let prefix_tex = &mut self.preview_prefix_tex;
            let suffix_tex = &mut self.preview_suffix_tex;
            let layers = build_layers(
                options,
                prefix_tex,
                suffix_tex,
                anchors,
                prefix_end,
                suffix_start,
                color,
                width,
                mode,
                caps,
                clip.as_ref(),
                canvas,
                key,
            );
            self.line_layers = Some(layers);
        }

        // The frozen layers first (cheap texture draws, no re-render).
        let (tail_start, tail_end) = {
            let l = self.line_layers.as_ref().expect("just built or cached");
            if let Some(r) = l.prefix {
                self.draw_cached_layer(painter, canvas_rect, &self.preview_prefix_tex, r);
            }
            if let Some(r) = l.suffix {
                self.draw_cached_layer(painter, canvas_rect, &self.preview_suffix_tex, r);
            }
            (l.tail_start, l.tail_end)
        };

        // The live tail: the split window plus the rubber when it paints.
        let a = prefix_end.unwrap_or(0);
        let b = suffix_start.unwrap_or(n.saturating_sub(1));
        let mut window: Vec<BezierAnchor> = anchors[a..=b].to_vec();
        if let Some(r) = rubber {
            window.push(BezierAnchor::plain(r));
        }
        let chain = window_chain(mode, &window);
        let tail = open_chain_scratch(
            &chain,
            width,
            color,
            caps,
            canvas,
            clip.as_ref(),
            tail_start,
            tail_end,
        );
        match tail {
            Some(scratch) => self.paint_stroke_preview(painter, canvas_rect, Some(scratch)),
            // A collapsed tail (the rubber sitting exactly on the split
            // anchor, a one-point gesture): the split cannot represent it
            // — the whole-chain scratch owns the degenerate dot.
            None => {
                self.line_layers = None;
                self.draw_whole_line_preview(
                    painter,
                    canvas_rect,
                    anchors,
                    rubber,
                    color,
                    width,
                    mode,
                    caps,
                    clip,
                );
            }
        }
    }

    /// The whole-chain render — the split's fallback (translucent ink, a
    /// collapsed tail) and the shape the layers must match.
    #[allow(clippy::too_many_arguments)] // the flat paint list the Polyline state carries
    fn draw_whole_line_preview(
        &mut self,
        painter: &egui::Painter,
        canvas_rect: Rect,
        anchors: &[BezierAnchor],
        rubber: Option<Pos2>,
        color: Color32,
        width: f32,
        mode: LineMode,
        caps: LineCaps,
        clip: Option<Mask>,
    ) {
        let mut list: Vec<BezierAnchor> = anchors.to_vec();
        if let Some(r) = rubber {
            list.push(BezierAnchor::plain(r));
        }
        if list.is_empty() {
            return;
        }
        let canvas = (self.canvas.width, self.canvas.height);
        let scratch = match mode {
            LineMode::Bezier => bezier_scratch(&list, width, color, caps, canvas, clip.as_ref()),
            _ => polyline_scratch(
                &list.iter().map(|a| a.pos).collect::<Vec<_>>(),
                width,
                color,
                caps,
                canvas,
                clip.as_ref(),
            ),
        };
        self.paint_stroke_preview(painter, canvas_rect, scratch);
    }

    /// Draws a frozen layer's cached texture at its canvas rect — no
    /// re-render, no re-upload (the pixels went to the GPU at build time).
    /// The tint is the active layer's opacity ([`App::preview_tint`],
    /// owner request 2026-12-18) — the frozen pieces dim with the tail.
    fn draw_cached_layer(
        &self,
        painter: &egui::Painter,
        canvas_rect: Rect,
        tex: &TextureHandle,
        r: (u32, u32, u32, u32),
    ) {
        let scale = self.zoom / self.ctx.pixels_per_point();
        let min = canvas_rect.min + Pos2::new(r.0 as f32, r.1 as f32).to_vec2() * scale;
        let rect = Rect::from_min_size(min, egui::vec2(r.2 as f32 * scale, r.3 as f32 * scale));
        painter.image(
            tex.id(),
            rect,
            Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            self.preview_tint(),
        );
    }
}

/// Builds the frozen layers for the plan (the caller already decided the
/// rebuild): renders the prefix and the suffix through the commit's own
/// chain painter, uploads each into its persistent texture handle, and
/// collects the tail's junction specs. A static side that rendered
/// NOTHING (its chain collapsed — a coincident-anchor run) flips its
/// junction's `disk_mine` to the tail: the side's whole body is disks on
/// the shared anchor, and the tail's one junction disk covers them all.
#[allow(clippy::too_many_arguments)] // the flat rebuild input list
fn build_layers(
    options: egui::TextureOptions,
    prefix_tex: &mut TextureHandle,
    suffix_tex: &mut TextureHandle,
    anchors: &[BezierAnchor],
    prefix_end: Option<usize>,
    suffix_start: Option<usize>,
    color: Color32,
    width: f32,
    mode: LineMode,
    caps: LineCaps,
    clip: Option<&Mask>,
    canvas: (u32, u32),
    key: LayerKey,
) -> LineLayers {
    let n = anchors.len();
    let upload = |tex: &mut TextureHandle, s: StrokeScratch| -> (u32, u32, u32, u32) {
        tex.set(
            egui::ColorImage::from_rgba_premultiplied(
                [s.pm.width() as usize, s.pm.height() as usize],
                s.pm.data(),
            ),
            options,
        );
        (s.x, s.y, s.pm.width(), s.pm.height())
    };

    // The prefix [0..=a]: its END is the left junction (the tail's body
    // continues there) — it extends across the smooth turns toward the
    // tail's first step and draws the junction disk.
    let prefix = prefix_end
        .map(|a| {
            let (_, leave) = junction_steps(mode, anchors, a);
            let chain = window_chain(mode, &anchors[..=a]);
            open_chain_scratch(
                &chain,
                width,
                color,
                caps,
                canvas,
                clip,
                None,
                Some(Junction {
                    step: leave,
                    disk_mine: true,
                }),
            )
            .map(|s| upload(prefix_tex, s))
        })
        .unwrap_or(None);
    // The suffix [b..=n-1]: its START is the right junction (the tail's
    // body arrives there) — its own start disk, no start cap; its far end
    // is the line's real end (the end cap applies).
    let suffix = suffix_start
        .map(|b| {
            let (arrive, _) = junction_steps(mode, anchors, b);
            let chain = window_chain(mode, &anchors[b..n]);
            open_chain_scratch(
                &chain,
                width,
                color,
                caps,
                canvas,
                clip,
                Some(Junction {
                    step: arrive,
                    disk_mine: true,
                }),
                None,
            )
            .map(|s| upload(suffix_tex, s))
        })
        .unwrap_or(None);

    // The tail's junction specs: the static sides' steps, with each disk
    // flag flipped when that side rendered nothing. When a side is not
    // planned at all, its end of the tail is the line's real end — no
    // junction, the cap applies.
    let tail_start = prefix_end.map(|a| {
        let (arrive, _) = junction_steps(mode, anchors, a);
        Junction {
            step: arrive,
            disk_mine: prefix.is_none(),
        }
    });
    let tail_end = suffix_start.map(|b| {
        let (_, leave) = junction_steps(mode, anchors, b);
        Junction {
            step: leave,
            disk_mine: suffix.is_none(),
        }
    });

    LineLayers {
        prefix,
        suffix,
        tail_start,
        tail_end,
        key,
    }
}

#[cfg(test)]
mod tests;
