//! The canvas-size pseudo-row's selection's SECONDARY highlight (owner
//! request 2026-12-17: "давай сделаем его явно видимым что он всё ещё
//! доступен для рисования, но нужно сделать это другим цветом, каким
//! нибудь второстепенным цветом"): while the pseudo-row holds the
//! Layers window's selection, the paint-ACTIVE layer's row — the row the
//! user can still draw on — reads the SECONDARY still-drawable fill
//! ([`super::super::row_paint::drawable_row_fill`], the selection fill at
//! half alpha) instead of losing its highlight entirely; the pseudo-row
//! itself keeps the primary selection fill; a layer click hands the
//! primary back and the secondary disappears.

use super::super::row_paint::drawable_row_fill;
use super::super::*;
use super::common::{button, canvas_row_rect, count_rect_fills, layers_pass, layers_pass_output};

use eframe::egui::{self, Color32, PointerButton};

#[test]
fn the_drawable_fill_halves_the_selection_alpha() {
    // The pure helper: the RGB channels stay the theme's selection color,
    // the alpha halves — a secondary weight of the SAME hue family, no
    // hand-picked constant to carry through theme changes.
    let dark_selection = Color32::from_rgb(0, 92, 128);
    assert_eq!(
        drawable_row_fill(dark_selection),
        Color32::from_rgba_unmultiplied(0, 92, 128, 127),
        "the dark theme's opaque teal halves to a tinted strip"
    );
    let light_selection = Color32::from_rgb(144, 209, 255);
    assert_eq!(
        drawable_row_fill(light_selection),
        Color32::from_rgba_unmultiplied(144, 209, 255, 127),
        "the light theme's opaque blue halves the same way"
    );
}

#[test]
fn the_active_row_reads_the_secondary_fill_while_the_canvas_row_is_selected() {
    // The UI contract: the primary fill moves onto the pseudo-row, the
    // still-drawable active row keeps a highlight in the SECONDARY color,
    // and a layer click returns the primary fill and drops the secondary.
    let mut app = App::new_headless();
    app.add_layer(); // one active row + one plain row + the pinned row
    let ctx = egui::Context::default();
    // Advancing wall-clock time: the window's fade-in animation completes,
    // so the painted colors carry FULL opacity (see the selection test).
    for seconds in [0.0, 0.25, 0.5, 2.0] {
        let input = egui::RawInput {
            time: Some(seconds),
            ..Default::default()
        };
        let mut output = ctx.run_pass(input, |ctx| app.layers_window(ctx));
        output.textures_delta.clear();
    }
    let theme = ctx.theme();
    let selection_fill = ctx.style_of(theme).visuals.selection.bg_fill;
    let secondary = drawable_row_fill(selection_fill);
    let window_fill = ctx.style_of(theme).visuals.window_fill;
    assert_ne!(
        secondary, selection_fill,
        "the secondary fill is a DIFFERENT color than the primary"
    );
    assert_ne!(
        secondary, window_fill,
        "the secondary fill stays visible against the plain row background"
    );

    let active_row = app.layer_row_rects[0];
    // Before the click: the PRIMARY fill on the active row, no secondary
    // anywhere.
    let output = layers_pass_output(&ctx, vec![], &mut app);
    let primary = count_rect_fills(&output.shapes, selection_fill);
    assert_eq!(primary.len(), 1, "one primary fill: the active row");
    assert!(
        primary[0].intersects(active_row),
        "the primary fill sits on the active layer's row"
    );
    assert_eq!(
        count_rect_fills(&output.shapes, secondary).len(),
        0,
        "no secondary fill while the primary holds the row"
    );

    // The click moves the primary onto the pseudo-row; the active row
    // reads the SECONDARY still-drawable fill.
    let pseudo = canvas_row_rect(&ctx).expect("the pinned row painted");
    layers_pass(
        &ctx,
        vec![button(pseudo.center(), PointerButton::Primary, true)],
        &mut app,
    );
    layers_pass(
        &ctx,
        vec![button(pseudo.center(), PointerButton::Primary, false)],
        &mut app,
    );
    assert!(app.canvas_row_selected);
    let output = layers_pass_output(&ctx, vec![], &mut app);
    let primary = count_rect_fills(&output.shapes, selection_fill);
    assert_eq!(
        primary.len(),
        1,
        "still ONE primary fill — the pseudo-row's"
    );
    assert!(
        (primary[0].center() - pseudo.center()).length() < 1.0,
        "the primary fill now sits on the pseudo-row's strip"
    );
    let drawable = count_rect_fills(&output.shapes, secondary);
    assert_eq!(
        drawable.len(),
        1,
        "the secondary fill: the still-drawable active row"
    );
    assert!(
        drawable[0].intersects(active_row),
        "the secondary fill sits on the active layer's row"
    );
    assert!(
        !drawable[0].intersects(pseudo),
        "the pseudo-row never reads the secondary fill"
    );

    // A layer click hands the primary back; the secondary disappears.
    let plain_row = app.layer_row_rects[1].center();
    layers_pass(
        &ctx,
        vec![button(plain_row, PointerButton::Primary, true)],
        &mut app,
    );
    layers_pass(
        &ctx,
        vec![button(plain_row, PointerButton::Primary, false)],
        &mut app,
    );
    assert!(
        !app.canvas_row_selected,
        "the layer click cleared the pseudo-row's selection"
    );
    let output = layers_pass_output(&ctx, vec![], &mut app);
    let primary = count_rect_fills(&output.shapes, selection_fill);
    assert_eq!(primary.len(), 1, "the primary fill back on the layer row");
    assert!(
        primary[0].intersects(active_row),
        "the active row holds the primary fill again"
    );
    assert_eq!(
        count_rect_fills(&output.shapes, secondary).len(),
        0,
        "no secondary fill once the primary returned"
    );
}
