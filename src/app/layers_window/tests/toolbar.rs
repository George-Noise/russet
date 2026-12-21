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

#[test]
fn the_duplicate_toolbar_request_copies_the_active_layer_above_itself() {
    let mut app = App::new_headless();
    app.add_layer(); // active = 1 (Layer 2)

    // A state worth carrying: hidden, half-opaque, renamed.
    app.layers.rename_layer(1, "Sketch".to_string());
    app.layers.set_visible(1, false);
    app.layers.set_opacity(1, 42);

    app.apply_layer_request(LayerRequest {
        duplicate: Some(1),
        ..Default::default()
    });

    assert_eq!(app.layers.count(), 3);
    assert_eq!(
        app.layers.active_layer(),
        2,
        "the copy took the active slot"
    );
    assert_eq!(
        stack_names(&app),
        vec!["Layer 1", "Sketch", "Sketch copy"],
        "the copy landed directly above its original (stack order, bottom first)"
    );
    let copy = app.layers.layer(2).expect("copy exists");
    assert_eq!(copy.name(), "Sketch copy");
    assert!(!copy.visible(), "the display state is carried");
    assert_eq!(copy.opacity(), 42, "the display state is carried");
    // The clone's history is its OWN fresh Start root (no tree cloning).
    assert_eq!(app.layers.layer_nodes(2).map(|nodes| nodes.len()), Some(1));
    assert_eq!(
        app.layers.layer_head(2),
        app.layers.next_node_id().checked_sub(1),
        "the clone's root took the next document-wide id"
    );
    assert!(app.dirty, "the document grew a layer");
    let logged = app
        .action_log
        .items()
        .iter()
        .filter(|e| e.label == "Layer duplicated")
        .count();
    assert_eq!(logged, 1, "ONE Tool Log row for the duplication");

    // An out-of-range index is refused silently.
    app.apply_layer_request(LayerRequest {
        duplicate: Some(9),
        ..Default::default()
    });
    assert_eq!(app.layers.count(), 3);
}
