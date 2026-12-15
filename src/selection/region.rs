//! The selection's region algebra: the integer canvas rect
//! ([`IRect`]) and the two region kinds ([`Region`] — the rectangle drag
//! and the freeform lasso polygon) with their combine/clip/translate
//! operations. The pixel semantics (whole-pixel rects, the lasso's
//! center-in-polygon even-odd fill) are test-pinned in the parent module's
//! doc; the scanline painter here writes into the parent's
//! [`super::Mask`].

use super::Mask;
use eframe::egui::Pos2;

/// An integer pixel rectangle (canvas space): columns `x .. x + w`,
/// rows `y .. y + h`. `w`/`h` are `u32`, positions `i64` so a drag corner
/// outside the canvas never overflows on the way to a clamp.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IRect {
    pub x: i64,
    pub y: i64,
    pub w: u32,
    pub h: u32,
}

impl IRect {
    /// The rect clamped to a `width × height` canvas — empty results stay
    /// `None` (a selection dragged fully off the canvas selects nothing).
    pub fn clamped(self, width: u32, height: u32) -> Option<IRect> {
        let x0 = self.x.max(0);
        let y0 = self.y.max(0);
        let x1 = (self.x + self.w as i64).min(width as i64);
        let y1 = (self.y + self.h as i64).min(height as i64);
        if x1 <= x0 || y1 <= y0 {
            return None;
        }
        Some(IRect {
            x: x0,
            y: y0,
            w: (x1 - x0) as u32,
            h: (y1 - y0) as u32,
        })
    }

    /// The smallest rect covering BOTH rects (the mask grid's extent).
    pub fn union(self, other: IRect) -> IRect {
        let x0 = self.x.min(other.x);
        let y0 = self.y.min(other.y);
        let x1 = (self.x + self.w as i64).max(other.x + other.w as i64);
        let y1 = (self.y + self.h as i64).max(other.y + other.h as i64);
        IRect {
            x: x0,
            y: y0,
            w: (x1 - x0).max(1) as u32,
            h: (y1 - y0).max(1) as u32,
        }
    }
}

/// One selectable region. Points are raw canvas points (f32) — the pixel
/// semantics pin how they quantize (module doc).
#[derive(Clone, Debug, PartialEq)]
pub enum Region {
    /// A rectangle dragged between two corners (order-insensitive).
    Rect { a: Pos2, b: Pos2 },
    /// A freeform lasso path, auto-closed (the last point connects to the
    /// first). Fewer than 3 DISTINCT points select nothing.
    Lasso { points: Vec<Pos2> },
    /// A magic-wand flood-fill region (owner request 2026-11-23: "a magic-wand
    /// selection like Paint.NET's"): the EXACT pixel set the flood
    /// reached, sorted and deduplicated `(x, y)` pairs of canvas pixel
    /// coordinates. The pixel semantics are EXACT integers — the wand
    /// selected these pixels, no center rule involved. An empty set selects
    /// nothing (the same degenerate rule the lasso's fewer-than-3 follow).
    Wand { pixels: Vec<(i64, i64)> },
}

impl Region {
    /// The region's integer bounding box (unclamped — the caller clamps to
    /// the canvas).
    pub fn integer_bounds(&self) -> IRect {
        let (min_x, max_x, min_y, max_y) = match self {
            Region::Rect { a, b } => (a.x.min(b.x), a.x.max(b.x), a.y.min(b.y), a.y.max(b.y)),
            Region::Lasso { points } => {
                let (mut min_x, mut min_y) = (f32::INFINITY, f32::INFINITY);
                let (mut max_x, mut max_y) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
                for p in points {
                    min_x = min_x.min(p.x);
                    max_x = max_x.max(p.x);
                    min_y = min_y.min(p.y);
                    max_y = max_y.max(p.y);
                }
                (min_x, max_x, min_y, max_y)
            }
            Region::Wand { pixels } => {
                let (mut min_x, mut min_y) = (i64::MAX, i64::MAX);
                let (mut max_x, mut max_y) = (i64::MIN, i64::MIN);
                for (x, y) in pixels {
                    min_x = min_x.min(*x);
                    max_x = max_x.max(*x + 1);
                    min_y = min_y.min(*y);
                    max_y = max_y.max(*y + 1);
                }
                (min_x as f32, max_x as f32, min_y as f32, max_y as f32)
            }
        };
        IRect {
            x: min_x.floor() as i64,
            y: min_y.floor() as i64,
            w: ((max_x.ceil() - min_x.floor()) as u32).max(1),
            h: ((max_y.ceil() - min_y.floor()) as u32).max(1),
        }
    }

    /// The region's integer pixel rect (a rect's exact selection area; a
    /// lasso's bounding box). A degenerate lasso (fewer than 3 distinct
    /// points) yields `None`.
    pub fn pixel_rect(&self) -> Option<IRect> {
        if let Region::Lasso { points } = self
            && distinct_points(points).len() < 3
        {
            return None;
        }
        if let Region::Wand { pixels } = self
            && pixels.is_empty()
        {
            return None;
        }
        Some(self.integer_bounds())
    }

    /// Whether the canvas POINT hits the region: the rect test is the
    /// point's pixel inside the integer rect; the lasso runs the even-odd
    /// point-in-polygon test at the exact point (the continuous form of the
    /// same rule the scanline fill uses).
    pub fn contains(&self, p: Pos2) -> bool {
        match self {
            Region::Rect { a, b } => {
                let (min_x, max_x) = (a.x.min(b.x).floor(), a.x.max(b.x).ceil());
                let (min_y, max_y) = (a.y.min(b.y).floor(), a.y.max(b.y).ceil());
                p.x >= min_x && p.x < max_x && p.y >= min_y && p.y < max_y
            }
            Region::Lasso { points } => point_in_polygon(p, points),
            Region::Wand { pixels } => {
                // The pixel UNDER the point (the exact-integer semantics):
                // binary search over the sorted set.
                pixels
                    .binary_search(&(p.x.floor() as i64, p.y.floor() as i64))
                    .is_ok()
            }
        }
    }

    /// Paints the region's selected pixels into the mask (or un-paints
    /// them — a subtract paints `false`).
    pub(super) fn paint(&self, mask: &mut Mask, add: bool) {
        match self {
            Region::Rect { a, b } => {
                let (x0, x1) = (a.x.min(b.x).floor() as i64, a.x.max(b.x).ceil() as i64);
                let (y0, y1) = (a.y.min(b.y).floor() as i64, a.y.max(b.y).ceil() as i64);
                for py in y0..y1 {
                    for px in x0..x1 {
                        mask.set(px, py, add);
                    }
                }
            }
            Region::Lasso { points } => fill_polygon_scanline(mask, points, add),
            Region::Wand { pixels } => {
                for (x, y) in pixels {
                    mask.set(*x, *y, add);
                }
            }
        }
    }

    /// The region intersected with the canvas rect (owner bug report
    /// 2026-11-20: a move that lands PARTIALLY off-canvas must shrink the
    /// selection with the pixels — the stamp clips them, so the region
    /// list must follow, or the next move "heals" the full shape and
    /// claims pixels that no longer exist). `None` = the region lies
    /// fully outside the canvas (or degenerates).
    pub fn clipped_to(self, width: u32, height: u32) -> Option<Region> {
        match self {
            Region::Rect { a, b } => {
                let (min_x, max_x) = (a.x.min(b.x).max(0.0), a.x.max(b.x).min(width as f32));
                let (min_y, max_y) = (a.y.min(b.y).max(0.0), a.y.max(b.y).min(height as f32));
                if max_x <= min_x || max_y <= min_y {
                    return None;
                }
                Some(Region::Rect {
                    a: Pos2::new(min_x, min_y),
                    b: Pos2::new(max_x, max_y),
                })
            }
            Region::Lasso { points } => {
                let clipped = clip_polygon_to_rect(&points, width as f32, height as f32);
                // Fewer than 3 DISTINCT points select nothing (the module rule).
                (distinct_points(&clipped).len() >= 3).then_some(Region::Lasso { points: clipped })
            }
            Region::Wand { pixels } => {
                let mut clipped: Vec<(i64, i64)> = pixels
                    .iter()
                    .copied()
                    .filter(|(x, y)| *x >= 0 && *y >= 0 && *x < width as i64 && *y < height as i64)
                    .collect();
                clipped.sort();
                clipped.dedup();
                (!clipped.is_empty()).then_some(Region::Wand { pixels: clipped })
            }
        }
    }
}

/// One Sutherland–Hodgman half-plane pass: keep the polygon's points where
/// `coord ≥ bound` or `coord ≤ bound`, closing the cut with the segment ×
/// plane crossings. `horizontal` picks the clipped axis.
fn clip_halfplane(poly: Vec<Pos2>, horizontal: bool, bound: f32, keep_ge: bool) -> Vec<Pos2> {
    let inside = |p: &Pos2| {
        let c = if horizontal { p.x } else { p.y };
        if keep_ge { c >= bound } else { c <= bound }
    };
    let cross = |a: &Pos2, b: &Pos2| -> Pos2 {
        let (ca, cb) = if horizontal { (a.x, b.x) } else { (a.y, b.y) };
        // Both endpoints straddle the plane, so cb != ca: t is finite.
        let t = (bound - ca) / (cb - ca);
        if horizontal {
            Pos2::new(bound, a.y + (b.y - a.y) * t)
        } else {
            Pos2::new(a.x + (b.x - a.x) * t, bound)
        }
    };
    let mut out = Vec::with_capacity(poly.len() + 1);
    let n = poly.len();
    for i in 0..n {
        let cur = poly[i];
        let prev = poly[(i + n - 1) % n];
        match (inside(&prev), inside(&cur)) {
            (true, true) => out.push(cur),
            (true, false) => out.push(cross(&prev, &cur)),
            (false, true) => {
                out.push(cross(&prev, &cur));
                out.push(cur);
            }
            (false, false) => {}
        }
    }
    out
}

/// Sutherland–Hodgman: clip the polygon against the canvas rect, one edge
/// half-plane at a time. For a path that leaves and re-enters the canvas
/// SH leaves zero-width connecting bridges — they contribute nothing to
/// the scanline fill, and the ants derive from the MASK, so the true
/// contour stays true.
fn clip_polygon_to_rect(points: &[Pos2], w: f32, h: f32) -> Vec<Pos2> {
    let mut poly = points.to_vec();
    for (horizontal, bound, keep_ge) in [
        (true, 0.0, true),
        (true, w, false),
        (false, 0.0, true),
        (false, h, false),
    ] {
        if poly.len() < 3 {
            return Vec::new();
        }
        poly = clip_halfplane(poly, horizontal, bound, keep_ge);
    }
    poly
}

/// The even-odd point-in-polygon test (the lasso's continuous hit rule).
fn point_in_polygon(p: Pos2, points: &[Pos2]) -> bool {
    let mut inside = false;
    let mut j = points.len().saturating_sub(1);
    for (i, pi) in points.iter().enumerate() {
        let pj = points[j];
        // The half-open edge rule ((yi > py) != (yj > py)) keeps vertices
        // from double-counting.
        let crosses = (pi.y > p.y) != (pj.y > p.y)
            && p.x < (pj.x - pi.x) * (p.y - pi.y) / (pj.y - pi.y) + pi.x;
        if crosses {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// The lasso's scanline fill: for each pixel row, intersect the polygon's
/// edges with the row's center line (`y + 0.5`) and fill the spans between
/// crossing pairs — a pixel is selected iff its CENTER is inside (module
/// doc). A degenerate lasso (fewer than 3 distinct points) paints nothing.
fn fill_polygon_scanline(mask: &mut Mask, points: &[Pos2], add: bool) {
    let distinct = distinct_points(points);
    if distinct.len() < 3 {
        return;
    }
    let n = distinct.len();
    for row in mask.y..mask.y + mask.h as i64 {
        let cy = row as f64 + 0.5;
        let mut crossings: Vec<f64> = Vec::new();
        let mut j = n - 1;
        for (i, pi) in distinct.iter().enumerate() {
            let pj = distinct[j];
            let (y_i, y_j) = (pi.y as f64, pj.y as f64);
            if (y_i <= cy && cy < y_j) || (y_j <= cy && cy < y_i) {
                let t = (cy - y_i) / (y_j - y_i);
                crossings.push(pi.x as f64 + t * (pj.x - pi.x) as f64);
            }
            j = i;
        }
        crossings.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        // Crossing pairs span selected pixel runs: pixel px is selected iff
        // its center px + 0.5 lies in [xa, xb).
        for pair in crossings.chunks(2) {
            if let [xa, xb] = pair {
                let px0 = (*xa - 0.5).ceil() as i64;
                let px1 = (*xb - 0.5).ceil() as i64;
                for px in px0..px1 {
                    mask.set(px, row, add);
                }
            }
        }
    }
}

/// Consecutive duplicate points collapsed (the lasso drag may push the same
/// point twice on slow pointer frames).
fn distinct_points(points: &[Pos2]) -> Vec<Pos2> {
    let mut out: Vec<Pos2> = Vec::with_capacity(points.len());
    for p in points {
        if out.last().is_none_or(|last| *last != *p) {
            out.push(*p);
        }
    }
    out
}
