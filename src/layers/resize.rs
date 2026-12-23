//! The resize pixel plumbing (owner request 2026-11-17): the generalized
//! crop/pad of the Canvas-mode geometry and the Image-mode resampling with
//! the per-layer proportional target size. Pure functions of a pixmap —
//! the orchestration (which layers, which nodes, which
//! [`ResizeInfo`](crate::history_tree::ResizeInfo)) lives in
//! [`super::LayerStack`] (`rescale_all_layers` / `fit_active_to_canvas` /
//! `crop_all`). Split from `layers.rs` as a child module (the same pattern
//! as [`super::snapshot`] and [`super::composite`], the 500-line file
//! guard); re-exported from [`super`], so every consumer keeps the stable
//! `layers::` paths.
//!
//! Coordinate convention of [`fit_copy_at`]: the destination pixel `(x, y)`
//! shows the source pixel `(x - ox, y - oy)`; a positive offset means the
//! content moves RIGHT/DOWN (padding on the left/top), a negative one means
//! it moves LEFT/UP (crop from the left/top). The zero-offset case (the
//! lazy fit's and the snapshot's top-left crop/pad) is
//! [`super::snapshot::fit_copy`].
//!
//! Resampling note: [`rescale`] filters the PREMULTIPLIED bytes. Linear
//! filtering commutes with premultiplication (every channel including alpha
//! is filtered with the same weights), so the result is the correct
//! straight-alpha downscale/upscale — filtering straight RGBA instead would
//! bleed color out of transparent pixels.

use tiny_skia::Pixmap;

use crate::history_tree::{ResizeAnchor, ResizeFilter};

/// Generalized top-left crop/pad: the destination pixel `(x, y)` shows the
/// source pixel `(x - ox, y - oy)` when that source pixel exists; the rest
/// stays transparent (premultiplied zero). The zero-offset case is
/// [`super::snapshot::fit_copy`]'s exact behavior.
pub(super) fn fit_copy_at(src: &Pixmap, width: u32, height: u32, ox: i64, oy: i64) -> Pixmap {
    if src.width() == width && src.height() == height && ox == 0 && oy == 0 {
        return src.clone();
    }
    let Some(mut out) = Pixmap::new(width, height) else {
        return src.clone();
    };
    let src_w = src.width() as i64;
    let src_h = src.height() as i64;
    let src_stride = src.width() as usize * 4;
    let dst_stride = width as usize * 4;
    let src_data = src.data();
    let dst = out.data_mut();
    for dst_y in 0..height as i64 {
        let src_y = dst_y - oy;
        if src_y < 0 || src_y >= src_h {
            continue; // the row stays transparent
        }
        // Destination columns that map into the source row: dx in
        // [ox, ox + src_w) intersected with [0, width).
        let dx_start = ox.max(0);
        let dx_end = (ox + src_w).min(width as i64);
        if dx_end <= dx_start {
            continue;
        }
        let src_start = (src_y as usize) * src_stride + (dx_start - ox) as usize * 4;
        let dst_start = (dst_y as usize) * dst_stride + dx_start as usize * 4;
        let count = (dx_end - dx_start) as usize * 4;
        dst[dst_start..dst_start + count].copy_from_slice(&src_data[src_start..src_start + count]);
    }
    out
}

/// Rescales a pixmap to `width × height` with the chosen
/// [`ResizeFilter`](crate::history_tree::ResizeFilter), premultiplied-correct
/// (see the module note). Same-size requests return a clone unchanged, so a
/// degenerate ×1.0 Image resize is bit-exact. `pub(crate)` + re-exported
/// from [`super`] (owner request 2026-12-23): the paste image's
/// Scale-to-fit answer in `app/clipboard.rs` resamples through the same
/// function — no copy of the resize math.
pub(crate) fn rescale(src: &Pixmap, filter: ResizeFilter, width: u32, height: u32) -> Pixmap {
    if (src.width() == width && src.height() == height) || width == 0 || height == 0 {
        return src.clone();
    }
    let Some(buffer) = image::RgbaImage::from_raw(src.width(), src.height(), src.data().to_vec())
    else {
        return src.clone(); // unreachable for a real pixmap; stay safe anyway
    };
    let resized = image::imageops::resize(&buffer, width, height, filter.image_filter());
    let mut out = match Pixmap::new(width, height) {
        Some(out) => out,
        None => return src.clone(),
    };
    out.data_mut().copy_from_slice(resized.as_raw());
    out
}

/// A layer's proportional target in an Image-mode resize: every layer scales
/// by the CANVAS factor (new canvas / old canvas), so the composite shrinks
/// and grows as one picture; a layer AT the canvas size lands exactly on
/// the target. Rounded with integer math (no float drift), minimum 1.
pub fn scaled_layer_size(
    layer_w: u32,
    layer_h: u32,
    old_canvas_w: u32,
    old_canvas_h: u32,
    new_canvas_w: u32,
    new_canvas_h: u32,
) -> (u32, u32) {
    let scale = |size: u32, old: u32, new: u32| -> u32 {
        if old == 0 {
            return size.max(1);
        }
        // round(size * new / old) without floats: (2*size*new + old) / (2*old)
        let scaled =
            ((u64::from(size) * 2 * u64::from(new)) + u64::from(old)) / (u64::from(old) * 2);
        scaled.max(1).min(u64::from(u32::MAX)) as u32
    };
    (
        scale(layer_w, old_canvas_w, new_canvas_w),
        scale(layer_h, old_canvas_h, new_canvas_h),
    )
}

/// One axis of [`scaled_layer_size`]'s rounding, applied to a SIGNED plane
/// coordinate: the plane scales symmetrically, so a negative coordinate
/// scales by the same rounded magnitude (round-half-up of |v|·new/old,
/// sign kept). Zero stays zero (a layer pinned at the plane origin stays
/// pinned).
fn scaled_axis(v: i64, old: u32, new: u32) -> i64 {
    if old == 0 || v == 0 {
        return v;
    }
    let magnitude =
        ((v.unsigned_abs() * 2 * u64::from(new)) + u64::from(old)) / (u64::from(old) * 2);
    let magnitude = magnitude.min(i64::MAX as u64) as i64;
    if v < 0 { -magnitude } else { magnitude }
}

/// The Image-mode placement scaling: the whole content plane scales by the
/// canvas factor, so the canvas ORIGIN moves with it — the scaled canvas
/// rect keeps showing the same (scaled) content. Per-axis rounding, the
/// same integer formula as [`scaled_layer_size`], symmetric for negatives.
pub fn scaled_origin(current: (i64, i64), from: (u32, u32), to: (u32, u32)) -> (i64, i64) {
    (
        scaled_axis(current.0, from.0, to.0),
        scaled_axis(current.1, from.1, to.1),
    )
}

/// The Canvas-mode ANCHOR's placement math (owner request 2026-12-16, the
/// restored 3×3 grid): the new canvas rect sits over the content plane so
/// that the CONTENT's point at the anchor keeps its canvas position — the
/// rect's plane top-left moves by the anchor's fraction of the size delta.
/// Top-left keeps the current origin; center halves the delta (integer
/// truncation toward zero); bottom-right takes it whole.
pub fn reanchored_origin(
    current: (i64, i64),
    from: (u32, u32),
    to: (u32, u32),
    anchor: ResizeAnchor,
) -> (i64, i64) {
    let (ax, ay) = anchor.axes();
    let dw = i64::from(from.0) - i64::from(to.0);
    let dh = i64::from(from.1) - i64::from(to.1);
    (
        current.0 + i64::from(ax) * dw / 2,
        current.1 + i64::from(ay) * dh / 2,
    )
}
