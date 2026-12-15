//! The flood-fill core (owner request 2026-11-23: the magic-wand
//! selection) shared by the wand and the Fill tool: the span-based scan
//! ([`flood_spans`]) with the per-channel tolerance window
//! ([`tolerance_from_percent`] converts the panel's percent), the probe
//! against the SEED color (not the running neighbor), and the pixel-list
//! derivation ([`flood_pixels`] / [`spans_to_sorted_pixels`]).

use eframe::egui::Color32;

/// Converts the panel's PERCENT threshold (the users' unit — owner request
/// 2026-11-23: "% is far easier for people to understand") into the per-channel
/// tolerance `flood_pixels` compares with: `pct × 255 / 100`, so 0 % = the
/// exact color only, 100 % = every pixel matches. 13 % (the startup value)
/// maps to 33 ≈ the pre-slider const 32.
///
/// The magic wand and the Fill tool use ONE method driven by ONE slider:
/// both floods read `ToolState::flood_tolerance_pct` (the Select panel's
/// wand row and the Fill settings share the percent threshold) and go
/// through this one conversion into [`flood_pixels`]'s per-channel
/// tolerance.
pub fn tolerance_from_percent(pct: u8) -> u8 {
    ((pct as u32) * 255 / 100) as u8
}

/// The flood-fill core (owner request 2026-11-23: the magic-wand selection
/// One horizontal run of flooded pixels on row `y`, `x0` and `x1` both
/// inclusive. The span form of the flood output: the fill's write and the
/// pixel-list derivation consume RUNS, so the per-pixel bookkeeping the old
/// BFS paid never happens on the hot path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FloodSpan {
    pub y: i64,
    pub x0: i64,
    pub x1: i64,
}

/// The flood core the magic wand and the Fill tool share (owner request
/// 2026-11-23: "the fill can be made with the same method as the magic
/// wand's selection"), rewritten 2026-11-23 from a per-pixel BFS to the
/// classic SPAN-SCANLINE fill (Wikipedia "Span filling", lodev's
/// `floodFillScanlineStack` — the same family imageproc and Krita ship).
/// What the rewrite buys (the benchmark logs in `benchmarks/` hold the
/// before/after numbers):
///
/// 1. one stack entry per horizontal RUN instead of one per pixel — the
///    row scan is a tight, cache-friendly loop;
/// 2. a comparator over raw `[u8; 4]` bytes against per-channel lo/hi
///    ranges precomputed once (the old one unpacked a `Color32` and did
///    four i16 subtractions per probe; the app path used to demultiply per
///    probe through `pick_color`);
/// 3. EVERY tested pixel is marked visited — matched or not — so a border
///    pixel is sampled exactly once instead of up to four times.
///
/// The 4-way semantics are unchanged: the claimed region is the same the
/// old BFS claimed (`selection/tests.rs` pins it against a naive reference
/// on random canvases). Runs may extend beyond the parent span's x range
/// on both sides — a wider child run must not be orphaned — which is what
/// keeps the scanline result identical to the per-pixel one.
///
/// `at` returns the pixel's COMPARATOR-SPACE bytes (`[r, g, b, a]`) or
/// `None` off the grid. For the app path that is
/// [`crate::tools::sample_bytes_of`] over the layer's premultiplied pixel
/// (the exact bytes the old `pick_color`-based comparator saw, opaque and
/// fully transparent pixels passing through without the demultiply math —
/// translucent ones keep the same rounding chain). `tolerance` comes from
/// the panel's percent slider through [`tolerance_from_percent`].
pub fn flood_spans(
    width: u32,
    height: u32,
    seed: (i64, i64),
    tolerance: u8,
    at: impl Fn(i64, i64) -> Option<[u8; 4]>,
) -> Vec<FloodSpan> {
    let Some(seed_bytes) = at(seed.0, seed.1) else {
        return Vec::new();
    };
    // The seed must sit ON the grid: the closure's bounds policy is the
    // caller's, the visited grid's indexing is ours.
    if seed.0 < 0 || seed.1 < 0 || seed.0 >= width as i64 || seed.1 >= height as i64 {
        return Vec::new();
    };
    // The comparator: per-channel |byte - seed byte| <= tolerance, the same
    // rule the old per-pixel comparator ran per probe, precomputed into
    // inclusive ranges (|px - b| <= t ⟺ max(0, b - t) <= px <= min(255, b + t)
    // for a u8 pixel). The alpha channel participates like the others —
    // a translucent seed only matches pixels of near-equal alpha.
    let mut lo = [0u8; 4];
    let mut hi = [0u8; 4];
    for ch in 0..4 {
        let b = i16::from(seed_bytes[ch]);
        let t = i16::from(tolerance);
        lo[ch] = (b - t).max(0) as u8;
        hi[ch] = (b + t).min(255) as u8;
    }
    let probe = FloodProbe { at: &at, lo, hi };
    let w = width as usize;
    let mut visited = vec![false; w * height as usize];
    let mut runs = Vec::new();
    let mut out = Vec::new();
    let mut stack = Vec::new();
    // The seed's own row run comes first (the classic scanline opens with
    // the full run around the seed, not the seed pixel alone).
    scan_row(&mut visited, w, seed.1, seed.0, seed.0, &probe, &mut runs);
    for (x0, x1) in runs.drain(..) {
        out.push(FloodSpan { y: seed.1, x0, x1 });
        stack.push((seed.1, x0, x1));
    }
    while let Some((y, x0, x1)) = stack.pop() {
        for ny in [y - 1, y + 1] {
            if ny < 0 || ny >= height as i64 {
                continue;
            }
            scan_row(&mut visited, w, ny, x0, x1, &probe, &mut runs);
            for (nx0, nx1) in runs.drain(..) {
                out.push(FloodSpan {
                    y: ny,
                    x0: nx0,
                    x1: nx1,
                });
                stack.push((ny, nx0, nx1));
            }
        }
    }
    out
}

/// The flood's sampler + comparator in one place: `at` fetches the
/// comparator-space bytes, `lo`/`hi` are the seed's per-channel tolerance
/// ranges. What [`scan_row`] walks.
struct FloodProbe<'a, F: Fn(i64, i64) -> Option<[u8; 4]>> {
    at: &'a F,
    lo: [u8; 4],
    hi: [u8; 4],
}

impl<F: Fn(i64, i64) -> Option<[u8; 4]>> FloodProbe<'_, F> {
    /// The per-channel range test — the same rule the old per-pixel
    /// comparator ran per probe, now against precomputed bounds.
    fn matches(&self, px: [u8; 4]) -> bool {
        px[0] >= self.lo[0]
            && px[0] <= self.hi[0]
            && px[1] >= self.lo[1]
            && px[1] <= self.hi[1]
            && px[2] >= self.lo[2]
            && px[2] <= self.hi[2]
            && px[3] >= self.lo[3]
            && px[3] <= self.hi[3]
    }
}

/// Scans row `y` over the x range `from..=to`, claiming every maximal run
/// of not-yet-visited matching pixels into `runs` as `(x0, x1)` pairs.
/// Claimed runs may extend beyond the range on both sides (a wider child
/// run must be claimed whole, or its far end would be orphaned). Every
/// tested pixel is marked visited BEFORE the match verdict is used, so
/// each pixel's color is sampled at most once no matter how many
/// expansions walk over it (the rejected borders included).
fn scan_row<F>(
    visited: &mut [bool],
    w: usize,
    y: i64,
    from: i64,
    to: i64,
    probe: &FloodProbe<'_, F>,
    runs: &mut Vec<(i64, i64)>,
) where
    F: Fn(i64, i64) -> Option<[u8; 4]>,
{
    runs.clear();
    let row = y as usize * w;
    let mut x = from;
    while x <= to {
        let idx = row + x as usize;
        if visited[idx] {
            x += 1;
            continue;
        }
        let Some(bytes) = (probe.at)(x, y) else {
            visited[idx] = true;
            x += 1;
            continue;
        };
        visited[idx] = true;
        if !probe.matches(bytes) {
            x += 1;
            continue;
        }
        // A match: extend the run left past `from` and right past `to`,
        // claiming and marking every pixel on the way.
        let mut x0 = x;
        while x0 > 0 {
            let nx = x0 - 1;
            let nidx = row + nx as usize;
            if visited[nidx] {
                break;
            }
            let Some(nb) = (probe.at)(nx, y) else {
                visited[nidx] = true;
                break;
            };
            visited[nidx] = true;
            if !probe.matches(nb) {
                break;
            }
            x0 = nx;
        }
        let mut x1 = x;
        while x1 + 1 < w as i64 {
            let nx = x1 + 1;
            let nidx = row + nx as usize;
            if visited[nidx] {
                break;
            }
            let Some(nb) = (probe.at)(nx, y) else {
                visited[nidx] = true;
                break;
            };
            visited[nidx] = true;
            if !probe.matches(nb) {
                break;
            }
            x1 = nx;
        }
        runs.push((x0, x1));
        x = x1 + 1;
    }
}

/// Flattens the spans into the sorted `(x, y)` pixel list — the contract
/// [`Region::Wand`] documents. The spans are sorted row-major first (the
/// stack emits them in expansion order), then a per-column count + prefix
/// sums place every pixel in lexicographic `(x, y)` order in one linear
/// pass — no comparison sort over the pixel list itself (the old code
/// sorted up to millions of tuples per click).
pub(crate) fn spans_to_sorted_pixels(width: u32, spans: &[FloodSpan]) -> Vec<(i64, i64)> {
    let mut sorted: Vec<&FloodSpan> = spans.iter().collect();
    sorted.sort_unstable_by_key(|s| (s.y, s.x0));
    let w = width as usize;
    let mut counts = vec![0usize; w];
    let mut total = 0usize;
    for s in &sorted {
        for x in s.x0..=s.x1 {
            counts[x as usize] += 1;
        }
        total += (s.x1 - s.x0 + 1) as usize;
    }
    let mut cursor = vec![0usize; w];
    let mut sum = 0usize;
    for x in 0..w {
        cursor[x] = sum;
        sum += counts[x];
    }
    let mut out = vec![(0i64, 0i64); total];
    for s in &sorted {
        for x in s.x0..=s.x1 {
            let xi = x as usize;
            out[cursor[xi]] = (x, s.y);
            cursor[xi] += 1;
        }
    }
    out
}

/// The pixel form of the flood: [`flood_spans`] flattened into the sorted
/// `(x, y)` list — the shape [`Region::Wand`] stores. The `sample` closure
/// returns the straight-alpha color of a pixel (or `None` outside the
/// grid), exactly the contract the pre-rewrite BFS documented; the
/// comparator space is the color's stored bytes.
pub fn flood_pixels(
    width: u32,
    height: u32,
    seed: (i64, i64),
    tolerance: u8,
    sample: impl Fn(i64, i64) -> Option<Color32>,
) -> Vec<(i64, i64)> {
    let spans = flood_spans(width, height, seed, tolerance, |x, y| {
        sample(x, y).map(|c| [c.r(), c.g(), c.b(), c.a()])
    });
    spans_to_sorted_pixels(width, &spans)
}
