//! The "History Tree" windows (owner request 2026-11-12): the git-style
//! graph of one layer's history, drawn in the spirit of the VS Code Source
//! Control Graph. Since owner request 2026-11-13 the tree is the REAL
//! history (one PNG canvas per node) and every window follows the GLOBAL
//! active layer — switching happens in the Layers window, the graph is a
//! passenger. LEFT-clicking a node's DOT (never its label) moves the head
//! there and shows that node's canvas. The data model lives in
//! [`crate::history_tree`]; this module renders it and owns the per-window
//! view state (windows, clones, direction, scroll anchoring). The pure
//! graph painter — rails, connectors, dots, labels — lives in the child
//! module [`paint`]. Child module of `app`, so it can touch `App`'s
//! private fields; `app.rs` stays the orchestrator.
//!
//! The CANVAS SUBJECT (owner request 2026-12-16, the size model): the
//! size pseudo-layer has its OWN personal history — a resize-only tree —
//! and its own windows: the Layers window's canvas-size row's context
//! menu spawns one, labeled "Canvas: <width> × <height>". A dot click
//! there jumps the CANVAS SIZE to that node and recalculates NO layer
//! (the pseudo-layer lives its own life; its mismatched layers fit
//! lazily when drawn on). Since owner request 2026-12-17 the subject
//! also FOLLOWS the Layers window's selection: the canvas-size row is
//! selectable (a single LMB click — [`App::select_canvas_row`]), and the
//! MAIN window then shows the canvas's tree until a layer row is clicked
//! (the main window's subject is the selection's passenger, like its
//! graph always was).
//!
//! Behavior fixed by the owner's answers (2026-11-12, layered 2026-11-13):
//! - Every window shows the GLOBAL active layer's graph (switched in the
//!   Layers window since 2026-11-13); switching resets every window's
//!   scroll to the end. A passive label names the layer. A canvas-subject
//!   window ignores layer switches — its tree is the canvas's own.
//! - Main window: floating, first open at the OLD History spot (right
//!   edge, just below the menu bar), §3.11 placement afterwards. Clones
//!   spawn cascaded below it, are closable, and carry the same §3.11
//!   placement. The "Clone" button copies the scroll state (direction +
//!   anchor), so the user can watch several places of the same tree.
//! - Direction toggle per window: "New at bottom" (top-down, gitk-like;
//!   DEFAULT) and "New at top" (bottom-up, VS Code-like).
//! - Node rows: circle + "pencil" + ONE color square exactly one text
//!   line tall (owner request 2026-11-13: a stroke has a single color — no
//!   primary/secondary pair; chipless rows: the Start root, resize nodes,
//!   the eraser — owner request 2026-11-21). The DOT is
//!   interactive since 2026-11-13: LEFT-click moves the head there and the
//!   canvas shows that node's PNG snapshot; the label stays passive. Branches differ by rail
//!   color; the CURRENT timeline is the straight LEFT edge (lane 0), side
//!   branches peel off to the right with straight → quarter-ellipse →
//!   straight connectors (owner request 2026-11-13), and every connector
//!   leaving one node exits at the SAME height — the parent dot's center
//!   line — even when the horizontal runs overlap (owner request
//!   open (owner request 2026-11-13). Labels hug EACH row's own node (the
//!   kind word, e.g. "pencil" — the node id is gone from every row since
//!   owner request 2026-11-21, and the PENCIL row draws the tool's icon
//!   from the small second atlas instead of the word; an opaque backdrop)
//!   instead of sitting in one global
//!   column right of the whole gutter (owner request 2026-11-13), and
//!   trees wider than the window scroll horizontally.
//! - Scroll: while the view sits at the graph's end (where the canvas
//!   state is), it follows new nodes automatically; once the user scrolls
//!   elsewhere the view pins to the node at the viewport's top edge and
//!   stays with it. When a node is deleted (debug "-" button), windows
//!   pinned to it jump to the nearest action FORWARD (backward as last
//!   resort) — or keep following the end if they were at the end.
//! - Horizontal scroll cosmetics (owner request 2026-12-17): the pins
//!   never touch the horizontal axis except to TEND LEFT — egui's
//!   `Response::scroll_to_me_animation` applies ONE align to BOTH scroll
//!   axes, so the old in-pass pin threw the viewport hard right on every
//!   switch, past the node dots; the pins now ride the ScrollArea
//!   builder's per-axis offset setters, the vertical one only, and the
//!   horizontal axis snaps to the left edge on every pin and every
//!   content-width growth (the dots hug the left — see the owner's mark
//!   in `tree_content` for a future right-dots layout). A floating
//!   horizontal scrollbar's bottom zone is reserved inside the content
//!   (paint.rs), so the bar never covers the bottom-most node.

use eframe::egui::{self, Align2, Context, FontId, Id, Pos2, TextStyle};

use super::App;
use super::placement::{
    AxisAnchor, WindowAnchor, WindowPlacement, first_open_gap, place_floating_window,
};
use crate::app::tool_icons;
use crate::history_tree::{Change, NodeId, Removal};

mod paint;

use self::paint::{GraphMetrics, paint_graph};

/// The vertical gap between two consecutive tree icons (owner request
/// 2026-11-21: "between two icons … 0.0625rem"). egui 0.37 has no rem
/// API — one rem = 16 pt, the same convention as `tool_icons::ICON_PT`
/// and `placement::FIRST_OPEN_GAP`.
const TREE_ICON_GAP: f32 = 0.0625 * 16.0;

/// Stable id of the main window; clones get numbered ids.
fn main_tree_window_id() -> Id {
    Id::unique("history_tree_main_window")
}

/// Window width for the main window and every clone.
const TREE_WINDOW_WIDTH: f32 = 240.0;
/// Scroll-area cap; the window auto-sizes below it.
const TREE_MAX_HEIGHT: f32 = 340.0;
/// Cascade offset of the Nth clone from the main window's first-open spot.
const CLONE_CASCADE_STEP: f32 = 24.0;

/// Reading direction of the graph (owner request 2026-11-12): TopDown puts
/// the FIRST action at the top and new ones at the bottom (gitk); BottomUp
/// puts new ones at the top (VS Code).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Direction {
    TopDown,
    BottomUp,
}

/// Persistent scroll mode of one window: either following the graph's end
/// (where the canvas state is) or pinned to a concrete node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Anchor {
    End,
    Node(NodeId),
}

/// One-shot "scroll now" request, applied inside the scroll area's layout
/// pass so it lands in the same frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pin {
    End,
    Node(NodeId),
}

/// Which history one window shows: the GLOBAL active layer's (the main
/// window and its clones) or the CANVAS's own resize-only tree (the size
/// pseudo-layer's personal history — owner request 2026-12-16, spawned
/// from the Layers window's canvas-size row).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TreeSubject {
    ActiveLayer,
    Canvas,
}

/// View state of ONE History Tree window (the main one or a clone).
/// `Copy` on purpose: the render pass works on a local copy and writes it
/// back, which sidesteps borrow conflicts with the shared tree.
#[derive(Clone, Copy)]
pub(super) struct TreeView {
    id: Id,
    /// Clones can be closed; the main window uses `App::tree_window_open`.
    open: bool,
    /// Whose graph this window shows (the active layer's or the
    /// canvas's — [`TreeSubject`]).
    subject: TreeSubject,
    direction: Direction,
    anchor: Anchor,
    /// Was the view at the graph's end on the last rendered frame.
    at_end: bool,
    prev_offset: Option<f32>,
    pin: Option<Pin>,
    seen_generation: u64,
    /// One-shot horizontal tend-left: the scroll area's content grew
    /// WIDER last frame (owner request 2026-12-17) — the next frame snaps
    /// the horizontal scroll to the left edge once.
    snap_x_left: bool,
    /// The content width the graph painted last frame (the tend-left
    /// growth detector's baseline; cleared whenever the window's whole
    /// content swaps — a subject or layer switch).
    prev_content_width: Option<f32>,
    /// First-open cascade offset from the main window's spot (clones only).
    cascade: f32,
    placement: WindowPlacement,
}

impl TreeView {
    /// The main window's initial state: follow the end, top-down, the
    /// ACTIVE layer's graph.
    pub(super) fn main() -> Self {
        Self {
            id: main_tree_window_id(),
            open: true,
            subject: TreeSubject::ActiveLayer,
            direction: Direction::TopDown,
            anchor: Anchor::End,
            at_end: true,
            prev_offset: None,
            pin: None,
            seen_generation: 0,
            snap_x_left: false,
            prev_content_width: None,
            cascade: 0.0,
            // First-open spot (0.5rem from the right edge, just below the
            // menu bar): those gaps are dropped gaps — kept on resizes even
            // before the first drag (owner bug fix 2026-11-17, like every
            // floating window). A drag-end overwrites them, as always.
            placement: WindowPlacement::default().with_first_open_anchors(WindowAnchor {
                x: AxisAnchor::Max,
                y: AxisAnchor::Min,
            }),
        }
    }
}

/// Actions a window's toolbar requested while rendering; applied AFTER the
/// window is shown (they mutate the view list itself, and the jump mutates
/// the canvas).
#[derive(Default)]
struct ViewRequest {
    clone: bool,
    remove: bool,
    jump: Option<NodeId>,
}

impl App {
    /// Renders the main History Tree window and every clone.
    pub(super) fn tree_windows(&mut self, ctx: &Context) {
        // The smartphone compact rule (owner request 2026-11-25, SPEC
        // §3.11): the first-open gap goes FLUSH 0 on a phone web session
        // (the main window and the clones alike); since 2026-11-26 keyed
        // on the FROZEN startup latch (a rotation never re-decides it).
        let smartphone = self.smartphone_session();
        if self.tree_window_open {
            let mut view = self.tree_views[0];
            let mut open = true;
            let mut request = ViewRequest::default();
            let shown = egui::Window::new("History Tree")
                .id(main_tree_window_id())
                .open(&mut open)
                // First open (owner request 2026-11-12): exactly the OLD
                // History window's spot — 0.5rem from the right edge, just
                // below the menu bar; §3.11 takes over afterwards (FLUSH 0
                // on a smartphone web session — owner request
                // 2026-11-25).
                .pivot(Align2::RIGHT_TOP)
                .default_pos(egui::pos2(
                    ctx.content_rect().right() - first_open_gap(smartphone),
                    self.last_panel_rect.top() + first_open_gap(smartphone),
                ))
                .default_width(TREE_WINDOW_WIDTH)
                .show(ctx, |ui| tree_content(self, ui, &mut view, &mut request));
            if let Some(response) = &shown {
                place_floating_window(
                    ctx,
                    main_tree_window_id(),
                    response.response.rect,
                    ctx.content_rect(),
                    self.last_content_rect,
                    &mut view.placement,
                );
            }
            self.tree_views[0] = view;
            if !open {
                self.tree_window_open = false;
            }
            self.apply_tree_request(0, request);
        }

        // Clones (index >= 1): closable; closing removes them for good.
        let mut index = 1;
        while index < self.tree_views.len() {
            let mut view = self.tree_views[index];
            let mut open = view.open;
            let mut request = ViewRequest::default();
            let title = match view.subject {
                TreeSubject::ActiveLayer => format!("History Tree {}", index + 1),
                TreeSubject::Canvas => format!("Canvas History Tree {}", index + 1),
            };
            let shown = egui::Window::new(title)
                .id(view.id)
                .open(&mut open)
                .pivot(Align2::RIGHT_TOP)
                .default_pos(self.clone_first_pos(&view))
                .default_width(TREE_WINDOW_WIDTH)
                .show(ctx, |ui| tree_content(self, ui, &mut view, &mut request));
            if let Some(response) = &shown {
                place_floating_window(
                    ctx,
                    view.id,
                    response.response.rect,
                    ctx.content_rect(),
                    self.last_content_rect,
                    &mut view.placement,
                );
            }
            if open {
                view.open = true;
                self.tree_views[index] = view;
                self.apply_tree_request(index, request);
                index += 1;
            } else {
                self.tree_views.remove(index);
            }
        }
    }

    /// First-open position of a clone: the main window's first-open spot
    /// stepped down-left per clone number (the stored placement wins later,
    /// like for every floating window). FLUSH 0 on a smartphone web
    /// session (owner request 2026-11-25, SPEC §3.11 — since 2026-11-26
    /// the FROZEN startup latch, like every compact rule).
    fn clone_first_pos(&self, view: &TreeView) -> Pos2 {
        let gap = first_open_gap(self.smartphone_session());
        egui::pos2(
            self.ctx.content_rect().right() - gap - view.cascade,
            self.last_panel_rect.top() + gap + view.cascade,
        )
    }

    fn apply_tree_request(&mut self, index: usize, request: ViewRequest) {
        // The dispatch follows the window's SUBJECT: a canvas-subject
        // window jumps/removes in the CANVAS's tree, a layer-subject one
        // in the active layer's (owner request 2026-12-16).
        let subject = self
            .tree_views
            .get(index)
            .map(|view| view.subject)
            .unwrap_or(TreeSubject::ActiveLayer);
        if request.remove {
            match subject {
                TreeSubject::ActiveLayer => self.remove_tree_last_action(),
                TreeSubject::Canvas => self.remove_canvas_last_action(),
            }
        }
        if request.clone {
            self.clone_tree_view(index);
        }
        if let Some(id) = request.jump {
            match subject {
                TreeSubject::ActiveLayer => self.jump_to_history_node(id),
                TreeSubject::Canvas => self.jump_canvas_node(id),
            }
        }
    }

    /// The Clone button: a new window with the SAME scroll state (reading
    /// direction, anchor and SUBJECT), one cascade step away. A one-shot
    /// pin makes the first frame land on the copied scroll position.
    fn clone_tree_view(&mut self, source_index: usize) {
        let mut view = self.tree_views[source_index];
        self.tree_clones += 1;
        view.id = Id::unique(("history_tree_clone_window", self.tree_clones));
        view.open = true;
        view.cascade = CLONE_CASCADE_STEP * self.tree_clones as f32;
        // Same first-open spot as the main window, stepped down-left by the
        // cascade — the stepped gaps are dropped gaps too (owner bug fix
        // 2026-11-17).
        view.placement = WindowPlacement::default().with_first_open_anchors(WindowAnchor {
            x: AxisAnchor::Max,
            y: AxisAnchor::Min,
        });
        view.prev_offset = None;
        view.pin = Some(match view.anchor {
            Anchor::End => Pin::End,
            Anchor::Node(id) => Pin::Node(id),
        });
        self.tree_views.push(view);
    }

    /// The canvas-size row's "History Tree" item (owner request
    /// 2026-12-16): a CANVAS-subject window — the size pseudo-layer's
    /// personal, resize-only tree, first-open spot stepped like a clone's.
    /// Each item click spawns one more; the user closes them freely.
    pub(super) fn open_canvas_tree_window(&mut self) {
        let mut view = TreeView::main();
        self.tree_clones += 1;
        view.id = Id::unique(("history_tree_canvas_window", self.tree_clones));
        view.subject = TreeSubject::Canvas;
        view.open = true;
        view.cascade = CLONE_CASCADE_STEP * self.tree_clones as f32;
        view.placement = WindowPlacement::default().with_first_open_anchors(WindowAnchor {
            x: AxisAnchor::Max,
            y: AxisAnchor::Min,
        });
        view.prev_offset = None;
        view.pin = Some(Pin::End);
        view.seen_generation = self.layers.canvas_generation();
        self.tree_views.push(view);
    }

    /// Debug "-": remove the last action of the active layer (the head's
    /// PNG goes with it; children keep theirs) and retarget every window
    /// that was pinned to it (owner rule 2026-11-12: nearest action
    /// forward, backward as last resort; windows that sat at the graph's
    /// end keep following the end).
    fn remove_tree_last_action(&mut self) {
        let Some(removal) = self.layers.remove_last() else {
            return;
        };
        // The canvas follows the new head (the removed node's state is
        // gone from the tree).
        self.restore_active_layer_state();
        self.dirty = true;
        self.retarget_views_after_removal(&removal);
    }

    /// Retargets every view pinned to a REMOVED node (owner rule
    /// 2026-11-12: nearest action forward, backward as last resort;
    /// windows that sat at the graph's end keep following the end). The
    /// node ids are document-wide unique, so a canvas-subject view can
    /// never collide with a layer-subject one — the id match alone is
    /// safe. `pub(super)`: the canvas tree's debug removal
    /// ([`App::remove_canvas_last_action`]) retargets through it too.
    pub(super) fn retarget_views_after_removal(&mut self, removal: &Removal) {
        for view in &mut self.tree_views {
            if view.anchor != Anchor::Node(removal.target) {
                continue;
            }
            view.anchor = if view.at_end {
                Anchor::End
            } else {
                removal
                    .forward
                    .or(removal.backward)
                    .map_or(Anchor::End, Anchor::Node)
            };
            view.pin = Some(match view.anchor {
                Anchor::End => Pin::End,
                Anchor::Node(id) => Pin::Node(id),
            });
        }
    }

    /// Global active-layer switch (owner request 2026-11-13): the Layers
    /// window owns it, and every LAYER-subject History Tree window shows
    /// the new layer's graph from its end. Canvas-subject windows (owner
    /// request 2026-12-16) ignore the switch — the canvas's tree is its
    /// own — EXCEPT the MAIN window when the canvas-size row held the
    /// selection: a layer click is an ordinary layer selection again, so
    /// the subject flips back FIRST (owner request 2026-12-17) and the
    /// reset below catches the main window like any layer-subject one.
    /// Every switch also clears the pseudo-row's selection flag (a layer
    /// click always selects a layer — [`App::canvas_row_selected`]).
    pub(super) fn switch_active_layer(&mut self, layer: usize) {
        if layer >= self.layers.count() {
            return;
        }
        self.layers.set_active_layer(layer);
        self.canvas_row_selected = false;
        if let Some(main) = self.tree_views.first_mut()
            && main.subject != TreeSubject::ActiveLayer
        {
            main.subject = TreeSubject::ActiveLayer;
        }
        let generation = self.layers.generation();
        for view in &mut self.tree_views {
            if view.subject != TreeSubject::ActiveLayer {
                continue;
            }
            view.anchor = Anchor::End;
            view.pin = Some(Pin::End);
            view.seen_generation = generation;
            // The whole graph swaps — the tend-left width baseline restarts.
            view.prev_content_width = None;
        }
    }

    /// The canvas-size pseudo-row's single LMB click (owner request
    /// 2026-12-17): the row becomes the Layers window's selection
    /// ([`App::canvas_row_selected`] — the highlight the row paints), the
    /// PAINT-active layer stays untouched (the row can never become a
    /// layer), and the MAIN History Tree window follows the selection:
    /// its subject flips to the canvas's resize-only tree, read from its
    /// end — the same "switch resets every window's scroll" rule a layer
    /// switch follows. Clicking the already-selected row is a no-op (the
    /// subject stays where it is, no scroll reset). The context menu's
    /// "History Tree" item still spawns ADDITIONAL canvas-subject windows
    /// ([`App::open_canvas_tree_window`]) as before; a CLOSED main window
    /// is not auto-opened — the subject is set for when the user opens it
    /// (View ▸ History Tree), the same way a layer click retargets a
    /// closed window.
    pub(super) fn select_canvas_row(&mut self) {
        if self.canvas_row_selected {
            return;
        }
        self.canvas_row_selected = true;
        if let Some(main) = self.tree_views.first_mut()
            && main.subject != TreeSubject::Canvas
        {
            main.subject = TreeSubject::Canvas;
            main.anchor = Anchor::End;
            main.pin = Some(Pin::End);
            main.prev_offset = None;
            main.seen_generation = self.layers.canvas_generation();
            // The whole graph swaps — the tend-left width baseline restarts.
            main.prev_content_width = None;
        }
    }

    /// New / Open dropped the document: follow the (now fresh) end again
    /// — every window, both subjects (the canvas's tree restarted too).
    /// The MAIN window returns to the layer subject and the pseudo-row's
    /// selection clears (owner request 2026-12-17): a fresh document has
    /// no canvas history to show and the fresh stack's single layer is
    /// the selection again.
    pub(super) fn reset_tree_views(&mut self) {
        self.canvas_row_selected = false;
        if let Some(main) = self.tree_views.first_mut() {
            main.subject = TreeSubject::ActiveLayer;
        }
        let generation = self.layers.generation();
        for view in &mut self.tree_views {
            view.anchor = Anchor::End;
            view.pin = Some(Pin::End);
            view.prev_offset = None;
            // The whole graph swaps — the tend-left width baseline restarts.
            view.prev_content_width = None;
            view.seen_generation = match view.subject {
                TreeSubject::ActiveLayer => generation,
                TreeSubject::Canvas => self.layers.canvas_generation(),
            };
        }
    }
}

/// Did the scrollable content grow WIDER than the previous frame (the
/// owner's 2026-12-17 tend-left trigger)? Half a point of slack keeps
/// float jitter (font-rasterized label widths, zoom rounding) from
/// re-snapping the scroll every frame; a shrink and a first frame (no
/// baseline) never snap.
fn content_grew(prev: Option<f32>, next: f32) -> bool {
    prev.is_some_and(|prev| next > prev + 0.5)
}

/// Window content: toolbar (layers, direction, clone, debug remove) plus
/// the scrollable graph. `view` is the caller's local copy — mutations are
/// written back by the caller after the window closes its layout pass.
fn tree_content(app: &mut App, ui: &mut egui::Ui, view: &mut TreeView, request: &mut ViewRequest) {
    ui.set_min_width(200.0);

    // A passive label names the SUBJECT (owner request 2026-11-13: the
    // layer switcher moved out of here; owner request 2026-12-16: the
    // canvas-subject windows name the canvas and its LIVE size).
    match view.subject {
        TreeSubject::ActiveLayer => {
            ui.weak(format!("Layer: {}", app.layers.active_layer_name()));
        }
        TreeSubject::Canvas => {
            let (width, height) = app.layers.canvas_size();
            ui.weak(format!("Canvas: {width} × {height}"));
        }
    }

    // Direction toggle (per window), Clone, debug remove.
    ui.horizontal(|ui| {
        let direction_label = match view.direction {
            Direction::TopDown => "New at bottom",
            Direction::BottomUp => "New at top",
        };
        if ui
            .button(direction_label)
            .on_hover_text("Toggle graph direction")
            .clicked()
        {
            view.direction = match view.direction {
                Direction::TopDown => Direction::BottomUp,
                Direction::BottomUp => Direction::TopDown,
            };
            view.pin = Some(match view.anchor {
                Anchor::End => Pin::End,
                Anchor::Node(id) => Pin::Node(id),
            });
        }
        if ui
            .button("Clone")
            .on_hover_text("Clone this window (keeps the scroll position)")
            .clicked()
        {
            request.clone = true;
        }
        if ui
            .add_enabled(
                match view.subject {
                    TreeSubject::ActiveLayer => app.layers.can_remove_last(),
                    TreeSubject::Canvas => app.layers.canvas_can_remove_last(),
                },
                egui::Button::new("-"),
            )
            .on_hover_text("Remove last action (debug: tests the scroll fallback)")
            .clicked()
        {
            request.remove = true;
        }
    });
    ui.separator();

    // One height for EVERY row (the rails, dots, hit rects and the scroll
    // fallback all divide it): the text line, but never smaller than the
    // row icon plus TREE_ICON_GAP — the rows sit BACK-TO-BACK (paint.rs
    // cancels egui's inter-row spacing), so the row height IS the pitch
    // and two consecutive icons end exactly TREE_ICON_GAP apart (owner
    // request 2026-11-21: the size pass grew the row to icon + 4; the
    // follow-up pins the gap at 0.0625rem instead).
    let row_height = ui
        .text_style_height(&TextStyle::Body)
        .max(tool_icons::TREE_ICON_PT + TREE_ICON_GAP);
    let body_font = ui
        .style()
        .text_styles
        .get(&TextStyle::Body)
        .cloned()
        .unwrap_or_else(|| FontId::proportional(row_height));
    let text_color = ui.visuals().text_color();
    let direction = view.direction;

    // Content changed since the last frame? Then an anchored view may need
    // re-pinning: only changes that SHIFT earlier rows move it — plain
    // appends in the top-down order do not. The SUBJECT's own tree is the
    // change source (owner request 2026-12-16: a canvas window watches the
    // canvas's tree, a layer window the active layer's).
    let (generation, last_change) = match view.subject {
        TreeSubject::ActiveLayer => (app.layers.generation(), app.layers.last_change()),
        TreeSubject::Canvas => (
            app.layers.canvas_generation(),
            app.layers.canvas_last_change(),
        ),
    };
    if view.seen_generation != generation {
        let shifts_rows = match last_change {
            Change::Removed | Change::Reset => true,
            Change::Added => direction == Direction::BottomUp,
            Change::Moved => false,
        };
        if shifts_rows && let Anchor::Node(id) = view.anchor {
            view.pin = Some(Pin::Node(id));
        }
        view.seen_generation = generation;
    }

    let layout = match view.subject {
        TreeSubject::ActiveLayer => app.layers.layout(),
        TreeSubject::Canvas => app.layers.canvas_layout(),
    };
    let mut rows = layout.rows.clone();
    if direction == Direction::BottomUp {
        rows.reverse();
    }

    let pin = view.pin.take();
    let metrics = GraphMetrics {
        spans: &layout.spans,
        row_height,
        body_font,
        text_color,
    };

    // ---- scroll pins + the horizontal tend-left (owner's 2026-12-17
    // cosmetic round) ----
    // The pin itself is built inside the graph's pass (paint.rs,
    // `pin_target_rect`): egui's Response::scroll_to_me_animation applies
    // ONE align to BOTH scroll axes, so the old pin dragged the horizontal
    // scroll along — every Pin::End in the default top-down direction
    // (Align::Max) threw the viewport hard RIGHT, out of the graph gutter
    // — the owner's "everything is shifted right and the node dots are
    // invisible, you have to jerk the scrollbar". The pin's target rect
    // now spans the VIEWPORT width on X (the delta lands at offset 0 —
    // tend left) and the pinned row / the whole content on Y (the exact
    // old landing, reserve included). The ScrollArea builder below
    // carries only the WIDTH-GROWTH snap (the one-shot `snap_x_left` — a
    // wider graph pulls the scroll back to the left edge next frame): a
    // begin-time offset of 0 is always valid — no clamp, no blank frame.
    let mut scroll = egui::ScrollArea::both()
        .id_salt(view.id.with("scroll"))
        .max_height(TREE_MAX_HEIGHT)
        .auto_shrink([false, true])
        // Top-down: following the end means following the bottom edge.
        .stick_to_bottom(direction == Direction::TopDown);
    if view.snap_x_left {
        // TEND LEFT (owner request 2026-12-17): a wider graph must land on
        // the LEFT edge — the node dots hug the left (the gutter's lane 0,
        // paint.rs `lane_x`), so the dots stay visible without jerking the
        // scrollbar.
        //
        // OWNER'S MARK (2026-12-17): maybe some day the graph MIRRORS and
        // the node dots move to the RIGHT side — when that feature lands,
        // this default must follow the dots (tend RIGHT), and the pin's
        // X landing in paint.rs must re-aim with it.
        scroll = scroll.horizontal_scroll_offset(0.0);
        view.snap_x_left = false;
    }
    // Horizontal scrolling (owner request 2026-11-13): deep branch trees
    // grow to the right, the viewport follows on demand. A dot click comes
    // back as the painter's return value and lands in the request.
    let out = scroll.show(ui, |ui| {
        paint_graph(
            app,
            ui,
            &rows,
            direction,
            &metrics,
            pin,
            view.id,
            // The row lookups follow the SUBJECT (owner request
            // 2026-12-17 fix): canvas rows read the canvas tree.
            view.subject == TreeSubject::Canvas,
        )
    });
    let (clicked, content_width) = out.inner;
    if let Some(id) = clicked {
        request.jump = Some(id);
    }

    // ---- scroll bookkeeping (after the layout pass) ----
    let offset = out.state.clamped_offset().y;
    let max_scroll = (out.content_size.y - out.inner_rect.height()).max(0.0);
    let at_end = match direction {
        Direction::TopDown => offset >= max_scroll - 0.5,
        Direction::BottomUp => offset <= 0.5,
    };
    // A pin moved the offset programmatically this frame — never read that
    // as a user scroll.
    let user_scrolled = pin.is_none()
        && view
            .prev_offset
            .is_some_and(|prev| (prev - offset).abs() > 0.5);
    if at_end {
        // Sitting at the end of the graph (where the canvas state is):
        // keep following it when new actions appear.
        view.anchor = Anchor::End;
    } else if user_scrolled && !rows.is_empty() {
        // Scrolled somewhere into the tree: pin to the node at the top
        // edge of the viewport.
        let index = ((offset / row_height).floor() as usize).min(rows.len() - 1);
        view.anchor = rows
            .get(index)
            .map(|row| Anchor::Node(row.id))
            .unwrap_or(Anchor::End);
    }
    view.prev_offset = Some(offset);
    view.at_end = at_end;

    // TEND LEFT when the scrollable graph GROWS WIDER (owner request
    // 2026-12-17): a newly appended wider row or a fresh side lane must
    // never drag the viewport rightward — the next frame snaps the
    // horizontal scroll back to the left edge, where the node dots live
    // (see the tend-left note and the owner's right-dots mark above). A
    // pin frame already reset the offset this frame; the user's own
    // horizontal position survives when nothing grows. The dots' side is
    // a paint.rs layout fact (`lane_x` grows rightward from the gutter's
    // left edge); if that ever flips, flip this rule with it.
    if pin.is_none() && content_grew(view.prev_content_width, content_width) {
        view.snap_x_left = true;
    }
    view.prev_content_width = Some(content_width);
}

#[cfg(test)]
mod tests;
