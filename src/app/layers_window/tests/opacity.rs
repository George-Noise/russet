//! The transparency slider (owner request 2026-12-18): the geometry law —
//! BELOW the name, the NAME FIELD's exact width — the value edit's
//! follow-through (the model takes the value, the composite re-blends,
//! the document turns dirty), the no-side-effect rule (a slider click
//! never selects or renames the row) and the hover tooltip.

use super::super::*;
use super::common::{button, layers_pass, stack_names};

use eframe::egui::{self, PointerButton, Pos2};

#[test]
fn the_slider_owns_the_bottom_band_at_the_name_fields_width() {
    let row = egui::Rect::from_min_size(Pos2::new(40.0, 300.0), egui::Vec2::new(226.0, ROW_HEIGHT));

    let slider = row_paint::opacity_slider_rect(row);

    assert_eq!(
        slider.top(),
        row.top() + NAME_BAND_H,
        "the slider starts BELOW the name band"
    );
    assert_eq!(
        slider.bottom(),
        row.bottom(),
        "the slider's band reaches the row's bottom"
    );
    assert_eq!(
        slider.width(),
        row_paint::name_column_width(row),
        "the slider is the NAME FIELD's width"
    );
    assert_eq!(
        slider.left(),
        row_paint::name_column_left(row.left()),
        "the slider shares the name column"
    );
    assert_eq!(
        NAME_BAND_H,
        ROW_HEIGHT / 2.0,
        "the name occupies the row's top half"
    );

    // The narrow-row floor: the name field (and the slider with it)
    // never drops below 60 pt.
    let narrow = egui::Rect::from_min_size(Pos2::new(0.0, 0.0), egui::Vec2::new(120.0, ROW_HEIGHT));
    assert_eq!(
        row_paint::opacity_slider_rect(narrow).width(),
        60.0,
        "the width floor holds for the slider too"
    );
}

#[test]
fn a_click_at_the_slider_rail_sets_the_layers_opacity() {
    let mut app = App::new_headless();
    app.add_layer(); // active = 2 (Layer 2); display: L2, L1, Background
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let slider = row_paint::opacity_slider_rect(app.layer_row_rects[1]);
    // The rail's left end: remap_clamp puts everything at/before the
    // handle's radius at the range start — value 0.
    let pos = Pos2::new(slider.left() + 1.0, slider.center().y);

    layers_pass(
        &ctx,
        vec![button(pos, PointerButton::Primary, true)],
        &mut app,
    );
    layers_pass(
        &ctx,
        vec![button(pos, PointerButton::Primary, false)],
        &mut app,
    );

    assert_eq!(
        app.layers.layer(1).expect("the layer exists").opacity(),
        0,
        "the click moved the clicked row's (Layer 1's) slider to 0"
    );
    assert_eq!(
        app.layers.layer(0).expect("the layer exists").opacity(),
        100,
        "the other layers' opacity is untouched"
    );
    assert_eq!(
        app.layers.layer(2).expect("the layer exists").opacity(),
        100,
        "the other layers' opacity is untouched"
    );
    assert!(app.dirty, "the document turned dirty with the composite");
}

#[test]
fn a_slider_click_stays_off_the_row_selection_and_rename() {
    let mut app = App::new_headless();
    app.add_layer(); // active = 2; display: L2 (active), L1, Background
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    // The BACKGROUND row's slider (stack 0 — NOT the active layer): if the
    // click selected the row, the active index would follow it.
    let slider = row_paint::opacity_slider_rect(app.layer_row_rects[2]);
    let pos = Pos2::new(slider.left() + 1.0, slider.center().y);

    layers_pass(
        &ctx,
        vec![button(pos, PointerButton::Primary, true)],
        &mut app,
    );
    layers_pass(
        &ctx,
        vec![button(pos, PointerButton::Primary, false)],
        &mut app,
    );
    layers_pass(
        &ctx,
        vec![button(pos, PointerButton::Primary, true)],
        &mut app,
    );
    layers_pass(
        &ctx,
        vec![button(pos, PointerButton::Primary, false)],
        &mut app,
    );

    assert_eq!(
        app.layers.active_layer(),
        2,
        "the slider click never selects the row (the eye's rule)"
    );
    assert_eq!(
        stack_names(&app),
        vec!["Background", "Layer 1", "Layer 2"],
        "no rename"
    );
    assert!(
        app.layer_rename.is_none(),
        "a slider click never starts the inline rename"
    );
}

#[test]
fn hovering_the_slider_shows_the_layer_opacity_tooltip() {
    let mut app = App::new_headless();
    let ctx = egui::Context::default();

    for _ in 0..3 {
        layers_pass(&ctx, vec![], &mut app);
    }
    let slider = row_paint::opacity_slider_rect(app.layer_row_rects[0]);
    // The hover lands, then the pointer rests: the tooltip fires after
    // the style's tooltip_delay once the pointer is still.
    let moved = egui::RawInput {
        events: vec![egui::Event::PointerMoved(slider.center())],
        time: Some(0.0),
        ..Default::default()
    };
    let mut output = ctx.run_pass(moved, |ctx| app.layers_window(ctx));
    output.textures_delta.clear();

    let mut texts = Vec::new();
    for t in [0.7, 1.4] {
        let resting = egui::RawInput {
            time: Some(t),
            ..Default::default()
        };
        output = ctx.run_pass(resting, |ctx| app.layers_window(ctx));
        output.textures_delta.clear();
        super::common::collect_texts(&output.shapes, &mut texts);
    }

    assert!(
        texts
            .iter()
            .any(|text| text.contains(OPACITY_SLIDER_TOOLTIP)),
        "the hover tooltip names the slider; painted texts: {texts:?}"
    );
}
