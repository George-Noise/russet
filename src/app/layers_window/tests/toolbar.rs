//! The bottom toolbar's requests act on the ACTIVE layer: + / × / ▲▼.

use super::super::*;
use super::common::stack_names;

#[test]
fn the_bottom_toolbar_requests_act_on_the_active_layer() {
    let mut app = App::new_headless();
    app.add_layer();
    app.add_layer(); // active = 2 (Layer 3, the display top)

    // ▲ on the top layer: already at the top — refused.
    app.apply_layer_request(LayerRequest {
        up: Some(2),
        ..Default::default()
    });
    assert_eq!(app.layers.active_layer(), 2);

    // ▼ moves it one slot down (later display = earlier in the composite).
    app.apply_layer_request(LayerRequest {
        down: Some(2),
        ..Default::default()
    });
    assert_eq!(
        app.layers.active_layer(),
        1,
        "the active index followed its layer"
    );
    assert_eq!(stack_names(&app), vec!["Layer 1", "Layer 3", "Layer 2"]);

    // × arms the SAME confirm dialog for the active layer.
    app.apply_layer_request(LayerRequest {
        delete: Some(1),
        ..Default::default()
    });
    assert_eq!(app.layer_delete_confirm, Some(1));

    // + adds a layer on top and makes it active.
    app.apply_layer_request(LayerRequest {
        add: true,
        ..Default::default()
    });
    assert_eq!(app.layers.count(), 4);
    assert_eq!(app.layers.active_layer(), 3);
}
