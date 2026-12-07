//! The split planner's contract (owner request 2026-12-07): a junction
//! anchor never sits next to a moving piece, the tail window always
//! covers the unstable segments with one spare stable segment on each
//! side, and a junction's steps derive identically from either side.

use super::{junction_steps, plan_layers, unstable_range, window_chain};
use crate::tools::{BezierAnchor, LineMode};
use eframe::egui::{pos2, vec2};

fn line(n: usize) -> Vec<BezierAnchor> {
    // A gentle arc of n anchors — handles only on the middle ones so the
    // Bezier steps exercise the flatten path.
    (0..n)
        .map(|i| {
            let p = pos2(i as f32 * 40.0, ((i % 3) as f32 - 1.0) * 15.0);
            if i % 2 == 1 {
                BezierAnchor {
                    pos: p,
                    handle_in: Some(p - vec2(-12.0, 10.0)),
                    handle_out: Some(p + vec2(-12.0, 10.0)),
                }
            } else {
                BezierAnchor::plain(p)
            }
        })
        .collect()
}

fn grab_each(n: usize) -> Vec<Option<super::Grab>> {
    use super::Grab;
    let mut grabs = vec![None];
    for k in 0..n {
        grabs.push(Some(Grab::Vertex(k)));
        grabs.push(Some(Grab::HandleOut(k)));
        grabs.push(Some(Grab::HandleIn(k)));
        grabs.push(Some(Grab::NewPull(k)));
    }
    grabs
}

/// The junction-stability invariant, for EVERY anchor count and EVERY
/// grab: a planned prefix's junction anchor carries two STABLE segments
/// (both outside the unstable range), a planned suffix's junction ditto,
/// and the tail window [a..=b] covers every unstable segment.
#[test]
fn junctions_never_touch_moving_pieces() {
    for n in 1..=9usize {
        for grab in grab_each(n) {
            let (lo, hi) = unstable_range(n, grab);
            let (prefix, suffix) = plan_layers(n, grab);
            if let Some(a) = prefix {
                assert!(a >= 1, "n {n} grab {grab:?}: the prefix has a body");
                assert!(
                    a < lo,
                    "n {n} grab {grab:?}: the left junction's outgoing segment {a} is stable (unstable starts at {lo})"
                );
                assert!(a > 0);
                // the junction's own incoming segment: a − 1 ≥ 0 and stable
                assert!(a - 1 < lo || a - 1 > hi);
            }
            if let Some(b) = suffix {
                assert!(b + 2 <= n, "n {n} grab {grab:?}: the suffix has a body");
                assert!(
                    b > hi,
                    "n {n} grab {grab:?}: the right junction's incoming segment {} is stable (unstable ends at {hi})",
                    b - 1
                );
                assert!(b < lo || b > hi);
            }
            let a = prefix.unwrap_or(0);
            let b = suffix.unwrap_or(n - 1);
            assert!(
                a <= lo && b >= hi,
                "n {n} grab {grab:?}: the tail [{a}..={b}] covers the unstable [{lo}..={hi}]"
            );
        }
    }
}

/// The idle plan: the split sits at the second-to-last anchor (the tail
/// carries it plus the rubber), the suffix never exists (the rubber end
/// is the line's end).
#[test]
fn idle_plan_splits_before_the_rubber() {
    let (prefix, suffix) = plan_layers(6, None);
    assert_eq!(prefix, Some(4));
    assert_eq!(suffix, None);
    // Tiny lines stay whole: no split body to freeze yet.
    assert_eq!(plan_layers(1, None), (None, None));
    assert_eq!(plan_layers(2, None), (None, None));
    assert_eq!(plan_layers(3, None), (Some(1), None));
}

/// Dragging a MIDDLE node freezes both sides around it: prefix up to
/// k−2, suffix from k+2, the tail = the moved node with one spare
/// segment on each side.
#[test]
fn vertex_drag_splits_around_the_moved_node() {
    use super::Grab;
    assert_eq!(plan_layers(9, Some(Grab::Vertex(4))), (Some(2), Some(6)));
    // The head and the tail nodes: one side cannot exist, the other end
    // of the tail is the line's real end (its cap applies).
    assert_eq!(plan_layers(9, Some(Grab::Vertex(0))), (None, Some(2)));
    assert_eq!(plan_layers(9, Some(Grab::Vertex(8))), (Some(6), None));
}

/// Handle drags move ONE segment each; a fresh pull moves the incoming
/// one of the last anchor. The junction sits one anchor FURTHER out than
/// the moved segment's near end (both its segments must be stable).
#[test]
fn handle_drags_move_one_segment() {
    use super::Grab;
    // HandleOut(3) destabilizes segment 3 only: junctions at 2 and 5.
    assert_eq!(plan_layers(9, Some(Grab::HandleOut(3))), (Some(2), Some(5)));
    // HandleIn(3) destabilizes segment 2: junctions at 1 and 4.
    assert_eq!(plan_layers(9, Some(Grab::HandleIn(3))), (Some(1), Some(4)));
    assert_eq!(plan_layers(9, Some(Grab::NewPull(8))), (Some(6), None));
    // An end handle with no line beyond it: nothing moves — the idle
    // split (n−2 = 7) holds, and the suppressed rubber keeps the tail
    // two anchors long.
    assert_eq!(plan_layers(9, Some(Grab::HandleOut(8))), (Some(7), None));
    assert_eq!(plan_layers(9, Some(Grab::HandleIn(0))), (Some(7), None));
}

/// A junction's steps derive identically from either side: the pair the
/// prefix computes (its own last step + the tail's first step) equals the
/// pair the tail computes (the prefix's last step + its own first step),
/// for BOTH modes — the extend-across-the-junction math must agree
/// without the sides reading each other's renders.
#[test]
fn junction_steps_agree_across_the_split() {
    for mode in [LineMode::Curve, LineMode::Bezier] {
        let anchors = line(6);
        for at in 1..anchors.len() - 1 {
            let (arrive, leave) = junction_steps(mode, &anchors, at);
            assert_ne!(arrive, vec2(0.0, 0.0));
            // The leave step is the junction's own outgoing segment's
            // first flatten step — the same value the tail's window
            // (which starts here) derives from its own chain.
            let window = &anchors[at..=5.min(at + 2)];
            let chain = window_chain(mode, window);
            assert!(chain.len() >= 2);
            let first = chain[1] - chain[0];
            let eps = 1e-4;
            assert!(
                (leave - first).length() < eps,
                "{mode:?} at {at}: the leave step must match the tail window's first step"
            );
        }
    }
}

/// The split union vs the whole-chain render (owner rule: the preview is
/// the commit's own output — the layers must not change that). The
/// composited prefix/suffix/tail rasters must never miss coverage against
/// the library stroker's own round-join render of the same chain beyond
/// what the whole-chain render itself misses, and must match the whole
/// render structurally, at ordinary and oversized widths, in all caps
/// combinations, idle AND mid-grab.
mod split_parity {
    use super::{junction_steps, plan_layers, window_chain};
    use crate::app::preview::Grab;
    use crate::tools::{
        BezierAnchor, Junction, LineCaps, LineMode, StrokeScratch, bezier_scratch, flatten_bezier,
        open_chain_scratch, polyline_scratch,
    };
    use eframe::egui::{Color32, Pos2, pos2};

    pub(super) const INK: Color32 = Color32::BLACK;
    pub(super) const CANVAS: (u32, u32) = (420, 320);

    fn blend(dst: &mut tiny_skia::Pixmap, s: &StrokeScratch) {
        let w = s.pm.width();
        for py in 0..s.pm.height() {
            for px in 0..w {
                let x = s.x + px;
                let y = s.y + py;
                if x >= dst.width() || y >= dst.height() {
                    continue;
                }
                let src = s.pm.pixel(px, py).expect("in bounds");
                let sa = src.alpha() as f32 / 255.0;
                let idx = (y * dst.width() + x) as usize;
                let d = dst.pixels_mut()[idx];
                let mix = |sc: u8, dc: u8| {
                    ((sc as f32) + (dc as f32) * (1.0 - sa))
                        .round()
                        .clamp(0.0, 255.0) as u8
                };
                let out = tiny_skia::PremultipliedColorU8::from_rgba(
                    mix(src.red(), d.red()),
                    mix(src.green(), d.green()),
                    mix(src.blue(), d.blue()),
                    ((src.alpha() as f32) + (d.alpha() as f32) * (1.0 - sa))
                        .round()
                        .clamp(0.0, 255.0) as u8,
                )
                .expect("valid color");
                dst.pixels_mut()[idx] = out;
            }
        }
    }

    /// The library stroker's own Round/Round render of the chain — the
    /// ground truth the silhouette approximates (and must never fall
    /// short of, beyond the fold's sub-AA sag).
    fn true_stroke(chain: &[Pos2], width: f32) -> tiny_skia::Pixmap {
        let mut pm = crate::tools::tests::caps_seam::white(CANVAS.0, CANVAS.1);
        let mut builder = tiny_skia::PathBuilder::new();
        builder.move_to(chain[0].x, chain[0].y);
        for p in &chain[1..] {
            builder.line_to(p.x, p.y);
        }
        let path = builder.finish().expect("the chain path builds");
        let mut paint = tiny_skia::Paint::default();
        paint.set_color_rgba8(0, 0, 0, 255);
        paint.anti_alias = true;
        let stroke = tiny_skia::Stroke {
            width,
            line_cap: tiny_skia::LineCap::Round,
            line_join: tiny_skia::LineJoin::Round,
            ..Default::default()
        };
        pm.stroke_path(
            &path,
            &paint,
            &stroke,
            tiny_skia::Transform::identity(),
            None,
        );
        pm
    }

    /// The whole-chain scratch composited over white (the fallback path's
    /// output — what the layers must match in the large).
    pub(super) fn whole_render(
        mode: LineMode,
        anchors: &[BezierAnchor],
        rubber: Option<Pos2>,
        caps: LineCaps,
        width: f32,
    ) -> tiny_skia::Pixmap {
        let mut list = anchors.to_vec();
        if let Some(r) = rubber {
            list.push(BezierAnchor::plain(r));
        }
        let mut pm = crate::tools::tests::caps_seam::white(CANVAS.0, CANVAS.1);
        let scratch = match mode {
            LineMode::Bezier => {
                bezier_scratch(&list, width, INK, caps, CANVAS, None).expect("renders")
            }
            _ => polyline_scratch(
                &list.iter().map(|a| a.pos).collect::<Vec<_>>(),
                width,
                INK,
                caps,
                CANVAS,
                None,
            )
            .expect("renders"),
        };
        blend(&mut pm, &scratch);
        pm
    }

    /// The split's pieces: prefix + tail + suffix, junction specs derived
    /// exactly as the App's `build_layers` derives them.
    pub(super) fn split_render(
        mode: LineMode,
        anchors: &[BezierAnchor],
        rubber: Option<Pos2>,
        caps: LineCaps,
        width: f32,
        grab: Option<Grab>,
    ) -> tiny_skia::Pixmap {
        let n = anchors.len();
        let (prefix_end, suffix_start) = plan_layers(n, grab);
        let mut pieces: Vec<StrokeScratch> = Vec::new();
        if let Some(a) = prefix_end {
            let (_, leave) = junction_steps(mode, anchors, a);
            let chain = window_chain(mode, &anchors[..=a]);
            pieces.extend(open_chain_scratch(
                &chain,
                width,
                INK,
                caps,
                CANVAS,
                None,
                None,
                Some(Junction {
                    step: leave,
                    disk_mine: true,
                }),
            ));
        }
        // The tail's junction specs (the App flips a disk flag when a
        // static side rendered nothing — replicated here).
        let tail_start = prefix_end.map(|a| {
            let (arrive, _) = junction_steps(mode, anchors, a);
            Junction {
                step: arrive,
                disk_mine: prefix_end.is_none(),
            }
        });
        let tail_end = suffix_start.map(|b| {
            let (_, leave) = junction_steps(mode, anchors, b);
            Junction {
                step: leave,
                disk_mine: suffix_start.is_none(),
            }
        });
        let a = prefix_end.unwrap_or(0);
        let b = suffix_start.unwrap_or(n - 1);
        let mut window = anchors[a..=b].to_vec();
        if let Some(r) = rubber {
            window.push(BezierAnchor::plain(r));
        }
        let chain = window_chain(mode, &window);
        pieces.extend(open_chain_scratch(
            &chain, width, INK, caps, CANVAS, None, tail_start, tail_end,
        ));
        if let Some(b) = suffix_start {
            let (arrive, _) = junction_steps(mode, anchors, b);
            let chain = window_chain(mode, &anchors[b..n]);
            pieces.extend(open_chain_scratch(
                &chain,
                width,
                INK,
                caps,
                CANVAS,
                None,
                Some(Junction {
                    step: arrive,
                    disk_mine: true,
                }),
                None,
            ));
        }
        let mut pm = crate::tools::tests::caps_seam::white(CANVAS.0, CANVAS.1);
        for s in &pieces {
            blend(&mut pm, s);
        }
        pm
    }

    fn chain_of(mode: LineMode, anchors: &[BezierAnchor], rubber: Option<Pos2>) -> Vec<Pos2> {
        let mut list = anchors.to_vec();
        if let Some(r) = rubber {
            list.push(BezierAnchor::plain(r));
        }
        match mode {
            LineMode::Bezier => flatten_bezier(&list).expect("flattens"),
            _ => list.iter().map(|a| a.pos).collect(),
        }
    }

    fn check(
        what: &str,
        mode: LineMode,
        anchors: &[BezierAnchor],
        rubber: Option<Pos2>,
        caps: LineCaps,
        width: f32,
        grab: Option<Grab>,
    ) {
        let whole = whole_render(mode, anchors, rubber, caps, width);
        let split = split_render(mode, anchors, rubber, caps, width, grab);
        let truth = true_stroke(&chain_of(mode, anchors, rubber), width);
        let lv = |pm: &tiny_skia::Pixmap, x: i32, y: i32| {
            crate::tools::tests::caps_seam::ink_level(pm, x, y) as i32
        };
        // 1. The split may miss no more of the ground-truth round join
        //    than the WHOLE-chain render does. Both are the silhouette's
        //    own approximation (the fold's sag; the AA gradient at a
        //    sharp kink's outer corner — paper there is legitimate: the
        //    library's round join leaves it too), so a split-only hole
        //    would stand out as extra missed coverage.
        let mut worst_extra_miss = 0i32;
        for y in 0..CANVAS.1 as i32 {
            for x in 0..CANVAS.0 as i32 {
                let t = lv(&truth, x, y);
                let extra = (lv(&split, x, y) - t).max(0) - (lv(&whole, x, y) - t).max(0);
                worst_extra_miss = worst_extra_miss.max(extra);
            }
        }
        assert!(
            worst_extra_miss <= 48,
            "{what}: the split misses {worst_extra_miss} more coverage than the whole render does"
        );
        // 2. The split matches the whole-chain render STRUCTURALLY: the
        //    same painter built both, so beyond the AA overlap of the
        //    junction's fills and the tail window's own fold regrouping
        //    (sub-AA wiggle at the butt planes) the rasters must agree —
        //    a missing piece or a shifted layer would light up hundreds
        //    of pixels.
        let mut diff_count = 0u64;
        let mut worst = 0i32;
        for y in 0..CANVAS.1 as i32 {
            for x in 0..CANVAS.0 as i32 {
                let d = (lv(&whole, x, y) - lv(&split, x, y)).abs();
                if d > 2 {
                    diff_count += 1;
                    worst = worst.max(d);
                }
            }
        }
        assert!(
            diff_count <= 800 && worst <= 128,
            "{what}: the split diverges from the whole render ({diff_count} pixels, worst {worst})"
        );
    }

    /// A Curve chain with a gentle arc, a kink and a 12–25° corner —
    /// every junction regime the split can meet.
    fn curve_anchors() -> Vec<BezierAnchor> {
        vec![
            BezierAnchor::plain(pos2(40.0, 240.0)),
            BezierAnchor::plain(pos2(110.0, 200.0)),
            BezierAnchor::plain(pos2(180.0, 170.0)), // the gentle arc into the junction
            BezierAnchor::plain(pos2(250.0, 165.0)), // a 12–25° corner at the idle junction
            BezierAnchor::plain(pos2(300.0, 230.0)), // the kink
            BezierAnchor::plain(pos2(380.0, 120.0)),
        ]
    }

    fn bezier_anchors() -> Vec<BezierAnchor> {
        vec![
            BezierAnchor::plain(pos2(40.0, 250.0)),
            BezierAnchor {
                pos: pos2(200.0, 190.0),
                handle_in: Some(pos2(130.0, 250.0)),
                handle_out: Some(pos2(270.0, 130.0)),
            },
            BezierAnchor::plain(pos2(380.0, 100.0)),
        ]
    }

    #[test]
    fn curve_idle_all_caps_combos() {
        let anchors = curve_anchors();
        let rubber = Some(pos2(390.0, 60.0));
        for (start, end) in [(true, true), (true, false), (false, true), (false, false)] {
            let caps = LineCaps { start, end };
            for width in [6.0, 30.0] {
                check(
                    &format!("curve idle caps {start}/{end} w{width}"),
                    LineMode::Curve,
                    &anchors,
                    rubber,
                    caps,
                    width,
                    None,
                );
            }
        }
    }

    #[test]
    fn curve_oversized_width() {
        // The owner's angularity regime: a manually-typed width past 100
        // — the junction disks and caps must stay smooth AND the split
        // must stay gap-free at a radius the old fixed chord counts
        // turned polygonal.
        check(
            "curve idle w110 both caps",
            LineMode::Curve,
            &curve_anchors(),
            Some(pos2(390.0, 60.0)),
            LineCaps::default(),
            110.0,
            None,
        );
        check(
            "curve idle w110 one cap",
            LineMode::Curve,
            &curve_anchors(),
            Some(pos2(390.0, 60.0)),
            LineCaps {
                start: true,
                end: false,
            },
            110.0,
            None,
        );
    }

    #[test]
    fn bezier_idle_and_drag() {
        let anchors = bezier_anchors();
        check(
            "bezier idle both caps",
            LineMode::Bezier,
            &anchors,
            Some(pos2(390.0, 40.0)),
            LineCaps::default(),
            20.0,
            None,
        );
        check(
            "bezier idle start cap only",
            LineMode::Bezier,
            &anchors,
            Some(pos2(390.0, 40.0)),
            LineCaps {
                start: true,
                end: false,
            },
            20.0,
            None,
        );
        // Mid-grab: node 3 of the curve moves — the drag plan (no rubber,
        // junctions around the moved node) with the same checks.
        check(
            "curve vertex-3 drag both caps",
            LineMode::Curve,
            &curve_anchors(),
            None,
            LineCaps::default(),
            30.0,
            Some(Grab::Vertex(3)),
        );
        check(
            "curve vertex-3 drag start cap only",
            LineMode::Curve,
            &curve_anchors(),
            None,
            LineCaps {
                start: true,
                end: false,
            },
            30.0,
            Some(Grab::Vertex(3)),
        );
        check(
            "bezier handle-in-2 drag",
            LineMode::Bezier,
            &bezier_anchors(),
            None,
            LineCaps::default(),
            20.0,
            Some(Grab::HandleIn(2)),
        );
    }

    /// The disk smoothness contract (the owner's angularity report): a
    /// sampled disk's chord sag stays under the budget at EVERY radius —
    /// the old fixed chord counts went visibly polygonal once a
    /// manually-typed size passed 100.
    #[test]
    fn disk_sag_stays_subpixel_at_any_radius() {
        for &r in &[0.5f32, 3.0, 15.0, 50.0, 75.0, 500.0, 5000.0] {
            for &half in &[false, true] {
                let steps = crate::tools::disk_steps_for_test(r, half);
                let arc = if half {
                    std::f32::consts::PI
                } else {
                    std::f32::consts::TAU
                };
                let sag = r * (1.0 - (arc / steps as f32 / 2.0).cos());
                assert!(
                    sag <= 0.11,
                    "r {r} half {half}: {steps} chords sag {sag:.3}"
                );
            }
        }
    }

    /// The rubber-suppression rule (owner request 2026-12-07): the
    /// presumed place of the next node does not paint while an EXISTING
    /// node or handle is grabbed; it paints otherwise (a fresh Bezier
    /// pull keeps its own suppression). Pinned against the overlay's own
    /// function, not a copy.
    #[test]
    fn rubber_paints_only_without_an_existing_grab() {
        use crate::app::preview::overlay::rubber_paints;
        assert!(rubber_paints(LineMode::Curve, false, None));
        assert!(rubber_paints(LineMode::Bezier, false, None));
        // Any existing-piece grab suppresses it, in both modes.
        assert!(!rubber_paints(
            LineMode::Curve,
            false,
            Some(Grab::Vertex(2))
        ));
        assert!(!rubber_paints(
            LineMode::Bezier,
            false,
            Some(Grab::HandleOut(2))
        ));
        assert!(!rubber_paints(
            LineMode::Bezier,
            false,
            Some(Grab::HandleIn(2))
        ));
        // The fresh pull keeps the pre-existing suppression.
        assert!(!rubber_paints(
            LineMode::Bezier,
            true,
            Some(Grab::NewPull(2))
        ));
    }
}
