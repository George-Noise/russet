//! The per-layer history tree (owner request 2026-11-13, evolution of the
//! 2026-11-12 visual mirror): the REAL history, one independent tree per
//! layer, shaped like the git-style DAG from the owner's design concept.
//! Every node carries a full PNG snapshot of its layer's canvas AFTER the
//! action (lossless fast-compressed PNG held in RAM, see
//! [`crate::layers::encode_snapshot`]) — "one canvas per node" without the
//! action-replay machinery, which arrives later. The pixel buffers and the
//! PNG helpers live in `layers.rs` (a [`LayerTree`] is owned by
//! [`crate::layers::Layer`]); this module is the DAG model. The window that
//! renders it lives in `app/tree_window.rs`.
//!
//! Behavior (owner's answers 2026-11-13):
//! - Every drawing gesture is a node: pencil, brush, eraser strokes and the
//!   Line/Shape/Text commits. The old 20-snapshot stack is gone.
//! - [`ActionKind::Start`] is each layer's permanent root node: clicking it
//!   restores the layer's initial canvas, and undo past the first stroke
//!   lands on it.
//! - A stroke made while the head is not at a tip forks the tree git-style:
//!   the node gets a second child, the old tail stays in the graph.
//! - Branches within one layer NEVER merge (owner request 2026-11-13:
//!   paint is not a text file — two timelines cannot converge), so every
//!   branch is a plain rail hanging off the head path and the renderer
//!   needs no join/convergence handling.
//! - `remove_last` (the windows' debug "-") refuses to remove the Start
//!   root; it reattaches the removed node's children to its parent. The
//!   reattached children keep their own snapshots, so nothing is lost.
//! - Redo follows the "last left branch" rule: the child the head was left
//!   from by the last undo, else the first-created child.
//!
//! The branch/lane LAYOUT (rows, rail spans, lane assignment) lives in the
//! child module [`layout`] and is re-exported here, so every consumer keeps
//! the stable `history_tree::` paths.

use std::collections::HashMap;

use eframe::egui::Color32;

use crate::tools::{LineMode, ShapeKind};

mod layout;

pub use layout::{BranchSpan, Row, TreeLayout};

use layout::layout_layer;

/// Identity of one action node. Ids come from ONE document-wide counter
/// (owned by [`crate::layers::LayerStack`]), so they stay unique across all
/// layers and a scroll anchor from any window can always be resolved
/// unambiguously.
pub type NodeId = u64;

/// Kind of the recorded action. One completed gesture = one node; the kind
/// is what the tree windows and the MCP dump display next to the dot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionKind {
    /// The layer's permanent root: its snapshot is the initial canvas.
    Start,
    Pencil,
    Brush,
    Eraser,
    /// Line-tool commits. The payload is the DRAWN MODE (owner request
    /// 2026-12-06): the tree row's icon reads it — the unbent segment for a
    /// Straight commit, the sharp zigzag for a Curve polyline, the smooth
    /// emblem for a Bezier — the same marks the Line panel's mode buttons
    /// draw, and the same distinction the Tool Log's "Line"/"Curve"/
    /// "Bezier" entries already carry.
    Line(LineMode),
    /// Rectangle / ellipse commits. The payload is the DRAWN kind (owner
    /// request 2026-12-03): the tree row's icon reads it — a square emblem
    /// for a rectangle commit, a circle one for an ellipse — the same
    /// distinction the Tool Log's "Rectangle"/"Ellipse" entries already
    /// carry.
    Shape(ShapeKind),
    /// Text commits.
    Text,
    /// A Resize commit (owner request 2026-11-17): the DIALOG's commits
    /// land in the CANVAS's own tree (one node carrying the full
    /// [`ResizeInfo`], owner request 2026-12-16) plus, in Image mode, one
    /// node PER LAYER for its rescale; the layers' LAZY FITS (the draw
    /// gate of the size model — a layer drawn on while smaller/larger than
    /// the canvas re-anchors its buffer onto the canvas rect first,
    /// visually neutral) record here in the LAYER's tree.
    Resize,
    /// A crop-to-selection commit (owner request 2026-11-20): one node PER
    /// LAYER (the same per-layer shape as a Canvas-mode resize — every
    /// layer crops to the SAME canvas-space rect, [`CropInfo`] carries
    /// where this layer's canvas came from and went).
    Crop,
    /// A cut-to-clipboard commit (owner request 2026-11-20): the selected
    /// pixels erased from the active layer.
    Cut,
    /// A delete-selection commit (owner request 2026-12-21): the cut's
    /// erase WITHOUT the clipboard — the selected pixels erased from the
    /// active layer, nothing saved anywhere.
    Delete,
    /// A paste-from-clipboard commit (owner request 2026-11-20): the
    /// clipboard stamped into the active layer.
    Paste,
    /// A move-selection commit (owner request 2026-11-20): the selected
    /// pixels lifted and stamped at the drag's integer offset.
    Move,
    /// The flood fill (owner request 2026-11-23): the Fill tool's one-click
    /// commit — the flooded color band painted on the active layer with one
    /// color, one node with the post-fill snapshot.
    Fill,
    /// A layer MERGE-DOWN commit (owner request 2026-12-28): the ACTIVE
    /// layer's contribution blended into the layer BELOW it — the joint
    /// premultiplied result exactly as the composite renders the pair
    /// (both opacities baked in, both visibilities respected) — recorded
    /// as ONE node in the LOWER layer's tree carrying the merged snapshot
    /// and the merged placement. The upper layer is NOT deleted: it moves
    /// whole (pixels + its own tree) to the Layers window's ARCHIVE
    /// ([`crate::layers::LayerStack`] `archive`), and restoring it is the
    /// archive's own path — no node ever lands here for the restore.
    Merge,
}

impl ActionKind {
    /// Lowercase word of the graph row and the MCP dump. The row itself
    /// stopped appending the node id (owner request 2026-11-21: "pencil 7"
    /// became "pencil", a pencil row drawing the tool's icon instead of
    /// the word); the resize/crop rows append their summary in the painter.
    pub fn label(self) -> &'static str {
        match self {
            ActionKind::Start => "start",
            ActionKind::Pencil => "pencil",
            ActionKind::Brush => "brush",
            ActionKind::Eraser => "eraser",
            ActionKind::Line(LineMode::Straight) => "line",
            ActionKind::Line(LineMode::Curve) => "curve",
            ActionKind::Line(LineMode::Bezier) => "bezier",
            ActionKind::Shape(_) => "shape",
            ActionKind::Text => "text",
            ActionKind::Resize => "resize",
            ActionKind::Crop => "crop",
            ActionKind::Cut => "cut",
            ActionKind::Delete => "delete",
            ActionKind::Paste => "paste",
            ActionKind::Move => "move",
            ActionKind::Fill => "fill",
            ActionKind::Merge => "merge",
        }
    }
}

/// The resampling filter of an Image-mode resize (owner request
/// 2026-11-17: "the neighboring-pixels method and others"). Backed by the already
/// pinned `image` crate's `imageops` filters — no new dependencies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizeFilter {
    /// One source pixel per target pixel — hard edges, no smoothing.
    Nearest,
    /// `imageops::Triangle` — smooth two-pixel window.
    Bilinear,
    /// `imageops::CatmullRom` — the Paint.NET default quality.
    Bicubic,
    /// `imageops::Lanczos3` — the sharpest of the four, slowest.
    Lanczos3,
}

impl ResizeFilter {
    /// Label for the action log, the tree row and the MCP dump.
    pub fn label(self) -> &'static str {
        match self {
            ResizeFilter::Nearest => "nearest neighbor",
            ResizeFilter::Bilinear => "bilinear",
            ResizeFilter::Bicubic => "bicubic",
            ResizeFilter::Lanczos3 => "Lanczos3",
        }
    }

    /// The `image`-crate filter that backs this choice (glue used by the
    /// layers' rescale path).
    pub(crate) fn image_filter(self) -> image::imageops::FilterType {
        match self {
            ResizeFilter::Nearest => image::imageops::FilterType::Nearest,
            ResizeFilter::Bilinear => image::imageops::FilterType::Triangle,
            ResizeFilter::Bicubic => image::imageops::FilterType::CatmullRom,
            ResizeFilter::Lanczos3 => image::imageops::FilterType::Lanczos3,
        }
    }
}

/// The two modes of the Resize dialog (owner request 2026-11-17; the
/// Canvas mode's MEANING since the size model's 2026-12-16 rework).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizeMode {
    /// The canvas size itself changes; the layers keep their own sizes
    /// (each sits at its plane position, and a mismatched layer fits
    /// lazily when it is next drawn on — owner request 2026-12-16).
    Canvas,
    /// Rescale every layer's content to the new size with a resampling
    /// filter (a layer at the canvas size lands exactly on the target).
    Image,
}

impl ResizeMode {
    /// Lowercase label for the action log, the tree row and the MCP dump.
    pub fn label(self) -> &'static str {
        match self {
            ResizeMode::Canvas => "canvas",
            ResizeMode::Image => "image",
        }
    }
}

/// The Paint.NET-style 3×3 anchor of a Canvas-mode resize (owner request
/// 2026-11-17; RESTORED 2026-12-16 by owner request — "сетка 3×3-якорей
/// очень даже нужна при resize, это базовый функционал любого уважающего
/// себя paint" — after the size model's same-day rework had dropped it).
/// It decides where the canvas rect sits over the layers' content plane:
/// the content's point AT the anchor keeps its canvas position, the rest
/// of the canvas grows/shrinks around it. The layers' PIXELS never move —
/// the anchor rides the canvas's own state (its tree nodes' `pos`), so a
/// canvas-node jump restores the placement without touching any layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizeAnchor {
    TopLeft,
    TopCenter,
    TopRight,
    MiddleLeft,
    Center,
    MiddleRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

impl ResizeAnchor {
    /// Full label for the action log and the dialog's cell hover texts.
    pub fn label(self) -> &'static str {
        match self {
            ResizeAnchor::TopLeft => "top-left",
            ResizeAnchor::TopCenter => "top-center",
            ResizeAnchor::TopRight => "top-right",
            ResizeAnchor::MiddleLeft => "middle-left",
            ResizeAnchor::Center => "center",
            ResizeAnchor::MiddleRight => "middle-right",
            ResizeAnchor::BottomLeft => "bottom-left",
            ResizeAnchor::BottomCenter => "bottom-center",
            ResizeAnchor::BottomRight => "bottom-right",
        }
    }

    /// Two-letter code of the tree-node row summary ("canvas
    /// 800×600→1000×800 (TL)").
    pub fn code(self) -> &'static str {
        match self {
            ResizeAnchor::TopLeft => "TL",
            ResizeAnchor::TopCenter => "TC",
            ResizeAnchor::TopRight => "TR",
            ResizeAnchor::MiddleLeft => "ML",
            ResizeAnchor::Center => "C",
            ResizeAnchor::MiddleRight => "MR",
            ResizeAnchor::BottomLeft => "BL",
            ResizeAnchor::BottomCenter => "BC",
            ResizeAnchor::BottomRight => "BR",
        }
    }

    /// The anchor's per-axis fraction as (0, 1, 2): edge / middle / edge.
    /// The placement math multiplies the size delta by `axis / 2` — 1 (the
    /// middle) halves it with integer truncation toward zero.
    pub fn axes(self) -> (u32, u32) {
        match self {
            ResizeAnchor::TopLeft => (0, 0),
            ResizeAnchor::TopCenter => (1, 0),
            ResizeAnchor::TopRight => (2, 0),
            ResizeAnchor::MiddleLeft => (0, 1),
            ResizeAnchor::Center => (1, 1),
            ResizeAnchor::MiddleRight => (2, 1),
            ResizeAnchor::BottomLeft => (0, 2),
            ResizeAnchor::BottomCenter => (1, 2),
            ResizeAnchor::BottomRight => (2, 2),
        }
    }
}

/// Everything the Resize dialog chose for ONE layer's node (owner request
/// 2026-11-17: "record into each layer's history-tree node all the
/// choices made in the resize window"): the mode, the
/// before/after sizes and the mode-specific parameter. The History Tree
/// row shows [`ResizeInfo::summary`], so jumping a layer back beyond a
/// resize node explains what that resize did to THIS layer. The CANVAS's
/// own tree (owner request 2026-12-16) reuses the same struct: its nodes
/// carry the canvas's before/after sizes and the dialog's mode/parameter
/// (the canvas's own crop — `anchor: None`, `filter: None` — carries no
/// detail beyond the sizes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResizeInfo {
    pub mode: ResizeMode,
    pub from_w: u32,
    pub from_h: u32,
    pub to_w: u32,
    pub to_h: u32,
    /// The Canvas-mode anchor choice (the 2026-12-16 restoration — owner
    /// request in chat). `None` on Image-mode nodes (an Image resize has
    /// no anchor — the whole picture scales), on the lazy-fit nodes and on
    /// the crop's canvas node (the crop's geometry lives in the crop
    /// nodes).
    pub anchor: Option<ResizeAnchor>,
    /// Image mode only. A Canvas-mode resize carries no filter: the
    /// layers' pixels are never resampled — the canvas rect repositions
    /// over the content plane and a mismatched layer fits lazily when
    /// drawn on.
    pub filter: Option<ResizeFilter>,
}

impl ResizeInfo {
    /// Compact one-line summary for the tree row ("canvas 800×600→1000×800 (C)",
    /// "image 800×600→1000×800 (bicubic)"). The anchor code is the
    /// Canvas-mode detail, the filter's label the Image-mode one.
    pub fn summary(&self) -> String {
        let detail = match (self.anchor, self.filter) {
            (Some(anchor), _) => anchor.code().to_string(),
            (None, Some(filter)) => filter.label().to_string(),
            (None, None) => String::new(),
        };
        let suffix = if detail.is_empty() {
            String::new()
        } else {
            format!(" ({detail})")
        };
        format!(
            "{} {}×{}→{}×{}{suffix}",
            self.mode.label(),
            self.from_w,
            self.from_h,
            self.to_w,
            self.to_h
        )
    }
}

/// The crop-to-selection geometry of ONE layer's node (owner request
/// 2026-11-20): the CANVAS-SPACE rect every layer cropped to (the
/// selection's pixel bounds) plus the layer's before/after sizes — jumping
/// a layer back beyond the crop explains what it did to THIS layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CropInfo {
    pub x: i64,
    pub y: i64,
    pub from_w: u32,
    pub from_h: u32,
    pub to_w: u32,
    pub to_h: u32,
}

impl CropInfo {
    /// Compact one-line summary for the tree row
    /// ("crop 800×600→300×200 @(100,50)").
    pub fn summary(&self) -> String {
        format!(
            "crop {}×{}→{}×{} @({},{})",
            self.from_w, self.from_h, self.to_w, self.to_h, self.x, self.y
        )
    }
}

/// One node of the history tree: what was done, with which color(s), and
/// the full PNG snapshot of the layer's canvas AFTER the action.
#[derive(Clone, Debug)]
pub struct TreeNode {
    pub id: NodeId,
    pub parent: Option<NodeId>,
    pub kind: ActionKind,
    /// The gesture's MAIN color: the stroke color of the single-color
    /// tools, the OUTLINE of a Shape commit (owner request 2026-11-16:
    /// a two-color gesture carries its second color in
    /// [`TreeNode::color2`]; the 2026-11-13 one-color-per-node rule
    /// narrowed to the single-color tools). Unused by Start.
    pub color: Color32,
    /// The SECOND color of a two-color gesture, `None` for single-color
    /// ones (owner request 2026-11-16: the History Tree row of a Shape
    /// commit that used BOTH the outline and the fill shows both — the
    /// row's color chip splits into outline|fill halves).
    pub color2: Option<Color32>,
    /// Lossless PNG of the layer's full canvas after this action, encoded
    /// with the fast settings of [`crate::layers::encode_snapshot`]. Node
    /// PNGs keep the layer's size AT COMMIT TIME — a resize commits its own
    /// node, and restoring an older node restores that node's NATIVE size
    /// (the layer just becomes smaller/larger than the canvas and the
    /// composite clips/pads it at the layer's plane position — the canvas
    /// size is the size pseudo-layer's own state, owner request
    /// 2026-12-16). The CANVAS tree's nodes carry a 1×1 placeholder here
    /// instead — the canvas has no pixels; its state rides in
    /// [`TreeNode::resize`], [`TreeNode::pos`] and
    /// [`crate::layers::CanvasState`].
    pub snapshot: Vec<u8>,
    /// The plane position the buffer's (0,0) occupied at commit time, in
    /// the document's content plane (2026-12-16, the anchor restoration).
    /// For a LAYER tree it is the layer's placement: a lazy fit moves the
    /// buffer onto the canvas rect (its top-left corner), everything else
    /// keeps the position it had. For the CANVAS's own tree it is the
    /// canvas rect's plane top-left — the ANCHOR's resolved state, so a
    /// node click restores size AND placement while recalculating no
    /// layer. (0,0) everywhere before the first anchored resize.
    pub pos: (i64, i64),
    /// The Resize-dialog choices, `Some` ONLY on [`ActionKind::Resize`]
    /// nodes (owner request 2026-11-17). Everything else carries `None`.
    pub resize: Option<ResizeInfo>,
    /// The crop-to-selection geometry, `Some` ONLY on [`ActionKind::Crop`]
    /// nodes (owner request 2026-11-20). Everything else carries `None`.
    pub crop: Option<CropInfo>,
}

/// What mutated a layer since the previous generation. The windows use it
/// to decide whether their scroll anchor needs re-pinning: only changes
/// that SHIFT earlier rows (removals, prepends) move an anchored row,
/// plain appends in the top-down order do not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// A node was appended (a completed gesture).
    Added,
    /// The head moved without changing the row set (undo/redo/jump).
    Moved,
    /// The head node was removed (debug button) — rows may shift.
    Removed,
    /// The tree was rebuilt from scratch (a fresh document/layer).
    Reset,
}

/// Result of [`LayerTree::remove_last`]: the removed node plus the
/// nearest surviving actions forward and backward from its position, so
/// every window can retarget a scroll anchor pinned to the removed node
/// (owner request 2026-11-12: jump to the nearest action FORWARD).
#[derive(Clone, Copy, Debug)]
pub struct Removal {
    pub target: NodeId,
    /// First child (the next action on the forward path), else the next
    /// later sibling, else the nearest later sibling of an ancestor.
    pub forward: Option<NodeId>,
    /// The removed node's parent (the previous action), if any.
    pub backward: Option<NodeId>,
}

/// One layer's history: the node DAG plus the head position. The pixel
/// buffer that the snapshots encode lives next to it in
/// [`crate::layers::Layer`].
pub struct LayerTree {
    nodes: Vec<TreeNode>,
    index: HashMap<NodeId, usize>,
    head: Option<NodeId>,
    /// The child the head was left from by the last undo (the "last left
    /// branch" rule of the design concept): a later redo prefers it.
    redo_hint: Option<NodeId>,
    generation: u64,
    last_change: Change,
}

impl LayerTree {
    /// A fresh tree with the permanent Start root carrying `root_snapshot`
    /// (the layer's initial canvas). Ids are allocated by the caller — the
    /// document-wide counter in [`crate::layers::LayerStack`].
    pub fn new(root_id: NodeId, root_snapshot: Vec<u8>) -> Self {
        Self::new_at(root_id, root_snapshot, (0, 0))
    }

    /// [`LayerTree::new`] plus the Start root's plane position. The
    /// duplicate-layer path uses it (owner request 2026-12-18): a
    /// duplicated layer's Start root holds the ORIGINAL's clone-point state
    /// — snapshot AND placement — so a Start-root click restores exactly
    /// what the clone was born with; every other tree starts at (0,0).
    pub fn new_at(root_id: NodeId, root_snapshot: Vec<u8>, root_pos: (i64, i64)) -> Self {
        Self {
            nodes: vec![TreeNode {
                id: root_id,
                parent: None,
                kind: ActionKind::Start,
                color: Color32::WHITE,
                color2: None,
                pos: root_pos,
                resize: None,
                crop: None,
                snapshot: root_snapshot,
            }],
            index: HashMap::from([(root_id, 0)]),
            head: Some(root_id),
            redo_hint: None,
            generation: 0,
            last_change: Change::Reset,
        }
    }

    /// The node the canvas state currently corresponds to (never None for
    /// a live tree — the Start root always exists).
    pub fn head(&self) -> Option<NodeId> {
        self.head
    }

    pub fn node(&self, id: NodeId) -> Option<&TreeNode> {
        self.index.get(&id).map(|&i| &self.nodes[i])
    }

    /// All nodes in creation order (the MCP server dumps them, tests
    /// assert on them).
    pub fn nodes(&self) -> &[TreeNode] {
        &self.nodes
    }

    /// Undo is possible while the head is not the Start root.
    pub fn can_undo(&self) -> bool {
        self.head.is_some_and(|id| {
            self.index
                .get(&id)
                .is_some_and(|&i| self.nodes[i].parent.is_some())
        })
    }

    /// Redo is possible while the head has a child to move to.
    pub fn can_redo(&self) -> bool {
        self.head
            .is_some_and(|head| self.nodes.iter().any(|node| node.parent == Some(head)))
    }

    /// The debug "-" button may remove the head while it is NOT the Start
    /// root (the root keeps the layer's initial canvas reachable).
    pub fn can_remove_last(&self) -> bool {
        self.head.is_some_and(|id| {
            self.index
                .get(&id)
                .is_some_and(|&i| self.nodes[i].parent.is_some())
        })
    }

    /// Mutation counter; windows compare it frame to frame to notice
    /// content changes.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn last_change(&self) -> Change {
        self.last_change
    }

    /// Graph layout of this layer (see [`TreeLayout`]).
    pub fn layout(&self) -> TreeLayout {
        layout_layer(&self.nodes, self.head, self.redo_hint)
    }

    /// One completed gesture = one node appended at the head, carrying the
    /// PNG of the post-action canvas. `color` is the gesture's main color,
    /// `color2` the second one of a two-color gesture (the Shape fill next
    /// to the outline — owner request 2026-11-16), `None` for the
    /// single-color tools. If the head already has a child (the user drew
    /// after an undo/jump), the new node becomes a second child — the fork
    /// is implicit in the data.
    pub fn record_action(
        &mut self,
        id: NodeId,
        kind: ActionKind,
        color: Color32,
        color2: Option<Color32>,
        snapshot: Vec<u8>,
        pos: (i64, i64),
    ) {
        let parent = self.head;
        self.nodes.push(TreeNode {
            id,
            parent,
            kind,
            color,
            color2,
            pos,
            resize: None,
            crop: None,
            snapshot,
        });
        self.index.insert(id, self.nodes.len() - 1);
        self.head = Some(id);
        self.redo_hint = None;
        self.generation += 1;
        self.last_change = Change::Added;
    }

    /// One Resize-dialog commit (owner request 2026-11-17): like
    /// [`LayerTree::record_action`], but the node is an
    /// [`ActionKind::Resize`] carrying the full [`ResizeInfo`]. No gesture
    /// color exists — the node stays colorless (the row paints no swatch,
    /// like the Start root). Appends at the head like every action.
    pub fn record_resize(
        &mut self,
        id: NodeId,
        info: ResizeInfo,
        snapshot: Vec<u8>,
        pos: (i64, i64),
    ) {
        let parent = self.head;
        self.nodes.push(TreeNode {
            id,
            parent,
            kind: ActionKind::Resize,
            color: Color32::WHITE,
            color2: None,
            pos,
            resize: Some(info),
            crop: None,
            snapshot,
        });
        self.index.insert(id, self.nodes.len() - 1);
        self.head = Some(id);
        self.redo_hint = None;
        self.generation += 1;
        self.last_change = Change::Added;
    }

    /// One crop-to-selection commit (owner request 2026-11-20): like
    /// [`LayerTree::record_resize`], but the node is an
    /// [`ActionKind::Crop`] carrying the [`CropInfo`] of the canvas-space
    /// rect every layer cropped to. No gesture color exists — the node
    /// stays colorless like the resize row. Appends at the head.
    pub fn record_crop(&mut self, id: NodeId, info: CropInfo, snapshot: Vec<u8>, pos: (i64, i64)) {
        let parent = self.head;
        self.nodes.push(TreeNode {
            id,
            parent,
            kind: ActionKind::Crop,
            color: Color32::WHITE,
            color2: None,
            pos,
            resize: None,
            crop: Some(info),
            snapshot,
        });
        self.index.insert(id, self.nodes.len() - 1);
        self.head = Some(id);
        self.redo_hint = None;
        self.generation += 1;
        self.last_change = Change::Added;
    }

    /// Undo: the head steps back to the parent and the child it left
    /// becomes the redo hint. No-op when the head is the Start root.
    pub fn undo(&mut self) -> bool {
        let parent = self
            .head
            .and_then(|id| self.index.get(&id).and_then(|&i| self.nodes[i].parent));
        match (self.head, parent) {
            (Some(head), Some(parent)) => {
                self.redo_hint = Some(head);
                self.head = Some(parent);
                self.generation += 1;
                self.last_change = Change::Moved;
                true
            }
            _ => false,
        }
    }

    /// Does the current head descend from `baseline` (is it, or a child of
    /// it, recursively)? The touch-gesture takeover's revert
    /// (`app/input.rs::touch_takeover`, owner bug report 2026-11-26) only
    /// steps the head back while this holds: nodes created since a
    /// baseline form a straight descendant line, so undoing reaches it —
    /// but a user UNDO made mid-touch-session moves the head to the
    /// baseline's PARENT (an ancestor), and a blind "undo until baseline"
    /// loop there would eat nodes that predate the touch.
    pub fn head_descends_from(&self, baseline: Option<NodeId>) -> bool {
        let Some(baseline) = baseline else {
            // "Descends from nothing" is never true — a real tree always
            // has a Start root, so a `None` baseline never occurs in
            // practice; answering `false` keeps the revert loop inert
            // instead of eating the whole tree.
            return false;
        };
        let mut head = self.head;
        while let Some(id) = head {
            if head == Some(baseline) {
                return true;
            }
            head = self.index.get(&id).and_then(|&i| self.nodes[i].parent);
        }
        false
    }

    /// Redo: prefer the branch the head was left from (the redo hint),
    /// else the first-created child. No-op without a child to move to.
    pub fn redo(&mut self) -> bool {
        let Some(head) = self.head else { return false };
        let children: Vec<NodeId> = self
            .nodes
            .iter()
            .filter(|node| node.parent == Some(head))
            .map(|node| node.id)
            .collect();
        let pick = self
            .redo_hint
            .filter(|hint| children.contains(hint))
            .or_else(|| children.first().copied());
        match pick {
            Some(picked) => {
                self.head = Some(picked);
                self.redo_hint = None;
                self.generation += 1;
                self.last_change = Change::Moved;
                true
            }
            None => false,
        }
    }

    /// Direct jump (the windows' node-dot click): the head moves to `id`
    /// and the redo hint resets — the click is explicit navigation, so the
    /// "last left branch" rule restarts from here.
    pub fn jump_to(&mut self, id: NodeId) -> bool {
        if self.head == Some(id) || !self.index.contains_key(&id) {
            return false;
        }
        self.head = Some(id);
        self.redo_hint = None;
        self.generation += 1;
        self.last_change = Change::Moved;
        true
    }

    /// DEBUG hook (owner request 2026-11-12): removes the LAST action (the
    /// head) so the windows' scroll fallback can be exercised. Refused on
    /// the Start root. The removed node's children are reattached to its
    /// parent and KEEP their snapshots (full snapshots stay valid); the
    /// returned [`Removal`] tells the windows where a pinned scroll anchor
    /// should jump.
    pub fn remove_last(&mut self) -> Option<Removal> {
        let head_id = self.head?;
        let idx = *self.index.get(&head_id)?;
        // Refused on the Start root: the parent edge IS the protection.
        let parent = self.nodes[idx].parent?;
        let forward = next_forward(&self.nodes, &self.index, head_id);
        let removal = Removal {
            target: head_id,
            forward,
            backward: Some(parent),
        };

        for node in &mut self.nodes {
            if node.parent == Some(head_id) {
                node.parent = Some(parent);
            }
        }
        self.nodes.remove(idx);
        self.index.clear();
        for (i, node) in self.nodes.iter().enumerate() {
            self.index.insert(node.id, i);
        }
        if self.redo_hint == Some(head_id) {
            self.redo_hint = None;
        }
        self.head = Some(parent);
        self.generation += 1;
        self.last_change = Change::Removed;
        Some(removal)
    }
}

/// Nearest action FORWARD from `from` — its first child, else the next later
/// sibling, else (walking up) the nearest later sibling of the nearest
/// ancestor. Creation order is the time order, so "later" is well defined.
fn next_forward(
    nodes: &[TreeNode],
    index: &HashMap<NodeId, usize>,
    from: NodeId,
) -> Option<NodeId> {
    // Forward along this node's own path: its first child.
    if let Some(child) = nodes.iter().find(|n| n.parent == Some(from)) {
        return Some(child.id);
    }
    // Otherwise climb: at each level take the next later sibling; a level
    // without one hands the search to the parent. Climbed ancestors are
    // never re-entered through their children.
    let mut current = from;
    loop {
        let idx = *index.get(&current)?;
        let parent = nodes[idx].parent?;
        let next_sibling = nodes
            .iter()
            .filter(|n| n.parent == Some(parent) && index.get(&n.id).is_some_and(|i| *i > idx))
            .map(|n| n.id)
            .next();
        if let Some(sibling) = next_sibling {
            return Some(sibling);
        }
        current = parent;
    }
}

#[cfg(test)]
mod tests;
