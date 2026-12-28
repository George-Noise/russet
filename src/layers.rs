//! Real layers (owner request 2026-11-13, paying functional debts F1+F4):
//! a [`LayerStack`] of pixel buffers, each with its own history tree
//! ([`LayerTree`] from [`crate::history_tree`]) whose nodes carry full PNG
//! snapshots. One canvas per node, held in RAM as lossless fast-compressed
//! PNG — the compromise between the raw-pixel prototype and the action
//! replay of the design concept (actions arrive later).
//!
//! What this module owns:
//! - [`Layer`]: name, visibility, OPACITY (the transparency slider's
//!   0..=100 display state — owner request 2026-12-18), the pixel buffer
//!   (`tiny_skia::Pixmap`, the layer's OWN size), the buffer's PLANE
//!   POSITION ([`Layer::pos`]) and its tree.
//! - [`CanvasState`]: the canvas's OWN history — the size pseudo-layer's
//!   personal tree, whose nodes are ONLY resizes (owner request
//!   2026-12-16).
//! - [`LayerStack`]: the ordered stack (index 0 = bottom of the composite),
//!   the ACTIVE layer, the document-wide node-id counter, the canvas's
//!   size state and the layer management ops (add / duplicate / remove /
//!   rename / visibility / reorder / resize) and the undo/redo/jump drivers
//!   for the active layer and the canvas.
//! - Child modules (split 2026-11-16, pure code motion — the 500-line
//!   file guard): [`snapshot`] (the lossless PNG snapshot codec —
//!   `encode_snapshot` / `decode_snapshot` — and the top-left crop/pad
//!   helper `fit_copy`), [`composite`] (premultiplied src-over blending
//!   of the visible layers into the display buffer, region-based so
//!   strokes stay cheap) and [`resize`] (the `image`-backed resampling
//!   filters, the per-layer proportional target size of an Image-mode
//!   rescale and the ANCHOR's placement math — `reanchored_origin` /
//!   `scaled_origin`). All are re-exported or imported here, so every
//!   consumer keeps the stable `layers::` paths.
//!
//! SIZE MODEL (owner request 2026-12-16, the §3.6 Sizes law of 2026-11-17
//! REPEALED; the 3×3 anchor RESTORED the same day by owner request —
//! "сетка 3×3-якорей очень даже нужна при resize"): the canvas size is
//! STANDALONE document state — no layer owns it. Layers are pixmaps PINNED
//! to a content plane: a layer's buffer covers the plane rect starting at
//! its [`Layer::pos`] (normally (0,0); a lazy fit moves the buffer onto
//! the canvas rect, so a fitted layer's pos IS the canvas rect's plane
//! corner). The canvas rect's plane top-left is the canvas's ORIGIN
//! ([`LayerStack::canvas_origin`], derived from its tree's head node
//! `pos`) — a Canvas-mode resize repositions THAT rect over the plane per
//! the dialog's 3×3 anchor and the layers' pixels never move:
//! - A Canvas-mode Resize-dialog commit changes ONLY the canvas size and
//!   origin and records ONE `resize` node in the CANVAS's own tree
//!   ([`CanvasState`]); the layers are NOT recalculated.
//! - An Image-mode commit rescales every layer proportionally (the
//!   per-layer `resize` nodes carry the filter) AND resizes the canvas
//!   (one node there too; the origin scales with the plane).
//! - A node click in a canvas tree window jumps the canvas size AND
//!   placement to that node's state and touches NO layer.
//! - The LAZY FIT (the owner's mechanism): when a layer that does not
//!   already cover the canvas rect (a different size OR an older
//!   placement) is about to receive a drawing gesture, its buffer is
//!   re-anchored onto the canvas rect — a crop/pad that changes NOTHING
//!   visually (the composite already clipped/padded it at the layer's
//!   plane position), recorded as ONE `resize` node in THAT LAYER's tree
//!   — the gesture's own node lands on top of it
//!   ([`LayerStack::fit_active_to_canvas`]). Restoring an old node
//!   restores its NATIVE size and placement — the canvas size is never
//!   touched by a layer restore.
//!
//! Neighbours: `canvas.rs` holds the display buffer the composite writes
//! into (its size mirrors the canvas size — the caller resizes both on
//! every canvas change); `app.rs` orchestrates gestures and texture sync;
//! the DAG model lives in `history_tree.rs`.

mod composite;
mod resize;
mod snapshot;

pub use composite::{composite, composite_with_wet};
// `merged_pair` joins the exports (owner request 2026-12-28): the
// merge-down commit's blend — the two layers' joint premultiplied
// contribution at their opacities/visibilities, over the union of their
// plane rects. `pub(crate)` — the crate is a binary, no external surface.
pub(crate) use composite::merged_pair;
// `rescale` joins the exports (owner request 2026-12-23): the paste
// image's Scale-to-fit answer resamples through the SAME function the
// Resize dialog's Image mode rides (`app/clipboard.rs` is its second
// consumer). `pub(crate)` — the crate is a binary, no external surface.
pub(crate) use resize::rescale;
pub use resize::{reanchored_origin, scaled_origin};
pub use snapshot::{decode_snapshot, encode_snapshot};

use resize::{fit_copy_at, scaled_layer_size};
use snapshot::pixmap_of;

use eframe::egui::Color32;
use tiny_skia::Pixmap;

use crate::history_tree::{
    ActionKind, Change, CropInfo, LayerTree, NodeId, Removal, ResizeAnchor, ResizeFilter,
    ResizeInfo, ResizeMode, TreeLayout, TreeNode,
};

/// One layer: a pixel buffer plus its own history. The pixmap keeps the
/// layer's OWN size and sits at [`Layer::pos`] on the content plane — the
/// canvas size and placement are [`CanvasState`]'s business, and the
/// composite clips/pads each layer against the canvas rect (mixed sizes
/// are legal). Node snapshots carry their own size AND placement
/// ([`TreeNode::pos`](crate::history_tree::TreeNode::pos)) and restore
/// as-is.
pub struct Layer {
    name: String,
    visible: bool,
    /// The layer's OPACITY, 0..=100 (owner request 2026-12-18): the
    /// transparency slider's display state. NOT history state — like
    /// visibility, undo/redo restore pixels, never display state; the
    /// composite multiplies the layer's premultiplied pixels by
    /// opacity/100 before src-over ([`composite`]). 100 = fully opaque
    /// (the default of every new layer and the bit-exact identity in the
    /// blend), 0 = the layer contributes nothing.
    opacity: u8,
    pixmap: Pixmap,
    /// The content-plane position of the buffer's (0,0) — normally (0,0);
    /// the lazy fit re-anchors a drawn-on layer ONTO the canvas rect, so a
    /// fitted layer's pos is the canvas rect's plane corner.
    pos: (i64, i64),
    tree: LayerTree,
}

impl Layer {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn visible(&self) -> bool {
        self.visible
    }

    /// The layer's opacity, 0..=100 (the transparency slider's state —
    /// see [`Layer::opacity`]).
    pub fn opacity(&self) -> u8 {
        self.opacity
    }

    pub fn pixmap(&self) -> &Pixmap {
        &self.pixmap
    }

    pub fn pixmap_mut(&mut self) -> &mut Pixmap {
        &mut self.pixmap
    }

    /// The content-plane position of the buffer's (0,0) (see [`Layer`]).
    pub fn pos(&self) -> (i64, i64) {
        self.pos
    }

    /// Replaces the plane position (the snapshot-restore path restores the
    /// node's commit-time placement together with the buffer).
    pub fn set_pos(&mut self, pos: (i64, i64)) {
        self.pos = pos;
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
    /// The ARCHIVE of merged-away layers (owner request 2026-12-28): a
    /// merge-down does NOT delete the upper layer — the layer moves here
    /// WHOLE (pixels, its own history tree, its display state), so the
    /// user can restore it later from the Layers window's archive view.
    /// Push order is chronological (newest at the end); the entries never
    /// participate in the composite, undo/redo or the node-id stream while
    /// archived — restoring re-enters the layer at the stack's TOP.
    archive: Vec<Layer>,
    active: usize,
    /// Document-wide node-id counter; the Start roots take ids first.
    next_node_id: NodeId,
    /// Names new layers "Layer N" without reusing numbers after renames.
    next_layer_number: usize,
}

impl LayerStack {
    /// A new document: TWO layers (owner request 2026-12-22) — the bottom
    /// "Background" filled WHITE (the §3.8 white New canvas) and the top
    /// "Layer 1" fully TRANSPARENT and ACTIVE, so the very first stroke
    /// lands on its own layer while the canvas still reads white. The
    /// white initial canvas is white AGAIN as of the owner request
    /// 2026-11-13 — it restores the §3.8 white New canvas that the layers
    /// rewrite had turned transparent; every layer ADDED later is fully
    /// transparent (see [`LayerStack::add_layer`]). The canvas's own
    /// history starts at the SAME size (the document's initial size — the
    /// Start root's state). The document-wide node ids: the Background's,
    /// the canvas's and "Layer 1"'s Start roots take ids 1, 2 and 3.
    pub fn new(width: u32, height: u32) -> Self {
        let mut background = pixmap_of(width, height);
        // Opaque white premultiplies to itself, so the fill is bit-exact.
        background.fill(tiny_skia::Color::WHITE);
        let background_tree = LayerTree::new(1, encode_snapshot(&background));
        // `pixmap_of` hands out a fully transparent buffer — exactly the
        // second layer's start.
        let layer_pixmap = pixmap_of(width, height);
        let layer_tree = LayerTree::new(3, encode_snapshot(&layer_pixmap));
        Self {
            canvas: CanvasState::new((width, height), 2),
            layers: vec![
                Layer {
                    name: "Background".to_string(),
                    visible: true,
                    opacity: 100,
                    pixmap: background,
                    pos: (0, 0),
                    tree: background_tree,
                },
                Layer {
                    name: "Layer 1".to_string(),
                    visible: true,
                    opacity: 100,
                    pixmap: layer_pixmap,
                    pos: (0, 0),
                    tree: layer_tree,
                },
            ],
            archive: Vec::new(),
            // The transparent layer is the one the user draws on right
            // away — it starts selected (owner request 2026-12-22).
            active: 1,
            next_node_id: 4,
            next_layer_number: 2,
        }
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
                opacity: 100,
                pixmap,
                pos: (0, 0),
                tree,
            }],
            archive: Vec::new(),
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

    /// Split borrow of the active layer's buffer, tree and PLANE POSITION
    /// (the MCP stroke helper needs all three at once: the pixels land on
    /// the buffer, the node stamps the layer's commit-time placement).
    #[cfg_attr(not(feature = "mcp"), allow(dead_code))]
    pub fn active_parts(&mut self) -> (&mut Pixmap, &mut LayerTree, (i64, i64)) {
        let layer = &mut self.layers[self.active];
        let pos = layer.pos;
        (&mut layer.pixmap, &mut layer.tree, pos)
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
        let pos = self.layers[self.active].pos;
        self.layers[self.active]
            .tree
            .record_action(id, kind, color, color2, snapshot, pos);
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
            opacity: 100,
            pixmap,
            pos: (0, 0),
            tree,
        });
        self.active = self.layers.len() - 1;
        self.active
    }

    /// Duplicates a layer (owner request 2026-12-18): a copy lands
    /// directly ABOVE the original (one step later in the composite) and
    /// becomes active, carrying the ORIGINAL's CURRENT state — the pixels,
    /// the plane position, the visibility and the opacity it had at the
    /// clone moment. The clone's history is NOT the original's tree (the
    /// owner's "no history-tree cloning" rule): it is ONE fresh Start root
    /// that BEGINS at the clone point — a deep copy of the original's HEAD
    /// node snapshot (its own bytes, its own document-wide id, the head's
    /// placement as the root's `pos`). The clone and the original keep
    /// PERSONAL nodes from then on — no `TreeNode` or snapshot is shared,
    /// so a future node-edit feature can change one side without the other
    /// ever moving (editing the duplicate's history leaves the original's
    /// tree untouched, and a later change to the original's clone-point
    /// node cannot reach the duplicate's Start root).
    ///
    /// Refused (returns `None`) on an out-of-range index; the stack is
    /// otherwise always duplicable. The name is "<name> copy" (the
    /// sequential "Layer N" numbering stays for the added layers).
    pub fn duplicate_layer(&mut self, index: usize) -> Option<usize> {
        let original = self.layers.get(index)?;
        let pixmap = original.pixmap.clone();
        // The clone point: the ORIGINAL's head node state. Outside an
        // in-flight gesture the head's snapshot IS the buffer (every pixel
        // write goes through a tree node), so this is exactly the state
        // the user sees on the layer being duplicated.
        let head = original.tree.head()?;
        let head_node = original.tree.node(head)?;
        let snapshot = head_node.snapshot.clone();
        let pos = head_node.pos;
        let name = format!("{} copy", original.name());
        let visible = original.visible;
        let opacity = original.opacity;
        let tree = LayerTree::new_at(self.next_node_id, snapshot, pos);
        self.next_node_id += 1;
        self.layers.insert(
            index + 1,
            Layer {
                name,
                visible,
                opacity,
                pixmap,
                pos,
                tree,
            },
        );
        self.active = index + 1;
        Some(index + 1)
    }

    /// MERGE DOWN (owner request 2026-12-28): the layer at `index` (the
    /// ACTIVE one — the caller's button acts on it) blends into the layer
    /// BELOW it, the upper layer leaves for the archive.
    ///
    /// The surviving LOWER layer:
    /// - its buffer becomes the PAIR'S JOINT premultiplied contribution
    ///   exactly as the composite renders it ([`merged_pair`]: the lower
    ///   layer's pixels scaled by its opacity, the upper layer's scaled by
    ///   its opacity blended over, hidden layers contributing nothing),
    ///   covering the UNION of the two buffers' plane rects — the merged
    ///   layer's own size/placement, never the canvas's;
    /// - its OPACITY resets to 100 (both opacities are baked into the
    ///   pixels) and its VISIBILITY is `lower.visible || upper.visible` —
    ///   the merged slot shows exactly what the pair showed;
    /// - its tree records ONE `merge` node carrying the post-merge
    ///   snapshot AND placement — undo steps back to the pre-merge state
    ///   through the ordinary snapshot restore.
    ///
    /// The upper layer is NOT deleted: it moves WHOLE (pixels, its own
    /// tree, its name/display state) onto the archive ([`LayerStack`]
    /// `archive`) — the Layers window's archive view restores or deletes
    /// it from there. The active index follows the surviving (lower)
    /// layer when the merged one was active, else shifts past the removal
    /// like any stack removal. Returns the surviving layer's stack index.
    /// `Err` (a user-facing message, no panic) when there is nothing to
    /// merge into or the union buffer cannot be allocated.
    pub fn merge_down(&mut self, index: usize) -> Result<usize, String> {
        if index >= self.layers.len() {
            return Err("There is no layer to merge at this position.".to_string());
        }
        if index == 0 {
            return Err("There is no layer below to merge into.".to_string());
        }
        // The upper layer leaves the stack first (the indices below it
        // shift), then the lower one is read at `index - 1`.
        let upper = self.layers.remove(index);
        let lower = self
            .layers
            .get_mut(index - 1)
            .expect("checked above: the lower layer exists");
        let Some((merged, corner)) = merged_pair(lower, &upper) else {
            // Put the upper layer back — a refused op changes nothing.
            self.layers.insert(index, upper);
            return Err("The merged layer would be too large.".to_string());
        };
        let snapshot = encode_snapshot(&merged);
        let id = self.next_node_id;
        self.next_node_id += 1;
        lower.tree.record_action(
            id,
            ActionKind::Merge,
            // No stroke color belongs to a merge (the tree row paints no
            // chip for it — the eraser/resize convention); the field
            // carries the TreeNode's quiet default.
            Color32::WHITE,
            None,
            snapshot,
            corner,
        );
        lower.pixmap = merged;
        lower.pos = corner;
        lower.opacity = 100;
        lower.visible = lower.visible || upper.visible;
        // The upper layer survives WHOLE in the archive (pixels + its own
        // tree + display state) — restorable, not deleted.
        self.archive.push(upper);
        // The active index follows the stack change like any removal: on
        // the merged layer it lands on the survivor, below it shifts up.
        if self.active == index {
            self.active = index - 1;
        } else if self.active > index {
            self.active -= 1;
        }
        Ok(index - 1)
    }

    // ---- the archive of merged-away layers (owner request 2026-12-28) ----

    /// How many layers the archive holds.
    pub fn archive_len(&self) -> usize {
        self.archive.len()
    }

    /// The archived layer at `index` (chronological order — newest at the
    /// end; the archive VIEW displays the reverse, newest first).
    pub fn archived(&self, index: usize) -> Option<&Layer> {
        self.archive.get(index)
    }

    /// The archived layer's head node id (the thumbnail cache's key).
    pub fn archived_head(&self, index: usize) -> Option<NodeId> {
        self.archive.get(index).and_then(|layer| layer.tree.head())
    }

    /// RESTORES the archived layers at `indices` (archive indices) back
    /// onto the stack: every restored layer keeps its pixels, plane
    /// position, name, visibility, opacity AND its own history tree, and
    /// re-enters at the stack's TOP (the archive does not remember the
    /// slot the merge happened at). Several indices restore in
    /// chronological order (the oldest archived lands lower), so the
    /// NEWEST selected layer ends topmost — the same order the archive
    /// view reads. The selection indices are caller-managed (any order,
    /// duplicates are ignored). Returns how many layers were restored
    /// and the LAST restored layer's stack index (the new active slot).
    pub fn restore_from_archive(&mut self, indices: &[usize]) -> (usize, Option<usize>) {
        // Deduplicate + sort ascending: the chronological order. The
        // entries are PULLED first (descending index keeps every later
        // index valid), then pushed onto the stack in ascending order —
        // the newest archived ends topmost.
        let mut ordered: Vec<usize> = indices.to_vec();
        ordered.sort_unstable();
        ordered.dedup();
        let mut pulled = Vec::with_capacity(ordered.len());
        for &archive_index in ordered.iter().rev() {
            if archive_index < self.archive.len() {
                pulled.push(self.archive.remove(archive_index));
            }
        }
        let mut last: Option<usize> = None;
        let mut count = 0;
        for layer in pulled.into_iter().rev() {
            self.layers.push(layer);
            last = Some(self.layers.len() - 1);
            count += 1;
        }
        (count, last)
    }

    /// DELETES the archived layers at `indices` (archive indices) — their
    /// pixels AND histories are dropped for good (the archive's delete
    /// button; no confirm dialog at this first cut). Duplicates are
    /// ignored. Returns how many entries were deleted.
    pub fn archive_delete(&mut self, indices: &[usize]) -> usize {
        let mut ordered: Vec<usize> = indices.to_vec();
        ordered.sort_unstable();
        ordered.dedup();
        let mut count = 0;
        for &archive_index in ordered.iter().rev() {
            if archive_index < self.archive.len() {
                self.archive.remove(archive_index);
                count += 1;
            }
        }
        count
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

    /// Sets the layer's opacity (the transparency slider's 0..=100 —
    /// owner request 2026-12-18). Display state, not history: the caller
    /// re-blends the composite and marks the document dirty; undo/redo
    /// never touch it (see [`Layer::opacity`]).
    pub fn set_opacity(&mut self, index: usize, opacity: u8) {
        if let Some(layer) = self.layers.get_mut(index) {
            layer.opacity = opacity;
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

    /// The canvas rect's PLANE top-left (2026-12-16, the anchor
    /// restoration): the plane point the canvas pixel (0,0) shows. Derived
    /// from the canvas tree's head node `pos` — every canvas resize node
    /// carries the placement its anchor resolved to — so a node jump
    /// restores the size AND the placement while touching no layer.
    pub fn canvas_origin(&self) -> (i64, i64) {
        match self.canvas.tree.head() {
            Some(head) => self
                .canvas
                .tree
                .node(head)
                .map(|node| node.pos)
                .unwrap_or((0, 0)),
            None => (0, 0),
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

    /// Can the canvas tree step one node back (the head has a parent)?
    /// The canvas-row undo gate (read while the size pseudo-row is the
    /// Layers window's selection — owner request 2026-12-17).
    pub fn canvas_can_undo(&self) -> bool {
        self.canvas.tree.can_undo()
    }

    /// Can the canvas tree step one node forward (the head has children;
    /// the "last left branch" rule picks which)? The canvas-row redo gate.
    pub fn canvas_can_redo(&self) -> bool {
        self.canvas.tree.can_redo()
    }

    /// Undo on the CANVAS tree (owner request 2026-12-17): the head steps
    /// to the parent, and the canvas size AND placement follow it — the
    /// layers are never recalculated (the caller reads the new head's
    /// state through [`LayerStack::canvas_size`] / [`LayerStack::canvas_origin`]).
    pub fn canvas_undo(&mut self) -> bool {
        self.canvas.tree.undo()
    }

    /// Redo on the CANVAS tree (the "last left branch" rule). The caller
    /// follows the head like an undo.
    pub fn canvas_redo(&mut self) -> bool {
        self.canvas.tree.redo()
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
    /// before/after sizes, the operation's mode/filter/anchor and the
    /// RESOLVED placement (`origin` — the new canvas rect's plane top-left;
    /// the node's `pos`, so a jump restores it). `to` is the new size; the
    /// from sizes are read HERE (the canvas's current ones). Returns the
    /// recorded `(from_w, from_h)` — an Image-mode caller needs the old
    /// canvas size as its rescale factor's base. The anchor rides for the
    /// node's row summary only (the resolved origin is the operative
    /// state); the placement helpers are [`reanchored_origin`] (Canvas
    /// mode) and [`scaled_origin`] (Image mode); a crop passes its rect's
    /// plane corner directly.
    pub fn record_canvas_resize(
        &mut self,
        to: (u32, u32),
        origin: (i64, i64),
        mode: ResizeMode,
        filter: Option<ResizeFilter>,
        anchor: Option<ResizeAnchor>,
    ) -> (u32, u32) {
        let (from_w, from_h) = self.canvas_size();
        let info = ResizeInfo {
            mode,
            from_w,
            from_h,
            to_w: to.0,
            to_h: to.1,
            anchor,
            filter,
        };
        let id = self.next_node_id;
        self.next_node_id += 1;
        self.canvas
            .tree
            .record_resize(id, info, canvas_placeholder_snapshot(), origin);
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
            // The plane scales with the picture: a layer's placement moves
            // by the SAME canvas factor as its buffer, so a fitted layer
            // stays glued to the canvas rect (its pos keeps equalling the
            // canvas origin, which scales too).
            let pos = scaled_origin(layer.pos, (old_w, old_h), (new_w, new_h));
            let info = ResizeInfo {
                mode: ResizeMode::Image,
                from_w: from.0,
                from_h: from.1,
                to_w: next.width(),
                to_h: next.height(),
                anchor: None,
                filter: Some(filter),
            };
            let snapshot = encode_snapshot(&next);
            let id = self.next_node_id;
            self.next_node_id += 1;
            layer.tree.record_resize(id, info, snapshot, pos);
            layer.pixmap = next;
            layer.pos = pos;
        }
    }

    /// THE LAZY FIT (owner request 2026-12-16, the size model's draw gate):
    /// when the ACTIVE layer's buffer does not already cover the canvas
    /// rect (a different size OR an older placement — the canvas moved per
    /// the anchor since the last fit), it is re-anchored ONTO the canvas
    /// rect first: every destination pixel keeps showing what it showed
    /// (the fit is a crop/pad against the layer's plane position), so the
    /// fit changes NOTHING visually and no composite/texture refresh
    /// belongs here. The fit is a real change of the layer's buffer, so it
    /// records ONE `resize` node in THAT LAYER's tree (Canvas mode,
    /// anchorless; the node's `pos` carries the new placement) — the
    /// gesture's own node lands on top of it, and undoing the gesture then
    /// the fit brings the layer's native size and placement back. Returns
    /// whether a fit happened.
    pub fn fit_active_to_canvas(&mut self) -> bool {
        let (width, height) = self.canvas_size();
        let origin = self.canvas_origin();
        let layer = &mut self.layers[self.active];
        let from = (layer.pixmap.width(), layer.pixmap.height());
        if from == (width, height) && layer.pos == origin {
            return false;
        }
        // `fit_copy_at`'s dst (x, y) shows src (x − ox, y − oy): with
        // ox = pos − origin the destination shows the plane point the
        // canvas rect covers, whatever the old placement was.
        let next = fit_copy_at(
            &layer.pixmap,
            width,
            height,
            layer.pos.0 - origin.0,
            layer.pos.1 - origin.1,
        );
        let info = ResizeInfo {
            mode: ResizeMode::Canvas,
            from_w: from.0,
            from_h: from.1,
            to_w: next.width(),
            to_h: next.height(),
            anchor: None,
            filter: None,
        };
        let snapshot = encode_snapshot(&next);
        let id = self.next_node_id;
        self.next_node_id += 1;
        layer.tree.record_resize(id, info, snapshot, origin);
        layer.pixmap = next;
        layer.pos = origin;
        true
    }

    /// One crop-to-selection commit (owner request 2026-11-20): EVERY layer
    /// crops to the same CANVAS-SPACE rect (the selection's pixel bounds) —
    /// the generalized crop/pad of the Resize machinery (`fit_copy_at`)
    /// reused with no dialog. ONE `crop` node per layer carries the
    /// geometry, exactly like a resize commit records its choices; the
    /// node's `pos` carries the layer's new placement (the rect's plane
    /// corner). The CANVAS is the rect's size after the crop, and its own
    /// history records that as a resize node whose `pos` moves the canvas
    /// ORIGIN onto the rect's plane corner (the canvas IS its size and
    /// placement — owner request 2026-12-16). The caller rebuilds the
    /// display buffer and clears the selection (its bounds shift
    /// off-canvas).
    pub fn crop_all(&mut self, x: i64, y: i64, width: u32, height: u32) {
        let (origin_x, origin_y) = self.canvas_origin();
        // The rect's plane corner: the canvas origin plus the canvas-space
        // rect offset. Every layer re-anchors onto it; the canvas origin
        // lands on it too.
        let corner = (origin_x + x, origin_y + y);
        for layer in &mut self.layers {
            let from = (layer.pixmap.width(), layer.pixmap.height());
            let next = fit_copy_at(
                &layer.pixmap,
                width,
                height,
                layer.pos.0 - corner.0,
                layer.pos.1 - corner.1,
            );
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
            layer.tree.record_crop(id, info, snapshot, corner);
            layer.pixmap = next;
            layer.pos = corner;
        }
        // The canvas's own record: a crop resizes the canvas to the rect
        // and moves its origin onto it. No filter/anchor — the crop's
        // geometry lives in the layers' crop nodes.
        self.record_canvas_resize((width, height), corner, ResizeMode::Canvas, None, None);
    }
}

#[cfg(test)]
mod tests;
