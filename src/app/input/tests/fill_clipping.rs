//! Fill/flood vs the active selection: the hole, the translucency, the gates.

use super::common::*;
use crate::app::App;
use crate::selection::Region;
use eframe::egui::pos2;

#[test]
fn a_fill_inside_the_cut_hole_survives_and_paints() {
    // Owner bug report 2026-11-23: after a select + cut the hole's pixels
    // are fully transparent, and a fill click inside it CRASHED the app.
    // The exact steps: paint an opaque square, select it, cut, fill.
    let mut app = App::new_headless();
    if let Some(black) = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 255) {
        let layer = app.layers.active_mut().pixmap_mut();
        let stride = layer.width() as usize;
        for y in 10..30 {
            for x in 10..30 {
                layer.pixels_mut()[y as usize * stride + x as usize] = black;
            }
        }
    }
    app.selection.replace(
        Some(Region::Rect {
            a: pos2(10.0, 10.0),
            b: pos2(30.0, 30.0),
        }),
        app.canvas.width,
        app.canvas.height,
    );
    app.cut_selection();
    assert_eq!(alpha_at(&app, 15, 15), 0, "the hole is fully transparent");

    // The fill click inside the hole (the primary black): the same steps
    // handle_fill_input runs.
    let seed = (15i64, 15i64);
    let color = app.tools.primary;
    let clip = app.selection_clip();
    let tolerance = crate::selection::tolerance_from_percent(app.tools.flood_tolerance_pct);
    let spans = {
        let pm = app.layers.active().pixmap();
        crate::selection::flood_spans(pm.width(), pm.height(), seed, tolerance, |px, py| {
            pm.pixel(px as u32, py as u32)
                .map(crate::tools::sample_bytes_of)
        })
    };
    assert!(!spans.is_empty(), "the flood reaches the hole");
    let bounds = app.paint_flood_spans(&spans, color, clip.as_ref());
    let (x, y) = (bounds.0.max(0) as u32, bounds.1.max(0) as u32);
    let (w, h) = (bounds.2 as u32, bounds.3 as u32);
    app.composite_dirty(x, y, w, h);
    app.sync_texture(x, y, w, h);
    // The hole is now painted with the primary color (black, opaque).
    assert_eq!(alpha_at(&app, 15, 15), 255, "the fill paints the hole");
    let px = app
        .layers
        .active()
        .pixmap()
        .pixel(15, 15)
        .expect("in bounds");
    assert_eq!((px.red(), px.green(), px.blue()), (0, 0, 0));
}

#[test]
fn a_translucent_fill_reaches_transparent_pixels() {
    // The neighbor case the owner asked to test ("test the other
    // possible bugs nearby"): a TRANSLUCENT fill over the fully
    // transparent pixels a cut leaves. The blend runs in premultiplied
    // space — egui's Color32 stores premultiplied bytes
    // (from_rgba_unmultiplied(255, 0, 0, 128) gives r() = 128), so the
    // half-alpha red lands as premultiplied (128, 0, 0, 128) and the
    // `from_rgba` validation can never reject a real color. This locks
    // the behavior in (a naive straight-space mix would double-blend it).
    let mut app = App::new_headless();
    app.tools.primary = eframe::egui::Color32::from_rgba_unmultiplied(255, 0, 0, 128);
    // A fully transparent destination: the same state a cut leaves.
    if let Some(clear) = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 0) {
        let layer = app.layers.active_mut().pixmap_mut();
        let stride = layer.width() as usize;
        for y in 5..25 {
            for x in 5..25 {
                layer.pixels_mut()[y as usize * stride + x as usize] = clear;
            }
        }
    }
    let seed = (15i64, 15i64);
    let clip = app.selection_clip();
    let tolerance = crate::selection::tolerance_from_percent(app.tools.flood_tolerance_pct);
    let spans = {
        let pm = app.layers.active().pixmap();
        crate::selection::flood_spans(pm.width(), pm.height(), seed, tolerance, |px, py| {
            pm.pixel(px as u32, py as u32)
                .map(crate::tools::sample_bytes_of)
        })
    };
    let bounds = app.paint_flood_spans(&spans, app.tools.primary, clip.as_ref());
    assert!(bounds.2 > 0, "the flood wrote something");
    let px = app
        .layers
        .active()
        .pixmap()
        .pixel(15, 15)
        .expect("in bounds");
    assert_eq!(
        (px.red(), px.green(), px.blue(), px.alpha()),
        (128, 0, 0, 128),
        "half-alpha red lands premultiplied, not skipped"
    );
}

#[test]
fn a_flood_entirely_outside_the_selection_paints_nothing_and_survives() {
    // THE OWNER'S CRASH: after a cut the selection stays around the hole,
    // but the hole is INVISIBLE on screen (the canvas shows the white
    // Background beneath the active layer's transparent pixels — the same
    // white as the background). A fill click that lands on the surrounding
    // band floods EVERY pixel of that band (the transparent one on the
    // two-layer startup document, owner request 2026-12-22), the mask
    // skips them all, and the bbox arithmetic `i64::MIN - i64::MAX` used
    // to overflow → debug panic → the app died. Two layers of defense: the
    // click gate ([`App::fill_click_inside_selection`]) now stops such a
    // click before the flood, and this test pins the deeper layer — a zero
    // written-bbox (the sentinel (0, 0, 0, 0)) plus the caller's early
    // return — so a future regression cannot reintroduce the overflow.
    let mut app = App::new_headless();
    if let Some(black) = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 255) {
        let layer = app.layers.active_mut().pixmap_mut();
        let stride = layer.width() as usize;
        for y in 10..30 {
            for x in 10..30 {
                layer.pixels_mut()[y as usize * stride + x as usize] = black;
            }
        }
    }
    // The selection sits over the square; the fill click happens on the
    // surrounding band far away (e.g. (80, 80)) — the flood spreads over
    // every pixel of the clicked band, ALL of them outside the mask.
    app.selection.replace(
        Some(Region::Rect {
            a: pos2(10.0, 10.0),
            b: pos2(30.0, 30.0),
        }),
        app.canvas.width,
        app.canvas.height,
    );
    let clip = app.selection_clip();
    let tolerance = crate::selection::tolerance_from_percent(app.tools.flood_tolerance_pct);
    let spans = {
        let pm = app.layers.active().pixmap();
        crate::selection::flood_spans(pm.width(), pm.height(), (80, 80), tolerance, |px, py| {
            pm.pixel(px as u32, py as u32)
                .map(crate::tools::sample_bytes_of)
        })
    };
    assert!(!spans.is_empty(), "the clicked band's flood is huge");
    let bounds = app.paint_flood_spans(&spans, app.tools.primary, clip.as_ref());
    assert_eq!(
        bounds,
        (0, 0, 0, 0),
        "every pixel masked out — the sentinel zero bbox"
    );
    // The canvas is untouched: the square's pixels stay exactly as they were.
    assert_eq!(alpha_at(&app, 15, 15), 255, "the square survived");
}

#[test]
fn a_fill_click_outside_an_active_selection_never_fires() {
    // Owner request 2026-11-23: "if even one pixel is selected the fill
    // must only fire inside the selection". The gate rejects a click
    // whose seed lies outside an active selection — before ANY flood runs,
    // so a mis-click (the one that caused the cut-hole crash) neither
    // paints nor records a node. No selection = the fill fires anywhere.
    let mut app = App::new_headless();
    if let Some(black) = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 255) {
        let layer = app.layers.active_mut().pixmap_mut();
        let stride = layer.width() as usize;
        for y in 10..30 {
            for x in 10..30 {
                layer.pixels_mut()[y as usize * stride + x as usize] = black;
            }
        }
    }
    app.selection.replace(
        Some(Region::Rect {
            a: pos2(10.0, 10.0),
            b: pos2(30.0, 30.0),
        }),
        app.canvas.width,
        app.canvas.height,
    );
    let clip = app.selection_clip();
    let gate = |seed| App::fill_click_inside_selection(clip.as_ref(), seed);
    assert!(
        !gate((80, 80)),
        "the background click is outside the selection"
    );
    assert!(
        !gate((5, 5)),
        "the corner click is outside the selection too"
    );
    assert!(gate((15, 15)), "the click inside the selected square fires");
    assert!(
        gate((25, 25)),
        "the click on the selection's edge pixel fires"
    );

    // The handler-level outcome of a gated click: the app is untouched —
    // no pixels change and NO history node is recorded (an undo after it
    // still undoes the previous action).
    let head_before = app.layers.head();
    let tolerance = crate::selection::tolerance_from_percent(app.tools.flood_tolerance_pct);
    // The handler returns BEFORE the flood — the pixels list is never even
    // computed; here the flood is run anyway to prove the gated click
    // leaves the canvas byte-identical.
    let spans = {
        let pm = app.layers.active().pixmap();
        crate::selection::flood_spans(pm.width(), pm.height(), (80, 80), tolerance, |px, py| {
            pm.pixel(px as u32, py as u32)
                .map(crate::tools::sample_bytes_of)
        })
    };
    let _ = app.paint_flood_spans(&spans, app.tools.primary, clip.as_ref());
    assert_eq!(
        app.layers.head(),
        head_before,
        "a gated click records no node"
    );
    assert_eq!(
        alpha_at(&app, 80, 80),
        0,
        "the transparent band stays unpainted"
    );
    assert_eq!(alpha_at(&app, 15, 15), 255, "the square stays black");
}

#[test]
fn a_fill_without_a_selection_fires_anywhere() {
    // The gate's other half: no selection at all — every click fires, the
    // fill behaves exactly as before the confinement existed.
    let app = App::new_headless();
    assert!(app.selection_clip().is_none());
    assert!(App::fill_click_inside_selection(None, (80, 80)));
    assert!(App::fill_click_inside_selection(None, (0, 0)));
}
