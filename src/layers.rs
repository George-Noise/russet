//! Real layers (owner request 2026-11-13, paying functional debts F1+F4):
//! a [`LayerStack`] of pixel buffers, each with its own history tree
//! ([`LayerTree`] from [`crate::history_tree`]) whose nodes carry full PNG
//! snapshots. One canvas per node, held in RAM as lossless fast-compressed
//! PNG — the compromise between the raw-pixel prototype and the action
//! replay of the design concept (actions arrive later).
//!
//! What this module owns:
//! - [`Layer`]: name, visibility, the pixel buffer (`tiny_skia::Pixmap`,
//!   the layer's OWN size) and its tree.
//! - [`CanvasState`]: the canvas's OWN history — the size pseudo-layer's
//!   personal tree, whose nodes are ONLY resizes (owner request
//!   2026-12-16).
//! - [`LayerStack`]: the ordered stack (index 0 = bottom of the composite),
//!   the ACTIVE layer, the document-wide node-id counter, the canvas's
//!   size state and the layer management ops (add / remove / rename /
//!   visibility / reorder / resize) and the undo/redo/jump drivers for
//!   the active layer and the canvas.
//! - Child modules (split 2026-11-16, pure code motion — the 500-line
//!   file guard): [`snapshot`] (the lossless PNG snapshot codec —
//!   `encode_snapshot` / `decode_snapshot` — and the top-left crop/pad
//!   helper `fit_copy`), [`composite`] (premultiplied src-over blending
//!   of the visible layers into the display buffer, region-based so
//!   strokes stay cheap) and [`resize`] (the `image`-backed resampling
//!   filters and the per-layer proportional target size of an Image-mode
//!   rescale). All are re-exported or imported here, so every consumer
//!   keeps the stable `layers::` paths.
//!
//! SIZE MODEL (owner request 2026-12-16, the §3.6 Sizes law of 2026-11-17
//! REPEALED): the canvas size is STANDALONE document state — no layer owns
//! it. Every layer (the bottom one included) keeps its own pixmap size,
//! and the composite draws them at (0,0), clipped to the canvas (mixed
//! sizes are legal and NORMAL). The canvas lives its own life:
//! - A Canvas-mode Resize-dialog commit changes ONLY the canvas size and
//!   records ONE `resize` node in the CANVAS's own tree
//!   ([`CanvasState`]); the layers are NOT recalculated.
//! - An Image-mode commit rescales every layer proportionally (the
//!   per-layer `resize` nodes carry the filter) AND resizes the canvas
//!   (one node there too).
//! - A node click in a canvas tree window jumps the canvas size to that
//!   node's size and touches NO layer.
//! - The LAZY FIT (the owner's mechanism): when a layer whose size differs
//!   from the canvas is about to receive a drawing gesture, it is fitted
//!   FIRST — a top-left crop/pad ([`snapshot::fit_copy`]) that changes
//!   NOTHING visually (the composite already clipped/padded it at (0,0)),
//!   recorded as ONE `resize` node in THAT LAYER's tree — the gesture's
//!   own node lands on top of it ([`LayerStack::fit_active_to_canvas`]).
//!   Restoring an old node restores its NATIVE size — the canvas size is
//!   never touched by a layer restore.
//!
//! Neighbours: `canvas.rs` holds the display buffer the composite writes
//! into (its size mirrors the canvas size — the caller resizes both on
//! every canvas change); `app.rs` orchestrates gestures and texture sync;
//! the DAG model lives in `history_tree.rs`.

mod composite;
mod resize;
mod snapshot;

pub use composite::composite;
pub use snapshot::{decode_snapshot, encode_snapshot};

use resize::{fit_copy_at, rescale, scaled_layer_size};
use snapshot::{fit_copy, pixmap_of};

use eframe::egui::Color32;
use tiny_skia::Pixmap;

use crate::history_tree::{
    ActionKind, Change, CropInfo, LayerTree, NodeId, Removal, ResizeFilter, ResizeInfo, ResizeMode,
    TreeLayout, TreeNode,
};

/// One layer: a pixel buffer plus its own history. The pixmap keeps the
/// layer's OWN size — the canvas size is [`CanvasState`]'s business, and
/// the composite clips/pads at (0,0) (mixed sizes are legal). Node
/// snapshots carry their own size and restore as-is.
pub struct Layer {
    name: String,
    visible: bool,
    pixmap: Pixmap,
    tree: LayerTree,
}

impl Layer {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn visible(&self) -> bool {
        self.visible
    }

    pub fn pixmap(&self) -> &Pixmap {
        &self.pixmap
    }

    pub fn pixmap_mut(&mut self) -> &mut Pixmap {
        &mut self.pixmap
    }

    /// Replaces the buffer (the snapshot-restore path keeps the node's
    /// native size; the caller syncs the canvas when the BOTTOM layer
    /// changed size).
    pub fn set_pixmap(&mut self, pixmap: Pixmap) {
        self.pixmap = pixmap;
    }
}

/// The canvas's OWN history (owner request 2026-12-16): the size
/// pseudo-layer's personal tree, carrying ONLY resizes — the canvas cannot
/// be drawn on, so no other action kind ever lands here (a crop's
/// canvas-side size change records as a resize too: the canvas IS its
/// size). The tree reuses the layer DAG ([`LayerTree`]) wholesale — same
/// node model, same windows, same jump/undo machinery.
///
/// The node SNAPSHOT slot is a constant 1×1 transparent placeholder: a
/// layer tree's snapshot restores pixels, but the canvas's state IS its
/// size, and that rides in each resize node's [`ResizeInfo`] (`to_w` /
/// `to_h`) and in [`CanvasState::initial_size`] for the Start root — the
/// current canvas size is DERIVED from the head
/// ([`LayerStack::canvas_size`]), never stored twice.
pub struct CanvasState {
    /// The document's INITIAL canvas size — the Start root's state.
    initial_size: (u32, u32),
    tree: LayerTree,
}

impl CanvasState {
    fn new(initial_size: (u32, u32), root_id: NodeId) -> Self {
        Self {
            initial_size,
            tree: LayerTree::new(root_id, canvas_placeholder_snapshot()),
        }
    }
}

/// The snapshot the canvas tree's nodes carry: the DAG model requires one
/// per node, but the canvas has no pixels of its own (see
/// [`CanvasState`]). A 1×1 transparent PNG — a few dozen bytes.
fn canvas_placeholder_snapshot() -> Vec<u8> {
    let mut pixmap = Pixmap::new(1, 1).unwrap_or_else(|| unreachable!("1x1 pixmap"));
    pixmap.fill(tiny_skia::Color::TRANSPARENT);
    encode_snapshot(&pixmap)
}

/// The document's layer stack with one GLOBAL active layer: the history
/// windows show the active layer's tree and every gesture lands on it.
pub struct LayerStack {
    /// The canvas's own size state — the size pseudo-layer's history
    /// ([`CanvasState`]). New/Open rebuild it with the document.
    canvas: CanvasState,
    layers: Vec<Layer>,
    active: usize,
    /// Document-wide node-id counter; the Start roots take ids first.
    next_node_id: NodeId,
    /// Names new layers "Layer N" without reusing numbers after renames.
    next_layer_number: usize,
}

impl LayerStack {
    /// A new document: ONE layer ("Layer 1") filled WHITE, whose Start root
    /// holds that white canvas. The initial layer is white AGAIN as of the
    /// owner request 2026-11-13 — it restores the §3.8 white New canvas
    /// that the layers rewrite had turned transparent; every layer ADDED
    /// later is fully transparent (see [`LayerStack::add_layer`]). The
    /// canvas's own history starts at the SAME size (the document's
    /// initial size — the Start root's state).
    pub fn new(width: u32, height: u32) -> Self {
        let mut pixmap = pixmap_of(width, height);
        // Opaque white premultiplies to itself, so the fill is bit-exact.
        pixmap.fill(tiny_skia::Color::WHITE);
        Self::with_root(pixmap)
    }

    /// A single layer from a ready buffer (Open Image): the loaded picture
    /// becomes the layer's canvas AND its Start snapshot; the canvas's own
    /// history starts at the loaded picture's size.
    pub fn with_root(pixmap: Pixmap) -> Self {
        let snapshot = encode_snapshot(&pixmap);
        let tree = LayerTree::new(1, snapshot);
        Self {
            canvas: CanvasState::new((pixmap.width(), pixmap.height()), 2),
            layers: vec![Layer {
                name: "Layer 1".to_string(),
                visible: true,
                pixmap,
                tree,
            }],
            active: 0,
            next_node_id: 3,
            next_layer_number: 2,
        }
    }

    pub fn count(&self) -> usize {
        self.layers.len()
    }

    pub fn layer(&self, index: usize) -> Option<&Layer> {
        self.layers.get(index)
    }

    /// The whole stack, bottom first — the composite input.
    pub fn stack(&self) -> &[Layer] {
        &self.layers
    }

    pub fn active_layer(&self) -> usize {
        self.active
    }

    /// Clamps out-of-range indices instead of panicking — the switcher
    /// only ever passes valid ones.
    pub fn set_active_layer(&mut self, layer: usize) {
        self.active = layer.min(self.layers.len().saturating_sub(1));
    }

    /// The active layer (tests exercise it frame-free; the app goes
    /// through `active_mut` and the passthroughs).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn active(&self) -> &Layer {
        &self.layers[self.active]
    }

    pub fn active_mut(&mut self) -> &mut Layer {
        &mut self.layers[self.active]
    }

    /// Split borrow of the active layer's buffer and tree (the MCP stroke
    /// helper needs both at once).
    #[cfg_attr(not(feature = "mcp"), allow(dead_code))]
    pub fn active_parts(&mut self) -> (&mut Pixmap, &mut LayerTree) {
        let layer = &mut self.layers[self.active];
        (&mut layer.pixmap, &mut layer.tree)
    }

    pub fn active_layer_name(&self) -> &str {
        self.layers[self.active].name()
    }

    // ---- active-layer history passthroughs (the windows' view) ----

    pub fn head(&self) -> Option<NodeId> {
        self.layers[self.active].tree.head()
    }

    pub fn node(&self, id: NodeId) -> Option<&TreeNode> {
        self.layers[self.active].tree.node(id)
    }

    pub fn generation(&self) -> u64 {
        self.layers[self.active].tree.generation()
    }

    pub fn last_change(&self) -> Change {
        self.layers[self.active].tree.last_change()
    }

    pub fn layout(&self) -> TreeLayout {
        self.layers[self.active].tree.layout()
    }

    pub fn can_undo(&self) -> bool {
        self.layers[self.active].tree.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.layers[self.active].tree.can_redo()
    }

    pub fn can_remove_last(&self) -> bool {
        self.layers[self.active].tree.can_remove_last()
    }

    /// Undo on the ACTIVE layer: the head steps to the parent. The caller
    /// restores the pixels from the new head's snapshot.
    pub fn undo(&mut self) -> bool {
        self.layers[self.active].tree.undo()
    }

    /// Does the ACTIVE layer's head descend from `baseline`? See
    /// [`crate::history_tree::LayerTree::head_descends_from`] — the
    /// touch-gesture takeover's revert guard (owner bug report
    /// 2026-11-26).
    pub fn head_descends_from(&self, baseline: Option<NodeId>) -> bool {
        self.layers[self.active].tree.head_descends_from(baseline)
    }

    /// Redo on the ACTIVE layer (the "last left branch" rule). The caller
    /// restores the pixels from the new head's snapshot.
    pub fn redo(&mut self) -> bool {
        self.layers[self.active].tree.redo()
    }

    /// Direct head jump (the tree windows' node-dot click). No-op when the
    /// id is unknown or already the head.
    pub fn jump_to(&mut self, id: NodeId) -> bool {
        self.layers[self.active].tree.jump_to(id)
    }

    /// Debug removal of the active layer's head (refused at Start). The
    /// caller restores the pixels from the parent snapshot.
    pub fn remove_last(&mut self) -> Option<Removal> {
        self.layers[self.active].tree.remove_last()
    }

    /// Records one completed gesture on the ACTIVE layer: encodes the
    /// layer's post-action buffer as its PNG snapshot and appends the node
    /// at the head. `color` is the gesture's main color, `color2` the
    /// second one of a two-color gesture (a Shape commit with both the
    /// outline and the fill — owner request 2026-11-16). Returns the new
    /// node id.
    pub fn record_action(
        &mut self,
        kind: ActionKind,
        color: Color32,
        color2: Option<Color32>,
    ) -> Result<NodeId, String> {
        let snapshot = encode_snapshot(&self.layers[self.active].pixmap);
        let id = self.next_node_id;
        self.next_node_id += 1;
        self.layers[self.active]
            .tree
            .record_action(id, kind, color, color2, snapshot);
        Ok(id)
    }

    // ---- document-wide node ids (the MCP frame-free stroke path) ----

    /// The id the next recorded node will take.
    #[cfg_attr(not(feature = "mcp"), allow(dead_code))]
    pub fn next_node_id(&self) -> NodeId {
        self.next_node_id
    }

    /// Consumes one id after a caller recorded a node itself
    /// (`apply_stroke` in the MCP tools).
    #[cfg_attr(not(feature = "mcp"), allow(dead_code))]
    pub fn advance_next_node_id(&mut self) {
        self.next_node_id += 1;
    }

    // ---- per-layer read-only views (the MCP dump) ----

    #[cfg_attr(not(feature = "mcp"), allow(dead_code))]
    pub fn layer_nodes(&self, layer: usize) -> Option<&[TreeNode]> {
        self.layers.get(layer).map(|layer| layer.tree.nodes())
    }

    #[cfg_attr(not(feature = "mcp"), allow(dead_code))]
    pub fn layer_head(&self, layer: usize) -> Option<NodeId> {
        self.layers.get(layer).and_then(|layer| layer.tree.head())
    }

    #[cfg_attr(not(feature = "mcp"), allow(dead_code))]
    pub fn layer_layout(&self, layer: usize) -> Option<TreeLayout> {
        self.layers.get(layer).map(|layer| layer.tree.layout())
    }

    // ---- layer management ----

    /// Appends a transparent layer on top, names it "Layer N" and makes it
    /// active. Returns the new active index.
    pub fn add_layer(&mut self, width: u32, height: u32) -> usize {
        let pixmap = pixmap_of(width, height);
        let snapshot = encode_snapshot(&pixmap);
        let name = format!("Layer {}", self.next_layer_number);
        self.next_layer_number += 1;
        let tree = LayerTree::new(self.next_node_id, snapshot);
        self.next_node_id += 1;
        self.layers.push(Layer {
            name,
            visible: true,
            pixmap,
            tree,
        });
        self.active = self.layers.len() - 1;
        self.active
    }

    /// Removes a layer with its whole history. The LAST layer is refused
    /// (a document keeps at least one). The active index follows: below
    /// the removed one it shifts up, on it it clamps.
    pub fn remove_layer(&mut self, index: usize) -> bool {
        if self.layers.len() <= 1 || index >= self.layers.len() {
            return false;
        }
        self.layers.remove(index);
        if self.active >= self.layers.len() {
            self.active = self.layers.len() - 1;
        } else if self.active > index {
            self.active -= 1;
        }
        true
    }

    pub fn rename_layer(&mut self, index: usize, name: String) {
        if let Some(layer) = self.layers.get_mut(index) {
            layer.name = name;
        }
    }

    pub fn set_visible(&mut self, index: usize, visible: bool) {
        if let Some(layer) = self.layers.get_mut(index) {
            layer.visible = visible;
        }
    }

    /// Moves a layer `delta` positions (display "up" = +1 = later in the
    /// composite). The active index follows its layer.
    pub fn move_layer(&mut self, index: usize, delta: isize) {
        if delta == 0 || index >= self.layers.len() {
            return;
        }
        let target = index as isize + delta;
        if target < 0 || target >= self.layers.len() as isize {
            return;
        }
        let target = target as usize;
        self.layers.swap(index, target);
        if self.active == index {
            self.active = target;
        } else if self.active == target {
            self.active = index;
        }
    }

    // ---- resize (the size model, owner request 2026-12-16) ----

    /// The CURRENT canvas size — derived from the canvas tree's head: a
    /// resize node's `to` sizes, or the document's initial size at the
    /// Start root ([`CanvasState`]). The canvas lives in its history; this
    /// is the single read.
    pub fn canvas_size(&self) -> (u32, u32) {
        match self.canvas.tree.head() {
            Some(head) => self
                .canvas
                .tree
                .node(head)
                .and_then(|node| node.resize)
                .map(|info| (info.to_w, info.to_h))
                .unwrap_or(self.canvas.initial_size),
            None => self.canvas.initial_size,
        }
    }

    /// The document's INITIAL canvas size (the canvas tree's Start root).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn canvas_initial_size(&self) -> (u32, u32) {
        self.canvas.initial_size
    }

    // ---- the canvas tree's window-facing views ----

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn canvas_head(&self) -> Option<NodeId> {
        self.canvas.tree.head()
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn canvas_node(&self, id: NodeId) -> Option<&TreeNode> {
        self.canvas.tree.node(id)
    }

    pub fn canvas_generation(&self) -> u64 {
        self.canvas.tree.generation()
    }

    pub fn canvas_last_change(&self) -> Change {
        self.canvas.tree.last_change()
    }

    pub fn canvas_layout(&self) -> TreeLayout {
        self.canvas.tree.layout()
    }

    pub fn canvas_can_remove_last(&self) -> bool {
        self.canvas.tree.can_remove_last()
    }

    /// Debug removal of the canvas tree's head node (refused at Start).
    /// The caller follows the canvas size to the new head.
    pub fn canvas_remove_last(&mut self) -> Option<Removal> {
        self.canvas.tree.remove_last()
    }

    /// Node-dot click in a canvas tree window: the head moves to the
    /// clicked node and the canvas size follows IT — the layers are NEVER
    /// recalculated (owner request 2026-12-16: a node click recalculates
    /// no other canvas). Returns the size the head now carries, `None`
    /// when the id is unknown or already the head.
    pub fn canvas_jump_to(&mut self, id: NodeId) -> Option<(u32, u32)> {
        if self.canvas.tree.jump_to(id) {
            Some(self.canvas_size())
        } else {
            None
        }
    }

    /// Records ONE `resize` node in the CANVAS's own history: the canvas's
    /// before/after sizes plus the operation's mode/filter. `to` is the
    /// new size; the from sizes are read HERE (the canvas's current ones).
    /// Returns the recorded `(from_w, from_h)` — an Image-mode caller
    /// needs the old canvas size as its rescale factor's base.
    pub fn record_canvas_resize(
        &mut self,
        to: (u32, u32),
        mode: ResizeMode,
        filter: Option<ResizeFilter>,
    ) -> (u32, u32) {
        let (from_w, from_h) = self.canvas_size();
        let info = ResizeInfo {
            mode,
            from_w,
            from_h,
            to_w: to.0,
            to_h: to.1,
            filter,
        };
        let id = self.next_node_id;
        self.next_node_id += 1;
        self.canvas
            .tree
            .record_resize(id, info, canvas_placeholder_snapshot());
        (from_w, from_h)
    }

    /// True when every layer's buffer already has the requested size (the
    /// Image-mode no-op check of the Resize dialog).
    pub fn all_layers_match(&self, width: u32, height: u32) -> bool {
        self.layers
            .iter()
            .all(|layer| layer.pixmap.width() == width && layer.pixmap.height() == height)
    }

    /// The Image-mode half of a Resize-dialog commit (owner request
    /// 2026-11-17, kept for the mode that MEANS "scale the picture"): every
    /// layer rescales proportionally by the canvas factor with the chosen
    /// filter. Every layer gets ONE `resize` node carrying its own
    /// before/after sizes and the filter — jumping a layer back beyond the
    /// node shows exactly what the rescale did to THIS layer. The canvas
    /// side (its own node) is the caller's [`LayerStack::record_canvas_resize`].
    pub fn rescale_all_layers(
        &mut self,
        old_w: u32,
        old_h: u32,
        new_w: u32,
        new_h: u32,
        filter: ResizeFilter,
    ) {
        for layer in &mut self.layers {
            let from = (layer.pixmap.width(), layer.pixmap.height());
            let (new_layer_w, new_layer_h) =
                scaled_layer_size(from.0, from.1, old_w, old_h, new_w, new_h);
            let next = rescale(&layer.pixmap, filter, new_layer_w, new_layer_h);
            let info = ResizeInfo {
                mode: ResizeMode::Image,
                from_w: from.0,
                from_h: from.1,
                to_w: next.width(),
                to_h: next.height(),
                filter: Some(filter),
            };
            let snapshot = encode_snapshot(&next);
            let id = self.next_node_id;
            self.next_node_id += 1;
            layer.tree.record_resize(id, info, snapshot);
            layer.pixmap = next;
        }
    }

    /// THE LAZY FIT (owner request 2026-12-16, the size model's draw gate):
    /// when the ACTIVE layer's size differs from the canvas, it crop/pads
    /// to the canvas size TOP-LEFT first — the fit changes NOTHING visually
    /// (the composite draws layers at (0,0): a bigger layer's pixels past
    /// the canvas were clipped, a smaller one's padding is transparent), so
    /// no composite/texture refresh belongs here. The fit is a real change
    /// of the layer's buffer, so it records ONE `resize` node in THAT
    /// LAYER's tree (Canvas mode, top-left) — the gesture's own node lands
    /// on top of it, and undoing the gesture then the fit brings the
    /// layer's native size back. Returns whether a fit happened.
    pub fn fit_active_to_canvas(&mut self) -> bool {
        let (width, height) = self.canvas_size();
        let layer = &mut self.layers[self.active];
        let from = (layer.pixmap.width(), layer.pixmap.height());
        if from == (width, height) {
            return false;
        }
        let next = fit_copy(&layer.pixmap, width, height);
        let info = ResizeInfo {
            mode: ResizeMode::Canvas,
            from_w: from.0,
            from_h: from.1,
            to_w: next.width(),
            to_h: next.height(),
            filter: None,
        };
        let snapshot = encode_snapshot(&next);
        let id = self.next_node_id;
        self.next_node_id += 1;
        layer.tree.record_resize(id, info, snapshot);
        layer.pixmap = next;
        true
    }

    /// One crop-to-selection commit (owner request 2026-11-20): EVERY layer
    /// crops to the same CANVAS-SPACE rect (the selection's pixel bounds) —
    /// the generalized top-left crop/pad of the Resize machinery
    /// (`fit_copy_at`, negative offsets = crop from the left/top) reused
    /// with no dialog: the anchor is the rect's own top-left corner. ONE
    /// `crop` node per layer carries the geometry, exactly like a resize
    /// commit records its choices. The CANVAS is the rect's size after the
    /// crop, and its own history records that as a resize node (the canvas
    /// IS its size — owner request 2026-12-16). The caller rebuilds the
    /// display buffer and clears the selection (its bounds shift
    /// off-canvas).
    pub fn crop_all(&mut self, x: i64, y: i64, width: u32, height: u32) {
        for layer in &mut self.layers {
            let from = (layer.pixmap.width(), layer.pixmap.height());
            let next = fit_copy_at(&layer.pixmap, width, height, -x, -y);
            let info = CropInfo {
                x,
                y,
                from_w: from.0,
                from_h: from.1,
                to_w: next.width(),
                to_h: next.height(),
            };
            let snapshot = encode_snapshot(&next);
            let id = self.next_node_id;
            self.next_node_id += 1;
            layer.tree.record_crop(id, info, snapshot);
            layer.pixmap = next;
        }
        // The canvas's own record: a crop resizes the canvas to the rect.
        // No filter — the crop's geometry lives in the layers' crop nodes;
        // the canvas node carries the size change.
        self.record_canvas_resize((width, height), ResizeMode::Canvas, None);
    }
}

#[cfg(test)]
mod tests;
