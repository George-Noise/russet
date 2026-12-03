use super::*;

#[test]
fn the_label_band_is_exactly_parallel_to_the_lid_and_the_base() {
    // The final pass's recheck (owner request 2026-12-02): the label looked
    // skewed on the real button. The geometry is parallel BY CONSTRUCTION:
    // both band chords are the mouth edge translated along the axis, so
    // their direction vector IS the mouth edge's — exactly parallel to the
    // lid and the base for any axis — and the ends run the axis itself. A
    // skew on the 24 px button is rasterization AA on the raw color
    // boundary, not this math; this test guards it against regressions.
    let d = (0.6, 0.8); // any unit axis
    let m1 = (2.0, 3.0);
    let m2 = (6.0, 0.0); // the mouth edge, PERPENDICULAR to the axis —
    // the icon's own construction (m2 - m1 runs the axis's normal), which
    // is what makes "t down the axis from m1" the band's parameter at all.
    let band = label_band(m1, m2, d, 5.8, 2.175);
    let cross = |a: (f32, f32), b: (f32, f32)| a.0 * b.1 - a.1 * b.0;
    let mouth = (m2.0 - m1.0, m2.1 - m1.1);

    // Both long edges: parallel to the mouth edge (the lid and the base
    // share its direction).
    let top = (band[1].0 - band[0].0, band[1].1 - band[0].1);
    let bottom = (band[2].0 - band[3].0, band[2].1 - band[3].1);
    assert!(
        cross(top, mouth).abs() < 1e-4 && cross(bottom, mouth).abs() < 1e-4,
        "the band's long edges must be parallel to the lid and the base"
    );

    // The end edges: parallel to the axis — square to the lid, not sheared.
    let left = (band[3].0 - band[0].0, band[3].1 - band[0].1);
    let right = (band[2].0 - band[1].0, band[2].1 - band[1].1);
    assert!(
        cross(left, d).abs() < 1e-4 && cross(right, d).abs() < 1e-4,
        "the band's ends must run the axis - square to the lid, not sheared"
    );

    // Centered: both chords sit at mid_t -+ half_t down the axis from the
    // mouth edge (the icon passes 5.8 / 2.175 — the barrel's axis midpoint
    // and half of the 1.5x-grown 4.35 width).
    let t = |pt: (f32, f32)| (pt.0 - m1.0) * d.0 + (pt.1 - m1.1) * d.1;
    assert!(
        (t(band[0]) - 3.625).abs() < 1e-4
            && (t(band[1]) - 3.625).abs() < 1e-4
            && (t(band[2]) - 7.975).abs() < 1e-4
            && (t(band[3]) - 7.975).abs() < 1e-4,
        "the band must sit centered about the barrel's axis midpoint"
    );

    // The full width is exactly the sixth pass's 2.9 grown the requested
    // 1.5x.
    let dist = |a: (f32, f32), b: (f32, f32)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
    assert!(
        (dist(band[0], band[3]) - 4.35).abs() < 1e-4,
        "the band's width must be 2.9 * 1.5"
    );
}

#[test]
fn the_band_shadow_half_splits_gap_free_along_the_axis() {
    // The seventh pass (owner request 2026-12-03: the label darker on the
    // shadow side) draws the band in TWO fills through the same pure
    // helper: the shadow half is `label_band(m1, m, ..)` (the mouth edge's
    // left half, over the dark facet), the light one `label_band(m, m2,
    // ..)`. The split must be gap-free and cover EXACTLY the full band:
    // the halves' shared seam chord (at the mouth's midpoint m) is
    // computed by both calls and must coincide bitwise, the four outer
    // corners must equal the full band's, and the seam must run the axis
    // itself (square to the lid, like the outer ends the parallel test
    // above pins).
    let d = (0.6, 0.8); // any unit axis
    let m1 = (2.0, 3.0);
    let m2 = (6.0, 0.0); // the mouth edge, PERPENDICULAR to the axis —
    // the icon's own construction (see the parallel test above).
    let m = ((m1.0 + m2.0) / 2.0, (m1.1 + m2.1) / 2.0); // the mouth's midpoint
    let shadow = label_band(m1, m, d, 5.8, 2.175);
    let light = label_band(m, m2, d, 5.8, 2.175);
    let full = label_band(m1, m2, d, 5.8, 2.175);

    // The seam chord: identical endpoints from both halves (gap-free).
    assert_eq!(
        shadow[1], light[0],
        "the seam chord's first end must coincide"
    );
    assert_eq!(
        shadow[2], light[3],
        "the seam chord's second end must coincide"
    );
    // The halves tile the full band: the outer corners match exactly.
    assert_eq!(
        shadow[0], full[0],
        "the shadow half's left-top must be the band's"
    );
    assert_eq!(
        light[1], full[1],
        "the light half's right-top must be the band's"
    );
    assert_eq!(
        light[2], full[2],
        "the light half's right-bottom must be the band's"
    );
    assert_eq!(
        shadow[3], full[3],
        "the shadow half's left-bottom must be the band's"
    );
    // The seam runs the axis (square to the lid, not sheared).
    let cross = |a: (f32, f32), b: (f32, f32)| a.0 * b.1 - a.1 * b.0;
    let seam = (shadow[2].0 - shadow[1].0, shadow[2].1 - shadow[1].1);
    assert!(
        cross(seam, d).abs() < 1e-4,
        "the seam chord must run the axis - square to the lid"
    );
}

#[test]
fn the_drop_hangs_from_the_mouths_left_corner() {
    // The seventh pass (owner request: "move the pour point left and a bit
    // lower — aim at the square's corner, at the outline's center"): the
    // hang point IS the mouth's left corner m1 — the vertex where the
    // lid's and the flank's outline strokes meet, i.e. the outline's own
    // center there (the tip lands in the middle of the rim ink, no
    // hairline gap by construction). The construction is mirrored from
    // draw_fill_can's documented recipe (tilt 10 deg -> the axis 55 deg
    // off horizontal; the square's side 11.6, centered at (12, 12)) and
    // the returned hang point must land on the corner — and LEFT of and
    // LOWER than the sixth pass's pour-chord anchor it replaced.
    let tilt = 10.0_f32;
    let phi = (45.0 + tilt).to_radians();
    let d = (phi.cos(), phi.sin());
    let p = (
        (phi - std::f32::consts::FRAC_PI_2).cos(),
        (phi - std::f32::consts::FRAC_PI_2).sin(),
    );
    let (half_len, a) = (5.8_f32, 5.8_f32);
    let c = (12.0_f32, 12.0_f32);
    let m = (c.0 + d.0 * -half_len, c.1 + d.1 * -half_len);
    let m1 = (m.0 + p.0 * -a, m.1 + p.1 * -a);

    let mut pm = Pixmap::new(24, 24).expect("pixmap");
    let tip = draw_fill_can(&mut pm, Transform::identity(), tilt, 20.0);
    let dist = ((tip.0 - m1.0).powi(2) + (tip.1 - m1.1).powi(2)).sqrt();
    assert!(dist < 1e-4, "the tip must sit at the mouth's left corner");

    // The directional request pinned: left of AND below the old anchor
    // (the pour chord's midpoint 1.25 along the lip, tucked 0.3 past the
    // rim — the sixth pass's hang point).
    let old = (m1.0 + p.0 * 1.25 + d.0 * 0.3, m1.1 + p.1 * 1.25 + d.1 * 0.3);
    assert!(
        tip.0 < old.0 && tip.1 > old.1,
        "the pour point must sit left of and below the old chord midpoint"
    );
}
