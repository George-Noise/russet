//! The pure selection domain (owner request 2026-11-20): regions of one of
//! two kinds — a rectangle dragged between two corners or a freeform lasso
//! polygon auto-closed on release — combined into ONE selection with
//! replace / add (Shift) / subtract (Alt) semantics, plus the pixel-level
//! helpers the ops (copy / cut / move / crop) build on. Pure functions of a
//! pixmap — the gesture state, the App wiring and the overlay rendering
//! live in [`crate::app::selection`], the crop orchestration (one node per
//! layer, like the Resize dialog's) in [`crate::layers::LayerStack
//! ::crop_all`]. The module is a sibling of `tools`/`text` for the same
//! reason those are top-level: no `App`, no egui interaction — testable
//! math.
//!
//! ## Model
//!
//! A [`Selection`] is a list of OPERATIONS: `(region, add?)` pairs applied
//! in order over the pixel grid — the adds paint their region's pixels in,
//! the subtracts paint them back out. The PIXEL TRUTH ([`Mask`]) is always
//! derivable from the list, so subtract works at the pixel level (a hole
//! cut from a bigger rectangle stays a hole no matter how the regions
//! overlap), while the MOVE just translates the points and everything
//! re-derives. Nothing here allocates beyond the selection's bounding box.
//!
//! ## Pixel semantics (test-pinned)
//!
//! - A RECT region selects every pixel whose column/row lies in
//!   `[floor(min), ceil(max))` of the two drag corners — whole pixels: the
//!   drag (10.3, 5.7)→(40.6, 30.2) selects columns 10..=40 / rows 5..=30.
//! - A LASSO region selects a pixel iff its CENTER (`x + 0.5`, `y + 0.5`)
//!   lies inside the closed polygon (the classic even-odd scanline fill); a
//!   lasso of fewer than 3 distinct points selects nothing.
//! - The ANTS ([`Selection::ants`]) are the TRUE selection contour: the
//!   crack-boundary loops between selected and unselected pixels
//!   (collinear unit steps merged into long segments), so add/subtract
//!   shapes — holes included — outline exactly. Loops trace clockwise
//!   around selected pixels (the selected side stays on the travel's
//!   right); at a diagonal-touch (checkerboard) corner the walk turns
//!   RIGHT, keeping the two touching loops separate.
use eframe::egui::Pos2;

mod flood;
mod pixels;
mod region;

pub use flood::{FloodSpan, flood_pixels, flood_spans, tolerance_from_percent};
pub use pixels::{
    erase_masked, erase_masked_by, extract_masked, restore_region, stamp, stamp_masked,
};
pub use region::{IRect, Region};

/// A bbox-tight boolean grid: bit `(ix, iy)` is the pixel
/// `(x + ix, y + iy)`. Built from a selection's ops by
/// [`Selection::build_mask`], consumed by the pixel helpers below.
#[derive(Clone, Debug)]
pub struct Mask {
    pub x: i64,
    pub y: i64,
    pub w: u32,
    pub h: u32,
    bits: Vec<bool>,
}

impl Mask {
    fn new(x: i64, y: i64, w: u32, h: u32) -> Self {
        Self {
            x,
            y,
            w,
            h,
            bits: vec![false; w as usize * h as usize],
        }
    }

    /// Whether the absolute pixel is selected (outside the grid = false).
    pub fn get(&self, px: i64, py: i64) -> bool {
        let (ix, iy) = (px - self.x, py - self.y);
        if ix < 0 || iy < 0 || ix >= self.w as i64 || iy >= self.h as i64 {
            return false;
        }
        self.bits[iy as usize * self.w as usize + ix as usize]
    }

    fn set(&mut self, px: i64, py: i64, v: bool) {
        let (ix, iy) = (px - self.x, py - self.y);
        if ix < 0 || iy < 0 || ix >= self.w as i64 || iy >= self.h as i64 {
            return;
        }
        self.bits[iy as usize * self.w as usize + ix as usize] = v;
    }

    /// The tight pixel bounds of the SELECTED bits (a subtract can shrink
    /// or empty the union box the grid was built with).
    pub(crate) fn tight_bounds(&self) -> Option<IRect> {
        let (mut min_x, mut min_y) = (i64::MAX, i64::MAX);
        let (mut max_x, mut max_y) = (i64::MIN, i64::MIN);
        for iy in 0..self.h as i64 {
            for ix in 0..self.w as i64 {
                if self.bits[iy as usize * self.w as usize + ix as usize] {
                    let (px, py) = (self.x + ix, self.y + iy);
                    min_x = min_x.min(px);
                    min_y = min_y.min(py);
                    max_x = max_x.max(px + 1);
                    max_y = max_y.max(py + 1);
                }
            }
        }
        if max_x <= min_x {
            return None;
        }
        Some(IRect {
            x: min_x,
            y: min_y,
            w: (max_x - min_x) as u32,
            h: (max_y - min_y) as u32,
        })
    }
}

/// One applied selection operation: the region and whether it ADDS its
/// pixels (Shift gesture / a fresh drag) or SUBTRACTS them (Alt gesture).
#[derive(Clone, Debug, PartialEq)]
pub struct SelectOp {
    pub region: Region,
    pub add: bool,
}

/// The selection state: the op list PLUS the derived views (the tight
/// bounds and the boundary loops) recomputed on every mutation — regions
/// are few and every derived thing is bbox-tight, so a refresh is cheap
/// next to the ops it gates.
#[derive(Clone, Debug, Default)]
pub struct Selection {
    ops: Vec<SelectOp>,
    /// The crack-boundary loops (canvas-space corner points, collinear runs
    /// merged), refreshed with the bounds.
    ants: Vec<Vec<Pos2>>,
    bounds: Option<IRect>,
}

impl Selection {
    pub fn clear(&mut self) {
        self.ops.clear();
        self.ants.clear();
        self.bounds = None;
    }

    pub fn is_empty(&self) -> bool {
        self.bounds.is_none()
    }

    /// The cached boundary loops (empty = no selection).
    pub fn ants(&self) -> &[Vec<Pos2>] {
        &self.ants
    }

    /// The tight pixel bounds — `None` when empty.
    pub fn bounds(&self) -> Option<IRect> {
        self.bounds
    }

    /// Whether the canvas point is selected: inside at least one ADD
    /// region and no SUBTRACT region (the exact continuous form of the
    /// mask rule — the move gesture's hit test).
    pub fn contains(&self, p: Pos2) -> bool {
        self.ops
            .iter()
            .filter(|op| op.region.contains(p))
            .any(|op| op.add)
            && !self.ops.iter().any(|op| !op.add && op.region.contains(p))
    }

    /// The pixel truth of the whole selection: the ops painted in order
    /// over the union bbox of the ADD regions (subtracts outside it remove
    /// nothing), clamped to the canvas.
    pub fn build_mask(&self, width: u32, height: u32) -> Option<Mask> {
        let mut union: Option<IRect> = None;
        for op in &self.ops {
            if !op.add {
                continue;
            }
            if let Some(rect) = op
                .region
                .pixel_rect()
                .and_then(|r| r.clamped(width, height))
            {
                union = Some(match union {
                    None => rect,
                    Some(u) => u.union(rect),
                });
            }
        }
        let union = union?;
        let mut mask = Mask::new(union.x, union.y, union.w, union.h);
        for op in &self.ops {
            op.region.paint(&mut mask, op.add);
        }
        Some(mask)
    }

    /// A plain gesture: `Some(region)` replaces the whole selection, `None`
    /// deselects (a plain lasso click).
    pub fn replace(&mut self, region: Option<Region>, width: u32, height: u32) {
        self.ops = region
            .map(|r| SelectOp {
                region: r,
                add: true,
            })
            .into_iter()
            .collect();
        self.refresh(width, height);
    }

    /// Shift gesture: union the region in.
    pub fn add(&mut self, region: Region, width: u32, height: u32) {
        self.ops.push(SelectOp { region, add: true });
        self.refresh(width, height);
    }

    /// Alt gesture: cut the region's pixels out (appended as a subtract op;
    /// the mask derives it away on the next refresh).
    pub fn subtract(&mut self, region: Region, width: u32, height: u32) {
        self.ops.push(SelectOp { region, add: false });
        self.refresh(width, height);
    }

    /// Moves every region by an integer pixel offset — the move gesture's
    /// commit. Everything (mask, bounds, loops) re-derives from the moved
    /// points.
    pub fn translate(&mut self, dx: i64, dy: i64, width: u32, height: u32) {
        if dx == 0 && dy == 0 {
            return;
        }
        for op in &mut self.ops {
            match &mut op.region {
                Region::Rect { a, b } => {
                    a.x += dx as f32;
                    a.y += dy as f32;
                    b.x += dx as f32;
                    b.y += dy as f32;
                }
                Region::Lasso { points } => {
                    for p in points {
                        p.x += dx as f32;
                        p.y += dy as f32;
                    }
                }
                Region::Wand { pixels } => {
                    for (x, y) in pixels {
                        *x += dx;
                        *y += dy;
                    }
                }
            }
        }
        self.refresh(width, height);
    }

    /// Clips every op's region to the canvas rect and drops the regions
    /// that fell outside entirely; an empty result deselects (owner bug
    /// report 2026-11-20, the move commit's clip). The derived views
    /// (bounds, ants, mask) were always canvas-clamped — but the OPS were
    /// not, and `contains` (the move hit test) and `translate` work on the
    /// ops: an off-canvas excursion would restore the full region shape on
    /// the next move, claiming pixels the canvas no longer holds.
    pub fn clip_to_canvas(&mut self, width: u32, height: u32) {
        self.ops = self
            .ops
            .drain(..)
            .filter_map(|mut op| {
                op.region = op.region.clipped_to(width, height)?;
                Some(op)
            })
            .collect();
        self.refresh(width, height);
    }

    /// Recomputes the tight bounds and the boundary loops from the ops.
    fn refresh(&mut self, width: u32, height: u32) {
        self.ants.clear();
        self.bounds = None;
        if let Some(mask) = self.build_mask(width, height)
            && let Some(bounds) = mask.tight_bounds()
        {
            self.bounds = Some(bounds);
            self.ants = trace_boundary_loops(&mask);
        }
    }
}

/// Traces the mask's crack-boundary loops (module doc): directed unit edges
/// between selected and unselected pixels, chained with the right-turn rule
/// at diagonal-touch corners, collinear runs merged. Canvas-space corners.
fn trace_boundary_loops(mask: &Mask) -> Vec<Vec<Pos2>> {
    /// The direction cycle R → D → L → U (clockwise); the right turn from
    /// `d` is the next entry.
    #[derive(Clone, Copy, PartialEq)]
    enum Dir {
        R,
        D,
        L,
        U,
    }
    impl Dir {
        fn right(self) -> Self {
            match self {
                Dir::R => Dir::D,
                Dir::D => Dir::L,
                Dir::L => Dir::U,
                Dir::U => Dir::R,
            }
        }
    }
    // Outgoing directed edges per corner: at most two (the diagonal-touch
    // case). The walk pops them, so a Vec of removable entries.
    type EdgeTarget = (Dir, (i64, i64));
    type EdgeMap = std::collections::HashMap<(i64, i64), Vec<EdgeTarget>>;
    let mut edges: EdgeMap = std::collections::HashMap::new();
    for py in mask.y..mask.y + mask.h as i64 {
        for px in mask.x..mask.x + mask.w as i64 {
            if !mask.get(px, py) {
                continue;
            }
            let mut edge = |dir: Dir, from: (i64, i64), to: (i64, i64)| {
                edges.entry(from).or_default().push((dir, to));
            };
            if !mask.get(px, py - 1) {
                edge(Dir::R, (px, py), (px + 1, py)); // top edge, rightward
            }
            if !mask.get(px + 1, py) {
                edge(Dir::D, (px + 1, py), (px + 1, py + 1)); // right edge, down
            }
            if !mask.get(px, py + 1) {
                edge(Dir::L, (px + 1, py + 1), (px, py + 1)); // bottom edge, left
            }
            if !mask.get(px - 1, py) {
                edge(Dir::U, (px, py + 1), (px, py)); // left edge, upward
            }
        }
    }
    let mut loops = Vec::new();
    // Chain edges into loops until every edge is consumed. The same-loop
    // continuation at a diagonal-touch corner is the RIGHT turn (module
    // doc); elsewhere the single candidate wins.
    while let Some(&start) = edges.iter().find(|(_, v)| !v.is_empty()).map(|(k, _)| k) {
        let Some((dir0, next0)) = edges.get_mut(&start).and_then(|v| {
            if v.is_empty() {
                None
            } else {
                Some(v.remove(0))
            }
        }) else {
            break;
        };
        let mut points = vec![Pos2::new(start.0 as f32, start.1 as f32)];
        let mut corner = next0;
        let mut incoming = dir0;
        while corner != start {
            let Some(candidates) = edges.get_mut(&corner) else {
                break;
            };
            if candidates.is_empty() {
                break;
            }
            let index = candidates
                .iter()
                .position(|(d, _)| *d == incoming.right())
                .or_else(|| candidates.iter().position(|(d, _)| *d == incoming))
                .unwrap_or(0);
            let (dir, next) = candidates.remove(index);
            points.push(Pos2::new(corner.0 as f32, corner.1 as f32));
            corner = next;
            incoming = dir;
        }
        if corner == start && points.len() >= 4 {
            loops.push(merge_collinear(points));
        }
    }
    loops
}

/// Drops the intermediate corners of collinear unit runs, so a 100-px
/// rectangle's loop is 4 corners, not 400.
fn merge_collinear(points: Vec<Pos2>) -> Vec<Pos2> {
    if points.len() < 3 {
        return points;
    }
    let mut out: Vec<Pos2> = Vec::with_capacity(points.len());
    let n = points.len();
    for i in 0..n {
        let prev = points[(i + n - 1) % n];
        let cur = points[i];
        let next = points[(i + 1) % n];
        let (dx1, dy1) = (cur.x - prev.x, cur.y - prev.y);
        let (dx2, dy2) = (next.x - cur.x, next.y - cur.y);
        let cross = dx1 * dy2 - dy1 * dx2;
        if cross != 0.0 {
            out.push(cur);
        }
    }
    out
}

#[cfg(test)]
mod tests;
