// -----------------------------------------------------------------------
// The preview's opacity tint (owner request 2026-12-18): the in-flight
// Line/Shape ink draws with the ACTIVE layer's opacity — the composite's
// own display alpha (`layers::display_alpha`) scaled into a white
// premultiplied tint — so the release never changes the look. The pure
// alpha law is pinned in `layers/tests/composite.rs` against the
// composite itself; here the App wiring: WHICH layer's opacity the tint
// reads and the boundary values.
// -----------------------------------------------------------------------

use super::super::*;

#[test]
fn the_preview_tint_follows_the_active_layers_opacity() {
    let mut app = App::new_headless();

    assert_eq!(
        app.preview_tint(),
        Color32::WHITE,
        "opacity 100 keeps the byte-exact former WHITE tint"
    );

    app.layers.set_opacity(app.layers.active_layer(), 50);

    assert_eq!(
        app.preview_tint(),
        Color32::from_rgba_premultiplied(128, 128, 128, 128),
        "opacity 50 scales every premultiplied channel by the composite's display alpha"
    );

    app.layers.set_opacity(app.layers.active_layer(), 0);

    assert_eq!(
        app.preview_tint(),
        Color32::from_rgba_premultiplied(0, 0, 0, 0),
        "opacity 0 hides the pending paint like the composite hides the layer"
    );
}

#[test]
fn the_preview_tint_reads_the_active_layer_only() {
    let mut app = App::new_headless();
    app.layers.add_layer(app.canvas.width, app.canvas.height);

    // Dim a NON-active layer: the tint must stay WHITE — the pending
    // ink will commit to the active layer, whose opacity rules it.
    let other = (app.layers.active_layer() + 1) % app.layers.count();
    app.layers.set_opacity(other, 13);

    assert_eq!(
        app.preview_tint(),
        Color32::WHITE,
        "another layer's opacity never tints the active gesture's paint"
    );

    // Dim the ACTIVE one: the tint follows (the commit target is what
    // the preview must show the transparency of).
    app.layers.set_opacity(app.layers.active_layer(), 13);

    assert_eq!(
        app.preview_tint(),
        Color32::from_rgba_premultiplied(33, 33, 33, 33),
        "the active layer's opacity drives the tint"
    );
}
