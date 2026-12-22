// -----------------------------------------------------------------------
// The wet-display preview (owner bug report 2026-12-21, the F27
// payment): the pending Line/Shape ink integrates into the DISPLAY
// BUFFER exactly the way the commit will read — the active layer's
// pixels are substituted in the region composite with a wet view that
// already carries the ink. These pin the App wiring: the committed-byte
// parity (the owner's overlap bug), the erase-on-move, the mid-gesture
// active-layer restart and the empty-frame restore.
//
// The tests use SYNTHETIC opaque rasters (flat rect scratch pixmaps) so
// every assertion is byte-exact: an opaque stamp is a pure src-over
// copy, no AA rounding takes part. The rasterizers' own AA parity with
// the commit is the scratch architecture's existing contract (SPEC §3.5,
// "the scratch's intermediate quantization"). The display buffer is
// re-blended in full after every setup write (refresh_composite) — the
// per-rect hot paths only ever run on top of a coherent buffer, the way
// the frame flow guarantees it.
// -----------------------------------------------------------------------

use super::super::*;
use crate::tools::StrokeScratch;
use eframe::egui::Color32;

/// An opaque rect raster at the canvas position (x, y).
fn ink(x: u32, y: u32, w: u32, h: u32, color: Color32) -> StrokeScratch {
    let mut pm = tiny_skia::Pixmap::new(w, h).expect("test pixmap");
    pm.fill(tiny_skia::Color::from_rgba8(
        color.r(),
        color.g(),
        color.b(),
        color.a(),
    ));
    StrokeScratch { pm, x, y }
}

/// Stamps an opaque rect ONTO the active layer and re-blends the display
/// — the committed state a shape/line gesture produces.
fn commit_ink(app: &mut App, x: u32, y: u32, w: u32, h: u32, color: Color32) {
    let ink = ink(x, y, w, h, color);
    {
        let layer = app.layers.active_mut();
        crate::selection::stamp(
            layer.pixmap_mut(),
            &ink.pm,
            i64::from(ink.x),
            i64::from(ink.y),
        );
    }
    app.composite_dirty(x, y, w, h);
    app.sync_texture(x, y, w, h);
}

fn premultiplied(pixel: tiny_skia::PremultipliedColorU8) -> (u8, u8, u8, u8) {
    (pixel.red(), pixel.green(), pixel.blue(), pixel.alpha())
}

#[test]
fn the_wet_overlap_shows_the_committed_bytes_at_a_dimmed_layer() {
    let mut app = App::new_headless();
    app.layers.set_opacity(app.layers.active_layer(), 50);
    app.refresh_composite();
    // The committed first square: opaque RED.
    commit_ink(&mut app, 10, 10, 20, 20, Color32::RED);

    // The pending second square: opaque BLACK, overlapping the red one.
    let pending = ink(20, 20, 20, 20, Color32::BLACK);
    app.wet_show(&[], false, Some(&pending));

    // The overlap's interior: the committed look is black at the layer's
    // own display byte (128 = 50% of opaque), BLENDED OVER the white
    // Background beneath (the two-layer document of owner request
    // 2026-12-22: the active layer is transparent, so the dimmed ink
    // composites onto white — out = 0 + 255·(1−128/255) = 127, fully
    // opaque). The ink covers the red INSIDE the layer. The former tinted
    // overlay stacked the dimmed pending ink OVER the dimmed red: alpha
    // 192, red bleeding through — the owner's "the overlap reads more
    // opaque" report.
    let overlap = app.canvas.pixmap().pixel(25, 25).expect("in bounds");
    assert_eq!(
        premultiplied(overlap),
        (127, 127, 127, 255),
        "the overlap shows the committed bytes, never the double-blend"
    );

    // The pending ink's own interior (over empty layer): same byte.
    let solo = app.canvas.pixmap().pixel(35, 35).expect("in bounds");
    assert_eq!(premultiplied(solo), (127, 127, 127, 255));

    // The untouched red square keeps its committed bytes (dimmed over
    // white: r = 128 + 127 = 255, g = 127).
    let red = app.canvas.pixmap().pixel(12, 12).expect("in bounds");
    assert_eq!(premultiplied(red), (255, 127, 127, 255));
}

#[test]
fn the_wet_display_matches_the_commit_byte_for_byte() {
    let mut app = App::new_headless();
    app.layers.set_opacity(app.layers.active_layer(), 50);
    app.refresh_composite();
    commit_ink(&mut app, 10, 10, 20, 20, Color32::RED);

    // The pending preview of the second square.
    let pending = ink(20, 20, 20, 20, Color32::BLACK);
    app.wet_show(&[], false, Some(&pending));
    let wet_display = app.canvas.data().to_vec();

    // The display returns to the committed state, the commit lands, and
    // the two displays must agree BYTE FOR BYTE — the preview is the
    // commit's own output.
    app.wet_clear();
    commit_ink(&mut app, 20, 20, 20, 20, Color32::BLACK);
    let committed_display = app.canvas.data().to_vec();

    assert_eq!(
        wet_display, committed_display,
        "the wet preview shows exactly what the release produces"
    );
}

#[test]
fn a_moved_tail_erases_its_previous_display() {
    let mut app = App::new_headless();
    app.layers.set_opacity(app.layers.active_layer(), 50);
    app.refresh_composite();
    commit_ink(&mut app, 10, 10, 20, 20, Color32::RED);

    // The multi-calque split: one STABLE raster and a tail that MOVES.
    let stable = [ink(40, 40, 10, 10, Color32::BLACK)];
    let stable_refs: Vec<&StrokeScratch> = stable.iter().collect();
    let tail_a = ink(70, 70, 10, 10, Color32::BLACK);
    app.wet_show(&stable_refs, false, Some(&tail_a));
    let tail_b = ink(90, 90, 10, 10, Color32::BLACK);
    app.wet_show(&stable_refs, false, Some(&tail_b));

    // The old tail's rect is back to the committed bytes (the erase):
    // the empty active layer over the white Background — plain white at
    // full opacity.
    let gone = app.canvas.pixmap().pixel(74, 74).expect("in bounds");
    assert_eq!(
        premultiplied(gone),
        (255, 255, 255, 255),
        "the old tail's display is erased"
    );
    // The new tail and the stable piece show the ink (dimmed over white).
    let fresh = app.canvas.pixmap().pixel(94, 94).expect("in bounds");
    assert_eq!(premultiplied(fresh), (127, 127, 127, 255));
    let kept = app.canvas.pixmap().pixel(44, 44).expect("in bounds");
    assert_eq!(premultiplied(kept), (127, 127, 127, 255));
}

#[test]
fn the_wet_restart_follows_the_active_layer() {
    let mut app = App::new_headless();
    app.layers.set_opacity(app.layers.active_layer(), 50);
    app.refresh_composite();
    commit_ink(&mut app, 10, 10, 20, 20, Color32::RED); // red ink on layer 0

    // The pending preview rides layer 0.
    let pending = ink(30, 30, 20, 20, Color32::BLACK);
    app.wet_show(&[], false, Some(&pending));

    // A mid-gesture active-layer switch: the wet restarts against the
    // new layer (the old display restores, the ink now previews where
    // the release will commit it).
    app.layers.add_layer(app.canvas.width, app.canvas.height);
    let other = app.layers.active_layer();
    app.layers.set_active_layer(other);
    app.wet_show(&[], false, Some(&pending));

    // The new layer is empty and at full opacity: the pending ink
    // displays OPAQUE black over layer 0's red-committed pixels (which
    // the new layer's ink covers in the composite).
    let moved = app.canvas.pixmap().pixel(35, 35).expect("in bounds");
    assert_eq!(
        premultiplied(moved),
        (0, 0, 0, 255),
        "the restart previews the ink on the layer the release will commit to"
    );
    // The old layer's wet ink is gone from the display (only its
    // committed red square remains around the region — dimmed over
    // white).
    let restored = app.canvas.pixmap().pixel(12, 12).expect("in bounds");
    assert_eq!(premultiplied(restored), (255, 127, 127, 255));
}

#[test]
fn an_empty_frame_restores_the_display() {
    let mut app = App::new_headless();
    app.layers.set_opacity(app.layers.active_layer(), 50);
    app.refresh_composite();
    commit_ink(&mut app, 10, 10, 20, 20, Color32::RED);
    let plain = app.canvas.data().to_vec();

    let pending = ink(20, 20, 20, 20, Color32::BLACK);
    app.wet_show(&[], false, Some(&pending));
    assert_ne!(app.canvas.data().to_vec(), plain, "the ink is displayed");

    // The gesture dropped / degenerated: the display restores.
    app.wet_show(&[], false, None);
    assert_eq!(app.canvas.data().to_vec(), plain, "the wet leaves no trace");
}

#[test]
fn opacity_zero_hides_the_pending_ink_like_the_layer() {
    let mut app = App::new_headless();
    app.layers.set_opacity(app.layers.active_layer(), 0);
    app.refresh_composite();
    let plain = app.canvas.data().to_vec();

    let pending = ink(20, 20, 20, 20, Color32::BLACK);
    app.wet_show(&[], false, Some(&pending));

    assert_eq!(
        app.canvas.data().to_vec(),
        plain,
        "opacity 0 hides the layer and its pending paint alike"
    );
}
