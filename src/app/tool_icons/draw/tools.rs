//! The per-TOOL icon drawings (pure code motion, owner-approved 2026-11-21
//! file-guard split): pencil, brush, eraser, pipette, shape, text — plus
//! the atlas's per-tool dispatcher [`rasterize_tool_icon`]. The Line and
//! Select buttons draw their marks through the parent's shared drawings
//! ([`super::draw_line`], [`super::draw_select_rect`]) because the Line
//! panel's Curve choice and the Select panel's mode row reuse the SAME
//! geometry. Every icon is closed polygons + round-cap strokes through the
//! pipeline's primitives (imported from [`super`] and its re-exports).

use super::super::{
    OUTLINE_W, arc_pts, cubic_pts, fill, icon_transform, nudged_icon_transform, quad_pts, stroke,
};
use super::{EMBLEM_RECT, PENCIL_NUDGE, TOOL_ANGLE, draw_line, draw_select_rect, emblem_circle};
use crate::tools::Tool;
use eframe::egui::Color32;
use tiny_skia::{Pixmap, Transform};

fn draw_pencil(pm: &mut Pixmap, ts: Transform) {
    // Local space: horizontal pencil along y = 12, tip (graphite) on the
    // LEFT. The shaft is the uniform 9.6..14.4 band; the cone tapers from
    // the shaft to the tip, and the outline traces THAT silhouette (an
    // outline through the cone's mid-slope would eat the graphite tip).
    fill(
        pm,
        ts,
        &[(1.8, 12.0), (4.6, 10.6), (4.6, 13.4)],
        Color32::from_rgb(60, 60, 60),
    ); // graphite
    fill(
        pm,
        ts,
        &[(4.6, 10.6), (4.6, 13.4), (9.0, 14.4), (9.0, 9.6)],
        Color32::from_rgb(231, 196, 151), // wood cone
    );
    fill(
        pm,
        ts,
        &[(9.0, 9.6), (18.6, 9.6), (18.6, 12.0), (9.0, 12.0)],
        Color32::from_rgb(253, 194, 92),
    ); // body, light facet
    fill(
        pm,
        ts,
        &[(9.0, 12.0), (18.6, 12.0), (18.6, 14.4), (9.0, 14.4)],
        Color32::from_rgb(236, 159, 43),
    ); // body, dark facet
    fill(
        pm,
        ts,
        &[(18.6, 9.6), (21.2, 9.6), (21.2, 14.4), (18.6, 14.4)],
        Color32::from_rgb(175, 180, 189),
    ); // metal ferrule
    fill(
        pm,
        ts,
        &[(21.2, 9.6), (23.2, 9.6), (23.2, 14.4), (21.2, 14.4)],
        Color32::from_rgb(240, 144, 138),
    ); // eraser end
    stroke(
        pm,
        ts,
        &[
            (1.8, 12.0),
            (4.6, 10.6),
            (9.0, 9.6),
            (23.2, 9.6),
            (23.2, 14.4),
            (9.0, 14.4),
            (4.6, 13.4),
        ],
        true,
        Color32::from_rgb(75, 58, 40),
        OUTLINE_W,
    );
}

/// A round paint brush (owner request 2026-11-18: the old chisel wedge read
/// as a second pencil — the bristles now bulge into a ROUND belly past the
/// ferrule and taper to the tip, the way classic paint apps draw brushes).
/// The belly is split into light/dark facets along the centerline for the
/// volume; the dark loaded tip (paint) stays.
fn draw_brush(pm: &mut Pixmap, ts: Transform) {
    // The bristle silhouette: tip (1.2, 12.0), round belly peaking at
    // x≈7.0 (half-height 2.7), closing slightly into the ferrule at 10.6
    // (half-height 2.0).
    let bristle_top = [
        (1.2, 12.0),
        (2.6, 10.5),
        (4.6, 9.7),
        (7.0, 9.3),
        (9.2, 9.6),
        (10.6, 10.0),
    ];
    let bristle_bottom = [
        (10.6, 14.0),
        (9.2, 14.4),
        (7.0, 14.7),
        (4.6, 14.3),
        (2.6, 13.5),
    ];
    // Volume: light facet above the centerline, dark below (the pencil's
    // facet pattern; the light half keeps the canonical bristle color).
    fill(
        pm,
        ts,
        &[
            (1.2, 12.0),
            (2.6, 10.5),
            (4.6, 9.7),
            (7.0, 9.3),
            (9.2, 9.6),
            (10.6, 10.0),
            (10.6, 12.0),
        ],
        Color32::from_rgb(216, 169, 107), // bristles, light facet
    );
    fill(
        pm,
        ts,
        &[
            (10.6, 12.0),
            (10.6, 14.0),
            (9.2, 14.4),
            (7.0, 14.7),
            (4.6, 14.3),
            (2.6, 13.5),
            (1.2, 12.0),
        ],
        Color32::from_rgb(192, 142, 84), // bristles, dark facet
    );
    // Paint-loaded tip over the facets (the brush has just picked up color).
    fill(
        pm,
        ts,
        &[
            (1.2, 12.0),
            (2.6, 10.5),
            (3.6, 11.0),
            (3.4, 13.0),
            (2.6, 13.5),
        ],
        Color32::from_rgb(110, 74, 40), // loaded tip
    );
    fill(
        pm,
        ts,
        &[(10.6, 9.9), (13.4, 9.9), (13.4, 14.1), (10.6, 14.1)],
        Color32::from_rgb(185, 190, 198), // metal ferrule
    );
    // The ferrule's crimp ridges (two thin darker lines near the bristles).
    for x in [11.6, 12.3] {
        stroke(
            pm,
            ts,
            &[(x, 10.1), (x, 13.9)],
            false,
            Color32::from_rgb(150, 157, 166),
            0.5,
        );
    }
    fill(
        pm,
        ts,
        &[(13.4, 10.4), (23.0, 10.4), (23.0, 12.0), (13.4, 12.0)],
        Color32::from_rgb(180, 113, 60), // handle, light facet
    );
    fill(
        pm,
        ts,
        &[(13.4, 12.0), (23.0, 12.0), (23.0, 13.6), (13.4, 13.6)],
        Color32::from_rgb(148, 85, 39), // handle, dark facet
    );
    stroke(
        pm,
        ts,
        bristle_top
            .iter()
            .chain(
                [
                    (10.6, 9.9),
                    (13.4, 9.9),
                    (13.4, 10.4),
                    (23.0, 10.4),
                    (23.0, 13.6),
                    (13.4, 13.6),
                    (13.4, 14.1),
                ]
                .iter(),
            )
            .chain(bristle_bottom.iter())
            .copied()
            .collect::<Vec<(f32, f32)>>()
            .as_slice(),
        true,
        Color32::from_rgb(78, 58, 36),
        OUTLINE_W,
    );
}

fn draw_eraser(pm: &mut Pixmap, ts: Transform) {
    // The classic pink slab: a parallelogram split along its long midline.
    let a = (4.6, 13.2);
    let b = (14.2, 6.8);
    let c = (19.6, 12.2);
    let d = (10.0, 18.6);
    let m1 = (7.3, 15.9);
    let m2 = (16.9, 9.5);
    fill(pm, ts, &[a, b, m2, m1], Color32::from_rgb(249, 183, 196)); // top face
    fill(pm, ts, &[m1, m2, c, d], Color32::from_rgb(239, 140, 164)); // front face
    stroke(
        pm,
        ts,
        &[a, b, c, d],
        true,
        Color32::from_rgb(92, 52, 66),
        OUTLINE_W,
    );
    stroke(
        pm,
        ts,
        &[m1, m2],
        false,
        Color32::from_rgb(92, 52, 66),
        OUTLINE_W,
    );
}

/// A classic eyedropper (owner request 2026-11-18: the old all-rectangle
/// stick read as a pen — the glass tapers to the fine tip and the rubber
/// bulb is a ROUND cap, the way paint apps draw pipettes). The blue liquid
/// fills the tip (the sample) and runs as a stripe inside the glass barrel;
/// the tip stays at [`PIPETTE_TIP`] (cursor hotspot). V3 (owner, after the
/// V36 pass — "still a bit like a needle"): the glass is a full CYLINDER
/// (constant 4.4 height) with a cone ONLY at the tip, and the collar between
/// glass and bulb got wider — spike → fat uniform tube → wide ring → bulb.
fn draw_pipette(pm: &mut Pixmap, ts: Transform) {
    // The glass: a cone only at the very tip (1.6 → 5.0), then a straight
    // cylinder (5.0..15.0 at a constant 9.8..14.2). The cylinder is
    // deliberately WIDER than the liquid stripe plus two outline
    // half-widths — otherwise the outline eats the glass and no opaque
    // glass pixel survives rasterization (caught by the glass test).
    fill(
        pm,
        ts,
        &[
            (1.6, 12.0),
            (5.0, 9.8),
            (15.0, 9.8),
            (15.0, 14.2),
            (5.0, 14.2),
        ],
        Color32::from_rgb(213, 223, 231), // glass: short cone + cylinder
    );
    fill(
        pm,
        ts,
        &[(5.6, 11.9), (14.4, 11.5), (14.4, 12.5), (5.6, 12.1)],
        Color32::from_rgb(95, 168, 220), // liquid stripe in the barrel
    );
    fill(
        pm,
        ts,
        &[(1.6, 12.0), (5.0, 11.6), (5.0, 12.4)],
        Color32::from_rgb(95, 168, 220), // liquid filling the tip (the sample)
    );
    fill(
        pm,
        ts,
        &[(15.0, 8.8), (18.0, 8.8), (18.0, 15.2), (15.0, 15.2)],
        Color32::from_rgb(94, 103, 112), // the WIDE metal collar ring
    );
    // The rubber bulb: a full circle pushed ONTO the collar — the bulb is
    // the icon's biggest red mass (d 6.2), the way a real pipette reads.
    // The silhouette arc below shares the same circle: center (19.9, 12.0),
    // r 3.1.
    fill(
        pm,
        ts,
        &arc_pts(19.9, 12.0, 3.1, 0.0, 360.0, 32),
        Color32::from_rgb(217, 87, 68), // rubber bulb
    );
    stroke(
        pm,
        ts,
        [
            (1.6, 12.0),
            (5.0, 9.8),
            (15.0, 9.8),
            (15.0, 8.8),
            (18.0, 8.8),
        ]
        .iter()
        .chain(arc_pts(19.9, 12.0, 3.1, 239.3, 480.7, 28).iter())
        .chain([(18.0, 15.2), (15.0, 15.2), (15.0, 14.2), (5.0, 14.2)].iter())
        .copied()
        .collect::<Vec<(f32, f32)>>()
        .as_slice(),
        true,
        Color32::from_rgb(58, 68, 77),
        OUTLINE_W,
    );
}

fn draw_shape(pm: &mut Pixmap, ts: Transform, mono: Color32) {
    stroke(pm, ts, &EMBLEM_RECT, true, mono, 1.9);
    // A CIRCLE instead of the old diamond (owner request 2026-11-18).
    stroke(pm, ts, &emblem_circle(), false, mono, 1.9);
}

/// The Text icon: a big serif-curved T with a SMALL lowercase t beside it
/// (owner request 2026-11-18: draw the T with curved lines, and a small
/// lowercase t next to the big one — like type specimens do).
fn draw_text(pm: &mut Pixmap, ts: Transform, mono: Color32) {
    // The big T's top bar with down-curved serif hooks at both ends, then
    // the stem with a curved foot to the right.
    let mut bar = quad_pts((4.0, 10.2), (4.0, 7.2), (5.2, 7.2), 8);
    bar.push((13.0, 7.2));
    bar.extend(quad_pts((13.0, 7.2), (14.2, 7.2), (14.2, 10.2), 8));
    stroke(pm, ts, &bar, false, mono, 2.0);
    let mut stem = vec![(9.1, 7.4)];
    stem.extend(quad_pts((9.1, 16.6), (9.1, 17.8), (10.6, 17.8), 8));
    stroke(pm, ts, &stem, false, mono, 2.0);
    // The small lowercase t: a hooked stem plus its crossbar, drawn thinner.
    let mut small = vec![(17.2, 10.4), (17.2, 16.0)];
    small.extend(quad_pts((17.2, 16.0), (17.2, 17.6), (18.6, 17.6), 8));
    stroke(pm, ts, &small, false, mono, 1.6);
    stroke(pm, ts, &[(15.4, 13.0), (19.0, 13.0)], false, mono, 1.6);
}

/// Rasterizes one tool icon into a `px × px` premultiplied-RGBA pixmap.
/// `px` must be in `1..=256` (the caller clamps it). Returns `None` only if
/// tiny-skia cannot allocate the pixmap (impossible for the clamped range).
pub(in crate::app::tool_icons) fn rasterize_tool_icon(
    tool: Tool,
    px: usize,
    text: Color32,
) -> Option<Pixmap> {
    let mut pm = Pixmap::new(px as u32, px as u32)?;
    match tool {
        Tool::Pencil => draw_pencil(
            &mut pm,
            // The pencil's emblem reads a touch up-right of the icon's
            // center (owner request 2026-11-21: nudge it "a touch
            // left-down"); the shift applies AFTER the rotate-about-
            // center — screen-fixed direction, scaled with the raster.
            nudged_icon_transform(px, TOOL_ANGLE, PENCIL_NUDGE.0, PENCIL_NUDGE.1),
        ),
        Tool::Brush => draw_brush(&mut pm, icon_transform(px, TOOL_ANGLE)),
        Tool::Eraser => draw_eraser(&mut pm, icon_transform(px, 0.0)),
        // The TOOLS array's placeholder slot: the live Select button draws
        // its MODE-AWARE mark through `rasterize_select_icon`
        // (`select_texture_id`) — this keeps the atlas's per-tool indices
        // aligned and gives the dashed-rect mark as the static fallback.
        Tool::Select => draw_select_rect(&mut pm, icon_transform(px, 0.0), text),
        Tool::Eyedropper => draw_pipette(&mut pm, icon_transform(px, TOOL_ANGLE)),
        Tool::Line => draw_line(&mut pm, icon_transform(px, 0.0), text),
        Tool::Shape => draw_shape(&mut pm, icon_transform(px, 0.0), text),
        Tool::Text => draw_text(&mut pm, icon_transform(px, 0.0), text),
        Tool::Fill => draw_fill(&mut pm, icon_transform(px, 0.0)),
    }
    Some(pm)
}

/// The Fill tool's icon (owner request 2026-12-02, the FINAL pass — the
/// pick out of the sixth round's three candidates, no more clones): the
/// square can with the liquid label band and the bail handle ride
/// CANDIDATE 2's angles — the clockwise tilt eased back 12 -> 10 deg
/// (the axis 55 deg off horizontal, the handle lean 20 deg, carried
/// along rigidly); the drop is CANDIDATE 1's textbook teardrop (the
/// owner's call — "there it is better"; the 8.0 height unchanged); the
/// label band grows the requested 1.5x, 2.9 -> 4.35, still centered on
/// the barrel ([`label_band`] + its geometry test pin the band's exact
/// parallelism to the lid and the base — the button-size skew the owner
/// spotted is rasterization AA, not geometry). The seventh pass
/// (owner request 2026-12-03) adds the finishing touches: the label's
/// shadow half goes DARKER (the band splits along the barrel's own facet
/// seam), the drop hangs from the mouth's left CORNER (the tip aimed at
/// the outline's center there) and the handle grows a touch (7.5 ->
/// 8.25).
const FILL_LIQUID: Color32 = Color32::from_rgb(95, 168, 220); // the pipette's blue

/// The label band's shadow-half blue: [`FILL_LIQUID`] scaled by the can's
/// own facet ratio (168/178/188 -> 134/144/154 is ~0.80 per channel), so
/// the band's shade step matches the metal's shade step.
const FILL_LIQUID_SHADOW: Color32 = Color32::from_rgb(76, 136, 180);

fn draw_fill(pm: &mut Pixmap, ts: Transform) {
    let tip = draw_fill_can(pm, ts, 10.0, 20.0);
    draw_drop_textbook(pm, ts, tip);
}

/// The label band's four corners: the mouth edge's endpoints `m1`/`m2`
/// translated `mid_t -+ half_t` down the axis `d`. PURE — the geometry
/// test in this module's `tests` pins what the owner asked to recheck in
/// the final pass: both band chords ARE the mouth edge translated along
/// the axis, so their direction is the lid's (and the base's) own —
/// exactly parallel for ANY axis; the ends run the axis itself (square,
/// not sheared), and both chord midpoints land at `mid_t` (centered). A
/// skew seen on the real 24 px button is anti-aliasing on the raw color
/// boundary, not this math.
fn label_band(
    m1: (f32, f32),
    m2: (f32, f32),
    d: (f32, f32),
    mid_t: f32,
    half_t: f32,
) -> [(f32, f32); 4] {
    let at = |edge: (f32, f32), t: f32| (edge.0 + d.0 * t, edge.1 + d.1 * t);
    [
        at(m1, mid_t - half_t),
        at(m2, mid_t - half_t),
        at(m2, mid_t + half_t),
        at(m1, mid_t + half_t),
    ]
}

/// The final can: the fifth pass's SQUARE (side 11.6; axis half = mouth
/// half-width = 5.8) rotated CLOCKWISE a further `tilt_deg` (the fifth
/// pass leaned the axis 45 deg off horizontal; 45 + tilt now), the bail
/// handle carried along RIGIDLY (the seventh pass's 8.25 length = 1.42x
/// the can's radius, the same root 2.6 down the axis; `handle_lean_deg`
/// = the fifth pass's 10 deg plus the same tilt), and the label band a
/// full 1.5x of the sixth pass's 2.9 — 4.35 wide, CENTERED on the barrel
/// (t 3.625..7.975 about the axis midpoint 5.8, [`label_band`]; the drop
/// may lap over the band's left end — the collision concern stayed
/// dropped and the drop paints LAST). Everything else is the fifth
/// pass's candidate 1 verbatim: the two metal facets, the closed
/// four-edge ink silhouette (no open lid, no ellipse), the 1.15-wide
/// handle strip over the facets and the rim. The seventh pass (owner
/// request 2026-12-03): the band's shadow HALF — the left one, over the
/// dark metal facet — overpaints [`FILL_LIQUID_SHADOW`] (the split seam
/// rides the axis line m -> base, exactly where the two facets meet;
/// drawn over the full band, so the seam's AA blends blue into blue, no
/// facet hairline through). Returns the drop's hang point: the mouth's
/// LEFT CORNER ITSELF (owner request: "aim at the square's corner — the
/// outline's center there") — the tip lands in the middle of the rim
/// ink where the lid's and the flank's strokes meet, no hairline gap by
/// construction.
fn draw_fill_can(
    pm: &mut Pixmap,
    ts: Transform,
    tilt_deg: f32,
    handle_lean_deg: f32,
) -> (f32, f32) {
    // The can's dark ink — the outline color the fill icon already carried
    // (one dark rim in both themes, the set's rule); the handle rides it too.
    const INK: Color32 = Color32::from_rgb(52, 58, 64);
    // The axis (`d`, mouth -> base) at 45 + tilt deg off horizontal — the
    // owner's clockwise turn; `p` runs the mouth edge, left lip -> right lip.
    let phi = (45.0 + tilt_deg).to_radians();
    let d = (phi.cos(), phi.sin());
    let p = (
        (phi - std::f32::consts::FRAC_PI_2).cos(),
        (phi - std::f32::consts::FRAC_PI_2).sin(),
    );
    let add = |pt: (f32, f32), v: (f32, f32), s: f32| (pt.0 + v.0 * s, pt.1 + v.1 * s);
    // THE SQUARE, symmetric about the icon's exact center (the fifth pass's
    // proportions, rigidly re-angled): side 11.6 on both axes.
    let half_len = 5.8;
    let a = 5.8;
    let c = (12.0, 12.0);
    let m = add(c, d, -half_len); // mouth center
    let base = add(c, d, half_len); // base center
    let m1 = add(m, p, -a); // the LEFT lip
    let m2 = add(m, p, a); // the right lip
    let b1 = add(m1, d, 2.0 * half_len);
    let b2 = add(m2, d, 2.0 * half_len);

    // The body's two metal facets (light upper-right flank, dark lower-left
    // one — the pencil's facet pattern, lit from above).
    fill(pm, ts, &[m, m2, b2, base], Color32::from_rgb(168, 178, 188));
    fill(pm, ts, &[m1, m, base, b1], Color32::from_rgb(134, 144, 154));

    // THE LABEL BAND (the final pass: the requested 1.5x, still
    // centered): one liquid-blue strip wrapping the barrel about the axis
    // midpoint — a chord pair perpendicular to the axis, full width
    // between the two silhouette edges. Drawn over the facets, under the
    // silhouette stroke — the ink rim bounds the band's ends cleanly.
    let band = label_band(m1, m2, d, 5.8, 2.175);
    fill(pm, ts, &band, FILL_LIQUID);
    // The SHADOW half (the seventh pass, owner request: the label darker
    // on the shadow side): the band's left half — the one over the dark
    // metal facet — overpaints the darker blue, the seam riding the axis
    // line m -> base exactly where the two facets part. Over the FULL
    // band, so the seam's anti-aliasing blends blue into blue — no facet
    // hairline through the label.
    let shadow_half = label_band(m1, m, d, 5.8, 2.175);
    fill(pm, ts, &shadow_half, FILL_LIQUID_SHADOW);

    // The CLOSED silhouette: all four edges stroked alike (the lid reads
    // exactly like the base — the standing "no open lid, no ellipse" rule);
    // no mouth disc, no paint surface.
    stroke(pm, ts, &[m1, m2, b2, b1], true, INK, OUTLINE_W);

    // The bail handle: ONE ink strip drawn over the facets and the rim
    // (it attaches to the VISIBLE wall, so nothing may paint over its
    // root) — Variant 1's handle carried along with the can's turn, the
    // seventh pass growing it a touch (7.5 -> 8.25 = 1.42x the can's
    // radius; the root and the lean stay).
    let lean = handle_lean_deg.to_radians();
    let handle_len = 8.25;
    let root = add(m, d, 2.6);
    let handle_top = (
        root.0 + handle_len * lean.sin(),
        root.1 - handle_len * lean.cos(),
    );
    stroke(pm, ts, &[root, handle_top], false, INK, 1.15);

    // The drop's hang point: the mouth's left corner itself (the seventh
    // pass, owner request: "move the pour point left and a bit lower —
    // aim at the square's corner, at the outline's center"). The corner
    // vertex IS the outline's centerline there: the tip lands in the
    // middle of the rim ink, no hairline gap by construction.
    m1
}

/// CANDIDATE 1's drop — the TEXTBOOK classic teardrop, drawn from scratch
/// (the fifth pass's drop is deleted outright): total height 8.0 (the old
/// drop's height — the one requested similarity), a round 2.9-radius belly
/// centered 5.1 under the tip, and one gently concave cubic per flank that
/// leaves the tip near-vertical and arrives TANGENT to the belly at the
/// shoulders (+-30 deg above the midline; the flank's second control sits
/// on the circle's tangent there, so the join is smooth — no shoulder kink,
/// the fifth pass's flaw, and the waist stays FULL — the neck may not pinch
/// into a balloon-on-a-string). Filled LAST, over the facets, the rim, the
/// band and the handle; the tip lands at the hang point — the mouth's
/// left corner, the middle of the rim ink (the seventh pass moved it
/// there from the pour chord 1.25 along the lip).
fn draw_drop_textbook(pm: &mut Pixmap, ts: Transform, tip: (f32, f32)) {
    let r = 2.9;
    let cy = 5.1; // belly center below the tip; the bottom lands 8.0 below
    let deg = 30.0_f32; // shoulder angle above the belly's midline
    let (sn, cs) = deg.to_radians().sin_cos();
    let sh = (r * cs, cy - r * sn); // right shoulder, drop-local (tip = 0,0)
    // The belly circle's tangent at the shoulder (unit, pointing down-along)
    let tang = (sn, cs);
    // Near-vertical departure at the tip; arrival along the tangent
    let c1 = (0.30, 1.30);
    let c2 = (sh.0 - tang.0 * 0.90, sh.1 - tang.1 * 0.90);
    let off = |q: (f32, f32)| (tip.0 + q.0, tip.1 + q.1);
    let right = cubic_pts(tip, off(c1), off(c2), off(sh), 16);
    let left = cubic_pts(
        tip,
        off((-c1.0, c1.1)),
        off((-c2.0, c2.1)),
        off((-sh.0, sh.1)),
        16,
    );
    let mut drop = right;
    drop.extend(
        arc_pts(tip.0, tip.1 + cy, r, -deg, 180.0 + deg, 24)
            .into_iter()
            .skip(1),
    );
    drop.extend(left[1..left.len() - 1].iter().rev().copied());
    fill(pm, ts, &drop, FILL_LIQUID);
}

#[cfg(test)]
mod tests;
