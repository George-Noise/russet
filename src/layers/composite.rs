//! The display composite of the layers: premultiplied src-over blending of
//! the visible layers (bottom first) into the display buffer, region-based
//! so strokes stay cheap. Split from `layers.rs` 2026-11-16 (pure code
//! motion, the 500-line file guard). Since owner request 2026-12-18 the
//! blend applies the layer's OPACITY ([`Layer::opacity`], the transparency
//! slider's 0..=100): the layer's premultiplied pixels are scaled by
//! opacity/100 (one rounding factor for all four channels — the
//! premultiplied invariant color ≤ alpha survives) before src-over; 100 is
//! the bit-exact identity (the shortcuts below stay untouched), 0 skips
//! the layer entirely.
//!
//! [`composite`] is re-exported from [`super`], so every consumer keeps the
//! stable `layers::composite` path (`app.rs` is the only caller — the full
//! `refresh_composite` and the per-stroke `composite_dirty` hot path).
//! [`composite_with_wet`] is the preview's WET-DISPLAY variant (2026-12-21,
//! F27): the pending gesture's ink is integrated into the DISPLAY BUFFER
//! by substituting the active layer's pixels with the wet pixmap (the
//! layer's content with the ink already composited over) — the committed
//! look at any layer opacity, exactly the bytes the release produces. The
//! layer state lives in the parent module, the snapshot codec in its
//! [`super::snapshot`] child.

use tiny_skia::Pixmap;

use super::Layer;

/// Blends the visible layers (bottom first) over the region `x, y, w, h`
/// of `dst` (the display buffer): clears the region, then premultiplied
/// src-over per layer. `origin` is the canvas rect's PLANE top-left
/// (2026-12-16, the anchor restoration): dst pixel `(px, py)` shows each
/// layer's pixel `(px + origin.0 − layer.pos.0, py + origin.1 −
/// layer.pos.1)` — a layer smaller than the canvas rect only contributes
/// its overlap, a larger (or displaced) one is clipped (mixed sizes and
/// placements are legal AND NORMAL since the 2026-12-16 size model — the
/// canvas size and placement are the size pseudo-layer's own state).
pub fn composite(
    layers: &[Layer],
    dst: &mut Pixmap,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    origin: (i64, i64),
) {
    composite_impl(layers, None, dst, x, y, w, h, origin);
}

/// [`composite`] with ONE layer's PIXELS substituted: the stack entry
/// `wet_index` blends `wet` instead of its own pixmap — same plane
/// position (`wet` is the CANVAS-rect-sized view of that layer's plane
/// content), same visibility and opacity. The preview's wet-display
/// variant: `wet` carries the active layer's content with the pending
/// gesture's ink composited over, so the region's output is EXACTLY the
/// bytes the commit produces — the ink merges into the layer (src-over
/// inside the layer) BEFORE the layer's opacity scales it, never after.
/// A `wet_index` beyond the stack blends no substitution (the wet is
/// gone — the plain composite runs).
#[allow(clippy::too_many_arguments)] // the composite's flat region spec + the wet substitution
pub fn composite_with_wet(
    layers: &[Layer],
    wet_index: usize,
    wet: &Pixmap,
    dst: &mut Pixmap,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    origin: (i64, i64),
) {
    composite_impl(layers, Some((wet_index, wet)), dst, x, y, w, h, origin);
}

/// The shared blend loop: clears the region, then premultiplied src-over
/// per visible layer; `wet` substitutes the given stack entry's pixels
/// (the wet pixmap is canvas-rect sized — its blend offset is (0, 0)).
#[allow(clippy::too_many_arguments)] // the composite's flat region spec + the wet substitution
fn composite_impl(
    layers: &[Layer],
    wet: Option<(usize, &Pixmap)>,
    dst: &mut Pixmap,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    origin: (i64, i64),
) {
    let dst_w = dst.width();
    let dst_h = dst.height();
    let x0 = x.min(dst_w);
    let y0 = y.min(dst_h);
    let x1 = x.saturating_add(w).min(dst_w);
    let y1 = y.saturating_add(h).min(dst_h);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    clear_region(dst, x0, y0, x1 - x0, y1 - y0);
    for (i, layer) in layers.iter().enumerate() {
        if !layer.visible() || layer.opacity() == 0 {
            continue;
        }
        if let Some((index, pixmap)) = wet
            && i == index
        {
            // The substituted layer: `pixmap` IS the canvas-rect-sized view
            // of its plane content — the blend offset is (0, 0).
            blend_pixmap_region(
                pixmap,
                layer.opacity(),
                dst,
                x0,
                y0,
                x1 - x0,
                y1 - y0,
                (0, 0),
            );
            continue;
        }
        // dst (px, py) shows layer pixel (px + dx, py + dy) with
        // (dx, dy) = origin − pos: the canvas rect's plane point minus
        // the buffer's own plane corner.
        let offset = (origin.0 - layer.pos().0, origin.1 - layer.pos().1);
        blend_pixmap_region(
            layer.pixmap(),
            layer.opacity(),
            dst,
            x0,
            y0,
            x1 - x0,
            y1 - y0,
            offset,
        );
    }
}

/// The MERGE-DOWN blend of the two layers a merge commit fuses (owner
/// request 2026-12-28): the joint premultiplied contribution EXACTLY as
/// the composite renders the pair over its slot — the lower layer's
/// premultiplied pixels scaled by ITS opacity, then the upper layer's
/// scaled by ITS opacity blended over (the same [`blend_pixmap_region`]
/// math, the same order the full composite uses). A HIDDEN layer
/// contributes nothing (like the composite's skip), opacity 0 likewise.
/// The result covers the UNION of the two buffers' plane rects — pixels
/// outside the canvas rect are kept (the composite clips them anyway),
/// so nothing a layer held is lost by the merge. `None` when the union
/// buffer cannot be allocated (an absurd plane span — the caller turns
/// it into a user-facing error, never a panic).
///
/// The merged LAYER then carries this buffer at opacity 100 (both
/// opacities are baked in): displaying it at 100 reproduces the pair's
/// joint contribution bit-exactly — src-over is associative, so every
/// layer ABOVE the pair blends over the same bytes it blended over
/// before (see `layers/tests/composite.rs` for the pin). Returns the
/// merged buffer AND the union rect's plane top-left — the merged layer's
/// new [`Layer::pos`] and the merge node's `pos`.
pub(crate) fn merged_pair(lower: &Layer, upper: &Layer) -> Option<(Pixmap, (i64, i64))> {
    // The union of the two buffers' plane rects.
    let (l_w, l_h) = (
        i64::from(lower.pixmap().width()),
        i64::from(lower.pixmap().height()),
    );
    let (u_w, u_h) = (
        i64::from(upper.pixmap().width()),
        i64::from(upper.pixmap().height()),
    );
    let corner = (lower.pos.0.min(upper.pos.0), lower.pos.1.min(upper.pos.1));
    let x1 = (lower.pos.0 + l_w).max(upper.pos.0 + u_w);
    let y1 = (lower.pos.1 + l_h).max(upper.pos.1 + u_h);
    let width = u32::try_from(x1 - corner.0).ok()?;
    let height = u32::try_from(y1 - corner.1).ok()?;
    if width == 0 || height == 0 {
        return None;
    }
    let mut merged = Pixmap::new(width, height)?;
    // The composite's order, bottom first: the lower layer's contribution,
    // then the upper one over it. A hidden layer is skipped exactly like
    // the composite skips it (its opacity is NOT baked — it contributed
    // nothing to the visible pair).
    if lower.visible() {
        blend_pixmap_region(
            lower.pixmap(),
            lower.opacity(),
            &mut merged,
            0,
            0,
            width,
            height,
            // The composite's offset convention: the merged buffer's pixel
            // (0, 0) IS the plane point `corner`, so dst (px, py) shows the
            // layer pixel (px + dx, py + dy) with dx = corner − pos.
            (corner.0 - lower.pos.0, corner.1 - lower.pos.1),
        );
    }
    if upper.visible() {
        blend_pixmap_region(
            upper.pixmap(),
            upper.opacity(),
            &mut merged,
            0,
            0,
            width,
            height,
            (corner.0 - upper.pos.0, corner.1 - upper.pos.1),
        );
    }
    Some((merged, corner))
}

/// Zeros the region's bytes (fully transparent).
fn clear_region(dst: &mut Pixmap, x: u32, y: u32, w: u32, h: u32) {
    let stride = dst.width() as usize * 4;
    let data = dst.data_mut();
    for row in 0..h as usize {
        let start = (y as usize + row) * stride + x as usize * 4;
        let end = start + w as usize * 4;
        data[start..end].fill(0);
    }
}

/// Scales ONE premultiplied byte by the layer's opacity (0..=100):
/// `(value · opacity + 50) / 100` — integer rounding, the SAME formula for
/// all four channels, so the premultiplied invariant color ≤ alpha
/// survives the scale (the formula is monotonic in the input). At opacity
/// 100 the result is the identity ((v·100 + 50) / 100 = v). Private: the
/// tests pin the law through [`composite`]'s output pixels.
fn scale_premultiplied(value: u8, opacity: u8) -> u32 {
    (u32::from(value) * u32::from(opacity) + 50) / 100
}

/// Premultiplied src-over of ONE source pixmap's region into `dst`: for
/// every channel `out = src + dst * (255 - src_alpha) / 255` (rounded).
/// With premultiplied data this is exact over-blending for all four
/// channels at once; the alpha-0 and alpha-255 shortcuts keep flat areas
/// bit-exact. The source's premultiplied pixels are first scaled by the
/// opacity (0..=100 — see [`scale_premultiplied`]); opacity 100 keeps the
/// exact former bytes (the identity — the alpha-255 copy shortcut holds),
/// any smaller opacity reaches the general path through the scaled alpha.
/// The source pixmap may be ANY size at ANY plane position (mixed sizes
/// and placements are legal since the 2026-12-16 size model): dst pixel
/// `(px, py)` reads the source pixel `(px + dx, py + dy)` — only the
/// overlap of the dst region with the source's shifted rect is read, rows
/// and columns outside it are skipped, never read.
#[allow(clippy::too_many_arguments)] // the region spec's flat form (the composite's own shape)
fn blend_pixmap_region(
    src_pixmap: &Pixmap,
    opacity: u8,
    dst: &mut Pixmap,
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    offset: (i64, i64),
) {
    let (dx, dy) = offset;
    let src_w = src_pixmap.width() as i64;
    let src_h = src_pixmap.height() as i64;
    // The region's dst rect is [x, x+w) × [y, y+h). Its overlap with the
    // layer's shifted rect: src columns [x+dx, x+w+dx) ∩ [0, src_w), and
    // the matching dst columns are sx − dx (never negative: sx ≥ x+dx).
    let sx0 = (i64::from(x) + dx).max(0);
    let sx1 = (i64::from(x) + i64::from(w) + dx).min(src_w);
    let sy0 = (i64::from(y) + dy).max(0);
    let sy1 = (i64::from(y) + i64::from(h) + dy).min(src_h);
    if sx1 <= sx0 || sy1 <= sy0 {
        return; // the layer does not even reach the region
    }
    let copy_width = (sx1 - sx0) as usize;
    let copy_height = (sy1 - sy0) as usize;
    let dst_x = (sx0 - dx) as usize;
    let dst_y = (sy0 - dy) as usize;
    let src_stride = src_pixmap.width() as usize * 4;
    let dst_stride = dst.width() as usize * 4;
    let src = src_pixmap.data();
    let dst_data = dst.data_mut();
    for row in 0..copy_height {
        let src_row = (sy0 as usize) + row;
        let dst_row = dst_y + row;
        let src_start = src_row * src_stride + (sx0 as usize) * 4;
        let dst_start = dst_row * dst_stride + dst_x * 4;
        for px in 0..copy_width {
            let s = src_start + px * 4;
            let d = dst_start + px * 4;
            let sa = scale_premultiplied(src[s + 3], opacity);
            if sa == 0 {
                continue;
            }
            if sa == 255 && opacity == 100 {
                // The opaque fast path holds ONLY at full opacity: a
                // scaled opaque pixel is never opaque again below 100
                // (255·99 + 50)/100 = 252 — the copy would leak the
                // unscaled color channels.
                dst_data[d..d + 4].copy_from_slice(&src[s..s + 4]);
            } else {
                let inv = 255 - sa;
                for k in 0..4 {
                    let sk = scale_premultiplied(src[s + k], opacity);
                    let kept = (dst_data[d + k] as u32 * inv + 127) / 255;
                    dst_data[d + k] = (sk as u8).saturating_add(kept as u8);
                }
            }
        }
    }
}
