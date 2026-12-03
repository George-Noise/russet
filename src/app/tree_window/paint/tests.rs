//! The row-label helpers of the graph painter (owner request 2026-11-21):
//! every row drops the node id, and the icon rows swap their words for
//! pictures — the tools' emblems, and the shape rows the drawn kind's
//! square/circle preview (owner request 2026-12-03). Pure functions over
//! [`TreeNode`] — no UI.

use super::{RowIcon, row_icon, row_label, row_swatch};
use crate::history_tree::{ActionKind, CropInfo, ResizeAnchor, ResizeInfo, ResizeMode, TreeNode};
use crate::tools::{ShapeKind, Tool};
use eframe::egui::Color32;

/// A bare node of `kind`: no snapshot bytes (the helpers never touch them),
/// WHITE color (the Start root's convention), id 12 — its digits must not
/// leak into any label.
fn node(kind: ActionKind) -> TreeNode {
    TreeNode {
        id: 12,
        parent: None,
        kind,
        color: Color32::WHITE,
        color2: None,
        resize: None,
        crop: None,
        snapshot: Vec::new(),
    }
}

const ALL_KINDS: [ActionKind; 12] = [
    ActionKind::Start,
    ActionKind::Pencil,
    ActionKind::Brush,
    ActionKind::Eraser,
    ActionKind::Line,
    ActionKind::Shape(ShapeKind::Rectangle),
    ActionKind::Text,
    ActionKind::Resize,
    ActionKind::Crop,
    ActionKind::Cut,
    ActionKind::Paste,
    ActionKind::Move,
];

#[test]
fn row_labels_carry_no_node_id() {
    // Owner request 2026-11-21: the digit is gone from EVERY row — the
    // reading order is the id's context and the dot's hover carries the
    // node; a bare row prints ONLY the kind word.
    for kind in ALL_KINDS {
        let label = row_label(&node(kind));
        assert_eq!(label, kind.label(), "a bare {kind:?} row prints one word");
        assert!(
            !label.contains('1') && !label.contains('2'),
            "no digit of the node id 12 may survive in '{label}'"
        );
    }
}

#[test]
fn resize_and_crop_rows_keep_their_summary() {
    let mut resize = node(ActionKind::Resize);
    resize.resize = Some(ResizeInfo {
        mode: ResizeMode::Canvas,
        from_w: 800,
        from_h: 600,
        to_w: 1000,
        to_h: 800,
        anchor: Some(ResizeAnchor::TopLeft),
        filter: None,
    });
    assert_eq!(row_label(&resize), "resize canvas 800×600→1000×800 (TL)");

    let mut crop = node(ActionKind::Crop);
    crop.crop = Some(CropInfo {
        x: 100,
        y: 50,
        from_w: 800,
        from_h: 600,
        to_w: 300,
        to_h: 200,
    });
    assert_eq!(row_label(&crop), "crop 800×600→300×200 @(100,50)");
}

/// The kinds that draw an icon instead of the word: the owner's 2026-11-21
/// trio (pencil, brush, eraser) plus the 2026-12-03 five (fill, line,
/// text — their tools' emblems — and the shape rows, which draw the DRAWN
/// kind's preview).
const ICON_KINDS: [(ActionKind, RowIcon); 8] = [
    (ActionKind::Pencil, RowIcon::Tool(Tool::Pencil)),
    (ActionKind::Brush, RowIcon::Tool(Tool::Brush)),
    (ActionKind::Eraser, RowIcon::Tool(Tool::Eraser)),
    (ActionKind::Fill, RowIcon::Tool(Tool::Fill)),
    (ActionKind::Line, RowIcon::Tool(Tool::Line)),
    (ActionKind::Text, RowIcon::Tool(Tool::Text)),
    (
        ActionKind::Shape(ShapeKind::Rectangle),
        RowIcon::Shape(ShapeKind::Rectangle),
    ),
    (
        ActionKind::Shape(ShapeKind::Ellipse),
        RowIcon::Shape(ShapeKind::Ellipse),
    ),
];

#[test]
fn icon_rows_map_every_kind_to_its_picture() {
    // Owner request 2026-11-21: "for now we'll do it only for pencil", then
    // the same-day follow-up "like pencil, let's have brush and eraser in
    // the history tree too"; owner request 2026-12-03 adds the fill, the
    // line, the text and the two shape kinds — the square and the circle.
    for (kind, icon) in ICON_KINDS {
        assert_eq!(row_icon(&node(kind)), Some(icon), "{kind:?} draws {icon:?}");
    }
    for kind in ALL_KINDS {
        if ICON_KINDS.iter().any(|(known, _)| *known == kind) {
            continue;
        }
        assert_eq!(row_icon(&node(kind)), None, "{kind:?} stays a word row");
    }
}

#[test]
fn the_eraser_row_paints_no_swatch() {
    // Owner request 2026-11-21: "for some reason the eraser has a color in the
    // history tree — that must not be" — the eraser erases, it does not
    // paint. The Start root and the resize rows carry no color either
    // (the resize choices live in the label); the painting tools do.
    assert!(!row_swatch(&node(ActionKind::Eraser)));
    assert!(!row_swatch(&node(ActionKind::Start)));
    assert!(row_swatch(&node(ActionKind::Pencil)));
    assert!(row_swatch(&node(ActionKind::Brush)));
    assert!(row_swatch(&node(ActionKind::Text)));

    let mut resize = node(ActionKind::Resize);
    resize.resize = Some(ResizeInfo {
        mode: ResizeMode::Canvas,
        from_w: 800,
        from_h: 600,
        to_w: 1000,
        to_h: 800,
        anchor: None,
        filter: None,
    });
    assert!(!row_swatch(&resize));
}
