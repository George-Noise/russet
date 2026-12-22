use super::super::*;
use crate::history_tree::ActionKind;
use crate::tools::LineMode;
use eframe::egui::pos2;

/// The vertex-editing grab (owner request 2026-12-05): a press near an
/// existing piece grabs it instead of adding a point — HANDLES first
/// (they hang off the curve on thin guides), then the nearest ANCHOR,
/// nothing beyond the radius. The pure [`grab_at`] decides.
#[test]
fn a_press_grabs_the_nearest_handle_then_anchor_within_radius() {
    let anchors = [
        BezierAnchor::plain(pos2(10.0, 30.0)),
        BezierAnchor {
            pos: pos2(50.0, 30.0),
            handle_in: Some(pos2(30.0, 50.0)),
            handle_out: Some(pos2(60.0, 10.0)),
        },
    ];
    // Exactly on the second anchor: the VERTEX.
    assert_eq!(
        grab_at(&anchors, pos2(50.0, 30.0), 6.0),
        Some(Grab::Vertex(1))
    );
    // Near the outgoing handle (within the radius, closer than the
    // anchor): the HANDLE wins.
    assert_eq!(
        grab_at(&anchors, pos2(59.0, 11.0), 6.0),
        Some(Grab::HandleOut(1))
    );
    // Near the incoming handle.
    assert_eq!(
        grab_at(&anchors, pos2(31.0, 49.0), 6.0),
        Some(Grab::HandleIn(1))
    );
    // Outside every radius: nothing grabbed — the press adds a point.
    assert_eq!(grab_at(&anchors, pos2(25.0, 20.0), 6.0), None);
    // A plain anchor carries no handles: nothing to grab but the vertex.
    assert_eq!(
        grab_at(&anchors, pos2(11.0, 31.0), 6.0),
        Some(Grab::Vertex(0))
    );
}

/// The straight line's commit rides the CAP snapshot (owner request
/// 2026-12-05): both caps off draws the body only — nothing beyond the
/// endpoints.
#[test]
fn a_straight_commit_follows_the_cap_snapshot() {
    let mut app = App::new_headless();
    let head_before = app.layers.head();
    app.commit_drag(
        DragKind::Line,
        pos2(20.0, 20.0),
        pos2(80.0, 20.0),
        Some(Color32::BLACK),
        None,
        8.0,
        ShapeOutline::Center,
        false,
        LineCaps {
            start: false,
            end: false,
        },
        None,
    );
    assert_ne!(app.layers.head(), head_before, "the line records");
    // The active layer is TRANSPARENT (owner request 2026-12-22) — the
    // ALPHA channel carries the painted/unpainted probe (black ink paints
    // a=255, the untouched layer stays a=0).
    assert_eq!(
        app.layers
            .active()
            .pixmap()
            .pixel(22, 20)
            .expect("in bounds")
            .alpha(),
        255,
        "both caps off: the body starts at the endpoint..."
    );
    assert_eq!(
        app.layers
            .active()
            .pixmap()
            .pixel(14, 20)
            .expect("in bounds")
            .alpha(),
        0,
        "...and nothing lands beyond it (no round cap)"
    );
}

#[test]
fn a_line_commit_records_its_drawn_mode_on_the_history_node() {
    // Owner request 2026-12-06: the history tree row must say WHICH line
    // drew it — the node's payload carries the drawn mode and the row icon
    // reads it (the Line panel's mode-button mark).
    let mut app = App::new_headless();
    app.commit_drag(
        DragKind::Line,
        pos2(6.0, 20.0),
        pos2(34.0, 20.0),
        Some(Color32::BLACK),
        None,
        2.0,
        ShapeOutline::Center,
        false,
        LineCaps::default(),
        None,
    );
    let id = app.layers.head().expect("the drag recorded a node");
    assert_eq!(
        app.layers.node(id).expect("in tree").kind,
        ActionKind::Line(LineMode::Straight),
        "a straight drag's node says Straight"
    );

    // The multi-point lines commit through finish_polyline: the mode rides
    // the gesture state onto the node.
    for (mode, word) in [(LineMode::Curve, "curve"), (LineMode::Bezier, "bezier")] {
        let mut app = App::new_headless();
        app.preview = PreviewState::Polyline {
            points: vec![
                BezierAnchor {
                    pos: pos2(10.0, 20.0),
                    handle_in: None,
                    handle_out: None,
                },
                BezierAnchor {
                    pos: pos2(40.0, 20.0),
                    handle_in: None,
                    handle_out: None,
                },
            ],
            rubber: None,
            drag: None,
            color: Color32::BLACK,
            width: 2.0,
            mode,
            caps: LineCaps::default(),
            clip: None,
        };
        app.finish_polyline();
        let id = app.layers.head().expect("the polyline recorded a node");
        assert_eq!(
            app.layers.node(id).expect("in tree").kind,
            ActionKind::Line(mode),
            "a {word} polyline's node says {word}"
        );
    }
}
