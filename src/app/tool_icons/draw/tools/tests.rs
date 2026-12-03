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
