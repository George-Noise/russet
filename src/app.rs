//! `app.rs` is the orchestrator: all shared state (`App`), the frame flow,
//! undo/redo, the canvas widget and the texture sync. Cohesive subsystems
//! live in child modules (they can access `App`'s private fields):
//!   [`camera`]    — §3.4: canvas rect, zoom (Paint.NET-style steps), pan
//!                   (wheel, mouse drag, WASD, and the multi-touch
//!                   `TouchGesture` — pan + pinch zoom, owner requests
//!                   2026-11-25/2026-11-26)
//!   [`dialogs`]   — §3.7/§3.8: New / Resize Canvas / unsaved-changes / Error
//!                   + the startup "Edit last screenshot?" prompt (§3.15,
//!                   owner request 2026-12-21: the modal, the default-focus
//!                   Yes, Enter/Esc answering)
//!   [`document`]  — owner request 2026-11-13: document lifecycle — New/
//!                   Open/Save, the unsaved-changes gate, the window title
//!   [`input`]     — owner request 2026-11-13: hotkeys (§3.9), freehand
//!                   strokes, Eyedropper picking
//!   [`launch`]    — owner request 2026-11-17: the native launch arguments
//!                   (--primary/--secondary color wells, --tool,
//!                   --canvas-size, --help); parsed in `app/launch.rs`,
//!                   applied by `build`; the web build takes no arguments
//!   [`layers`]    — owner request 2026-11-13: REAL layers + per-layer PNG
//!                   snapshot history (the model, in `crate::layers`)
//!   [`layers_window`] — owner request 2026-11-13: the "Layers" window
//!                   (select/rename/visibility/reorder/delete-with-confirm);
//!                   2026-12-11 rework: per-layer letterboxed thumbnails
//!                   (uniform row heights), the bottom toolbar (+/×/▲▼ for
//!                   the ACTIVE layer), left-drag reordering, the RMB
//!                   context menu
//!   [`mcp`]       — owner request 2026-11-12, feature `mcp`: the stdio
//!                   MCP server (compiled out without the feature)
//!   [`menu`]      — owner request 2026-11-13: the top menu bar (§3.1)
//!   [`tool_icons`] — owner request 2026-11-18: the Tools window's ICON
//!                   buttons + the Shape panel's four button icons (owner
//!                   request 2026-11-20) — the tiny-skia atlas + the
//!                   Eyedropper's pipette cursor; the icon drawings live in
//!                   the child `tool_icons/draw` (the 2026-11-19 split)
//!   [`tool_log`]  — owner request 2026-11-10: the "Tool Log" window (the
//!                   read-only action log, named "History" until 2026-11-13)
//!                   — both were `app/panels.rs` until the 2026-11-17 split
//!   [`mouse_side`] — owner request 2026-11-23: the Mouse4/Mouse5
//!                   Undo/Redo setting (SPEC §3.9 + §3.14) — the persisted
//!                   Ask/Always/Never mode, the first-press ask modal, the
//!                   press routing; the app's ONE saved setting (via
//!                   `App::save`)
//!   [`placement`] — §3.11: floating-window edge anchoring + resize repositioning
//!   [`preview`]   — owner request 2026-11-10: Line/Curve/Shape tools
//!                   (press–drag–release and polyline gestures, overlay
//!                   preview, commit)
//!   [`save_dialog`] — owner request 2026-11-19: the "Save Image" dialog
//!                   BOTH Save and Save As open — the format radio (PNG/
//!                   JPEG), the file name, the JPEG quality, the native
//!                   folder row; the save glue lives in [`document`]
//!   [`scenarios`] — owner request 2026-11-17: the OWNER-LOCKED whole-app
//!                   scenario suite (tests only — the automated counterpart
//!                   of the owner's manual resize × history walkthrough;
//!                   edit it ONLY with the owner's permission)
//!   [`settings_window`] — owner request 2026-11-23: the "Settings" window
//!                   (SPEC §3.14, opened from the menu bar's Settings
//!                   menu) — the settings list with their descriptions;
//!                   currently ONE dropdown: the Mouse4/Mouse5 choice
//!   [`text_tool`] — owner request 2026-11-10: the Text tool input window
//!   [`tree_window`] — owner request 2026-11-12: the visual "History Tree"
//!                   windows (git-style graph per layer, node-dot click
//!                   switches the canvas, clones, anchored scrolling); the
//!                   model lives in `history_tree`. Since the 2026-12-16
//!                   size model the windows also carry the CANVAS subject:
//!                   the size pseudo-layer's personal, resize-only tree,
//!                   spawned from the Layers window's canvas-size row — a
//!                   dot click there jumps the canvas size and touches no
//!                   layer.
//!   [`windows`]   — §3.2/§3.3: the floating "Tools" and "Palette" windows
//!                   (the palette half — the color wells, egui's picker
//!                   popup and the hex field — lives in the child
//!                   `windows/palette_window.rs`, the owner-approved
//!                   2026-11-19 file-guard split, pure code motion)
//!
//! Keep new subsystems as child modules instead of growing this file.

// The save dialog's folder state (`save_dir`) exists on BOTH platforms —
// the folder row is hidden at runtime on web (`file_io::FOLDER_PICKING_
// SUPPORTED`), so the shared dialog code compiles unchanged.
use std::collections::HashSet;
use std::path::PathBuf;

use eframe::egui::{self, Color32, PointerButton, Pos2, Rect, Sense, Vec2};

use crate::canvas::Canvas;
use crate::file_io::{FileTask, SaveFormat};
use crate::history::ActionLog;
use crate::history_tree::{ActionKind, NodeId, ResizeAnchor, ResizeFilter, ResizeMode};
use crate::layers::LayerStack;
use crate::tools::{PencilTrail, SmoothStroke, StrokeWet, Tool, ToolState};

mod camera;
mod clipboard;
mod dialogs;
mod document;
mod input;
pub(crate) mod launch;
mod layers_window;
#[cfg(all(feature = "mcp", not(target_arch = "wasm32")))]
mod mcp;
// TEMPORARY fill/wand flood benchmark (owner request 2026-11-23): the same
// feature pattern as `mcp` — the DEFAULT build compiles NONE of it, the
// gates never run it, and at runtime it needs the owner's explicit
// permission env (see the module doc for the rule).
#[cfg(feature = "fill-bench")]
pub mod fill_bench;
mod menu;
mod mouse_side;
mod placement;
mod preview;
mod save_dialog;
mod scenarios;
mod selection;
mod settings_window;
mod text_tool;
mod tool_icons;
mod tool_log;
mod tree_window;
mod windows;

use self::document::{MAX_CANVAS, MIN_CANVAS, NEW_HEIGHT, NEW_WIDTH, PendingAction};
use self::launch::LaunchConfig;
use self::placement::{
    AxisAnchor, TOOLS_FIRST_OPEN_RATIO, ToolSettingsPlacement, WindowAnchor, WindowPlacement,
};
use self::preview::PreviewState;
use self::selection::{PasteDrag, SelectGesture};
use self::text_tool::TextEditState;
use self::tree_window::TreeView;

/// Canvas texture at integer zoom (100%..=800%): the canvas rect is snapped
/// to the physical pixel grid, so each texel covers an exact whole number of
/// physical pixels and point magnification is perfectly crisp (like
/// Paint.NET at 100/200/300%).
const CANVAS_TEXTURE_CRISP: egui::TextureOptions = egui::TextureOptions {
    magnification: egui::TextureFilter::Nearest,
    minification: egui::TextureFilter::Linear,
    wrap_mode: egui::TextureWrapMode::ClampToEdge,
    mipmap_mode: Some(egui::TextureFilter::Linear),
};

/// Canvas texture otherwise (non-integer zoom, and zoomed out below 100%):
/// smooth bilinear/trilinear sampling, no dropped texel rows/columns.
const CANVAS_TEXTURE_SMOOTH: egui::TextureOptions = egui::TextureOptions {
    magnification: egui::TextureFilter::Linear,
    minification: egui::TextureFilter::Linear,
    wrap_mode: egui::TextureWrapMode::ClampToEdge,
    mipmap_mode: Some(egui::TextureFilter::Linear),
};

/// The zoom % label's font size — `draw_canvas` paints the label with this
/// in the canvas panel's bottom-right corner. The Layers window's first-open
/// lift derives from the label's PAINTED galley rect
/// ([`App::zoom_label_rect`]), so the label's geometry lives in named
/// constants shared with `app::placement` instead of two call sites
/// guessing at each other.
const ZOOM_LABEL_FONT_SIZE: f32 = 12.0;
/// The zoom % label's inset from the panel's bottom-right corner, RIGHT
/// side. `ZOOM_LABEL_INSET_BOTTOM` below is the load-bearing half: it is
/// also the breathing room the Layers window's first-open lift keeps ABOVE
/// the label (owner request 2026-12-16).
const ZOOM_LABEL_INSET_RIGHT: f32 = 8.0;
/// The zoom % label's inset from the panel's bottom-right corner, BOTTOM
/// side: the label's galley bottom sits this far above the panel edge, and
/// the Layers window's first-open bottom edge keeps the SAME distance to
/// the label's galley top ([`app::placement::layers_first_open_lift`]) —
/// the label gets the same breathing room above (to the window) as below
/// (to the screen edge; owner request 2026-12-16).
const ZOOM_LABEL_INSET_BOTTOM: f32 = 6.0;

const MIN_ZOOM: f32 = 0.1;
const MAX_ZOOM: f32 = 8.0;
const ZOOM_STEP_FACTOR: f32 = 1.12;
const ZOOM_SNAP_RATIO: f32 = 0.06;
/// One physical wheel notch pans a FIXED 15 pt on EVERY platform (F12
/// variant B, owner pick 2026-11-16, INTERIM — not the final design; see
/// `app/camera/zoom.rs::wheel_notches` for the unit → notch conversion). The
/// value folds in F11 (owner: wheel pan ×5, calibrated on Windows — the
/// pre-F12 Windows notch was ±1 line × `SCROLL_PAN_SPEED` 3.0 = ±3 pt, and
/// 3.0 × 5 = 15.0). Plain-wheel vertical and Shift+wheel horizontal alike.
/// The feel check is V23 (DEBTS-verification.md); the interim calibration
/// may be retuned from `--features diagnostics` wheel logs.
const WHEEL_NOTCH_PAN: f32 = 15.0;
/// WASD pans the viewport continuously (§3.4): screen-space speed in
/// logical points per second, applied while a pan key is held (owner-tuned;
/// crossing a 1080p-height main window takes ~1.8 s).
const KEY_PAN_SPEED: f32 = 600.0;

pub struct App {
    ctx: egui::Context,
    /// The COMPOSITE display buffer: the visible layers blended into one
    /// premultiplied pixmap (kept in sync by `composite_dirty` /
    /// `refresh_composite`); feeds the texture, the Eyedropper and Save.
    canvas: Canvas,
    canvas_tex: egui::TextureHandle,
    checker_tex: egui::TextureHandle,
    /// The frozen layers' plan state ([`preview::LineLayers`]): the split
    /// plan, the junction specs and the cached rasters. `None` = no
    /// pending polyline, the split doesn't apply (translucent ink, a
    /// collapsed tail), or the plan moved and the next frame rebuilds.
    line_layers: Option<preview::LineLayers>,
    /// The wet-display state of a pending preview gesture
    /// ([`preview::WetPreview`], 2026-12-21 — the F27 payment): the
    /// active layer's plane view + the rect bookkeeping of what the
    /// display currently shows wet. `None` = no pending gesture, nothing
    /// displayed wet.
    wet: Option<preview::WetPreview>,
    tools: ToolState,
    /// The tool active on the previous frame: switching it cancels any
    /// pending preview gesture or text entry (see `draw_canvas`).
    last_tool: Tool,
    /// REAL layers with per-layer PNG-snapshot history (owner request
    /// 2026-11-13) — model in `crate::layers`, windows in `app/layers_window.rs`
    /// (Layers) and `app/tree_window.rs` (History Tree).
    layers: LayerStack,
    /// MCP stdio server (owner request 2026-11-12, feature `mcp`): events
    /// from the reader thread are polled at the top of every frame and
    /// executed against this state. Compiled out without the feature.
    #[cfg(all(feature = "mcp", not(target_arch = "wasm32")))]
    mcp: Option<mcp::McpServer>,
    zoom: f32,
    pan: Vec2,
    /// The W/A/S/D combo latch ([`camera::PanKeyLatch`]): a letter pressed
    /// under an accelerator (the Ctrl+A / Ctrl+S / Ctrl+Shift+S tail) pans
    /// nothing until the letter is released — owner bug report 2026-11-24.
    /// Updated from the frame's raw key events in `camera/pan.rs::handle_key_pan`.
    pan_key_latch: camera::PanKeyLatch,
    /// The multi-touch gesture session ([`camera::TouchGesture`], owner
    /// requests 2026-11-25/2026-11-26): while a two-plus-finger gesture is
    /// underway the frame pans by the touches' average movement AND
    /// pinch-zooms by the touches' spreading ratio (anchored at the
    /// gesture's center); the SECOND finger's landing frame (the raw Touch
    /// stream's 1→2 id transition — whatever frame the finger actually
    /// lands in, the gesture's seeding is never the trigger) fires the
    /// takeover below and poisons the session, which then stays
    /// "panning" until the last finger lifts. Updated in
    /// `camera/touch.rs::handle_touch_gesture`.
    touch_gesture: camera::TouchGesture,
    /// The ROLLING touch-session BASELINE for the gesture takeover (owner
    /// bug reports 2026-11-26, three passes — the last: "no new node should
    /// happen at all on web smartphones during a two-finger pan/zoom"):
    /// the active layer + its history head + the Tool Log length, latched
    /// at every QUIET pass and at every FRESH primary press with no touches
    /// down (`camera/touch.rs::handle_touch_gesture` — the web pipeline runs a
    /// tap's first press in its OWN pass, before any touch exists, so the
    /// latch must precede that press's dispatch to cover instant tools:
    /// a Fill records its node in the press pass). When the SECOND finger
    /// lands (the raw Touch stream's 1→2 transition),
    /// `input/touch_takeover.rs` reverts the active layer to this
    /// baseline — REMOVING the session's nodes, restoring the baseline
    /// snapshot and truncating the log back, leaving no fork behind.
    touch_baseline: Option<(usize, Option<NodeId>, usize)>,
    /// The session's STARTUP smartphone latch (owner request 2026-11-26,
    /// amending the 2026-11-25 compact rules): `is_smartphone_viewport`
    /// evaluated exactly ONCE, on the session's FIRST frame
    /// ([`Self::latch_smartphone_session`]), and frozen for the whole
    /// session — a phone ROTATION never revisits the decision. The
    /// compact rules key on the frozen value: every floating window's
    /// first-open edge gap is FLUSH 0 on a phone (see SPEC §3.11). The
    /// Tool Log's hidden-at-start USED to be a phone-only rule too —
    /// since the owner request 2026-12-16 it is the GLOBAL default
    /// (`history_window_open` starts false on every platform), so the
    /// latch no longer touches it. Native builds latch `false` by
    /// construction (the check's wasm half is a `cfg!` in `main.rs`).
    smartphone_session: Option<bool>,
    is_stroking: bool,
    /// Smoothed-stroke emission window (owner request 2026-11-19): the
    /// midpoint-quadratic window every coalesced pointer move of the
    /// frame feeds; the frame's pieces rasterize in one batch. Model in
    /// `tools::smooth`, gesture in [`input`].
    stroke_smooth: SmoothStroke,
    /// The pencil's drifting pen (owner request 2026-11-20): the exact
    /// float pen position + the last plotted pixel, carried across pieces
    /// and frames. The carried fractional phase keeps the 1 px staircase
    /// even and identical no matter how the pointer stream is batched per
    /// frame; the dedupe keeps translucent colors single-blended at the
    /// joints. State in `tools::smooth`, gesture in [`input`].
    stroke_trail: PencilTrail,
    stroke_button: Option<PointerButton>,
    /// The rasterized tool-icon atlas ([`tool_icons`]; owner request
    /// 2026-11-18): built once per scale/theme change, otherwise the Tools
    /// window only blits the cached textures and the Eyedropper reuses the
    /// pipette icon as its canvas cursor.
    tool_icons: Option<tool_icons::Atlas>,
    tools_window_open: bool,
    palette_window_open: bool,
    /// The Tool Log window's visibility (View ▸ Tool Log). Starts FALSE on
    /// EVERY platform (owner request 2026-12-16, the former smartphone-only
    /// compact rule made global): the window stays closed at startup, the
    /// View checkbox stays the user's own lever to open it, and the log
    /// itself keeps recording underneath either way. The window's own ✕
    /// button writes back through `tool_log.rs`.
    history_window_open: bool,
    layers_window_open: bool,
    /// Pending "delete layer?" confirmation ([`layers_window`]): the index to
    /// remove once the user confirms.
    layer_delete_confirm: Option<usize>,
    /// In-place layer rename ([`layers_window`]): (index, current buffer); the
    /// TextEdit lives in the Layers window rows.
    layer_rename: Option<(usize, String)>,
    /// The Layers window's selection sits on the canvas-size PSEUDO-ROW
    /// (owner request 2026-12-17): a single LMB click on the pinned row
    /// highlights it like a layer row and retargets the history
    /// machinery — the MAIN History Tree window shows the canvas's
    /// resize-only tree, and undo/redo ([`App::undo`]/[`App::redo`], the
    /// hotkeys, the Edit menu, Mouse4/Mouse5) step the CANVAS tree
    /// instead of the active layer's. The PAINT-active layer is
    /// untouched (the row can never become one — a drawing gesture keeps
    /// writing the layer that was active before the click), and any
    /// layer-row click ([`App::switch_active_layer`]) clears the flag.
    /// While the flag holds, the active layer's row paints the SECONDARY
    /// still-drawable fill ([`layers_window::row_paint::drawable_row_fill`]
    /// — the selection fill at half alpha, owner request 2026-12-17) so
    /// the "still drawable" state stays visible.
    canvas_row_selected: bool,
    /// In-flight left-button drag of a Layers-window row ([`layers_window`],
    /// owner request 2026-12-11): the dragged layer's CURRENT stack index
    /// (it follows every live reorder) + whether any reorder applied (one
    /// "Layer moved" Tool Log row per drag, pushed at the drag's end).
    layer_drag: Option<layers_window::LayerDrag>,
    /// Cached Layers-window row thumbnails ([`layers_window`], owner request
    /// 2026-12-11): one slot per stack index, keyed by the layer's own
    /// (width, height, head node id) — node ids are document-wide unique, so
    /// an equal key IS equal pixels; a different key rebuilds the texture
    /// in place.
    layer_thumbs: Vec<Option<layers_window::LayerThumb>>,
    /// The Layers window shows the ARCHIVE view instead of the layer list
    /// (owner request 2026-12-28): the toggle button's state. Session UI
    /// state — a New/Open resets it (the fresh document has an empty
    /// archive; the view would show stale rows).
    layers_archive_mode: bool,
    /// The archive view's multi-selection (owner request 2026-12-28):
    /// ARCHIVE indices, unordered. Cleared whenever the archive changes
    /// (restore/delete shift the indices), on a view flip and on a
    /// document rebuild.
    layers_archive_selected: HashSet<usize>,
    /// Cached ARCHIVE-row thumbnails (owner request 2026-12-28): one slot
    /// per archive index, the same keying as [`Self::layer_thumbs`] — the
    /// archived pixels never change, so the keys are stable.
    layer_arch_thumbs: Vec<Option<layers_window::LayerThumb>>,
    /// THIS frame's rendered Layers-window row rects, display order (top
    /// layer first) ([`layers_window`]): the post-pass drag-reorder step
    /// reads them ([`layers_window::App::layers_drag_update`]); rebuilt
    /// every frame the window body renders.
    layer_row_rects: Vec<Rect>,
    /// The Layers list's scroll viewport (the content clip rect) of THIS
    /// frame ([`layers_window`]): the live drag's edge autoscroll reads
    /// it in the post-pass update ([`layers_window::App::layers_drag_update`]);
    /// `None` while the window is closed.
    layer_list_viewport: Option<Rect>,
    /// The edge-autoscroll step of a live Layers drag (owner request
    /// 2026-12-15), decided in the post-pass update and applied by the
    /// NEXT frame's scroll closure ([`layers_window`]); positive = the
    /// content moves down (scroll up). Zero when no drag is live.
    layer_drag_scroll: f32,
    /// The user has resized the Layers window's height at least once
    /// (owner request 2026-12-15): until then the list hugs its content
    /// (min(content, 5.5 rows, ½ screen)); afterwards the list FILLS the
    /// window the user sized. Session-lifetime — a restart returns the
    /// window to the auto-hug (egui's own resize state resets with it).
    layers_height_user_set: bool,
    /// The Layers window's BELOW-SCROLL height RESERVE, measured the
    /// previous frame (owner bug report 2026-12-15): the user-mode list
    /// viewport caps itself at the offered height MINUS this reserve — an
    /// unbounded viewport is remeasured by egui's `Resize` as a taller
    /// content every frame and the window grows forever (the
    /// re-expansion bug). Since the canvas-size pseudo-row moved OUT of
    /// the scroll (owner request 2026-12-16) the reserve covers
    /// EVERYTHING below the list: the pinned canvas row, the toolbar and
    /// their spacing. `None` until the first draw measured it.
    layer_below_scroll_reserve: Option<f32>,
    /// A live HEIGHT-resize drag of the Layers window (owner bug report
    /// 2026-12-15, [`layers_window::LayerHeightDrag`]): the dragged edge
    /// plus the drag-start top/bottom — the pivot correction's latch.
    /// `None` while no height drag is live.
    layer_height_drag: Option<layers_window::LayerHeightDrag>,
    /// The `--atlas-test` diagnostic (owner request 2026-11-21): paint a
    /// static 1 px black-and-white speckle ring on the outer edge of every
    /// atlas picture (`tool_icons::paint_debug_border`) — the owner's tool
    /// for measuring the icon's inset inside its picture.
    atlas_test: bool,
    /// Visual "History Tree" windows (owner request 2026-11-12): view 0 is
    /// the main window (shown while this flag is set), the rest are clones.
    tree_window_open: bool,
    tree_views: Vec<TreeView>,
    /// How many clone windows have been created so far (id + cascade base).
    tree_clones: usize,
    /// The ONE stroke color captured at stroke START, recorded as one
    /// visual node when the gesture completes
    /// (`tree_window`/`history_tree`; owner request 2026-11-13: a stroke
    /// has a single color, no primary/secondary pair).
    stroke_paint: Option<Color32>,
    /// The tool frozen at stroke start — one gesture is one node of one
    /// tool. A hotkey switching the tool mid-drag must not re-rasterize the
    /// remaining pieces with the new tool (and the wet layer bakes the
    /// gesture's blend and color in); the release records THIS tool.
    stroke_tool: Option<Tool>,
    /// The brush/eraser gesture's wet layer (owner bug fix 2026-11-23):
    /// the whole stroke's coverage accumulates at full alpha and the
    /// active layer is recomposited once per changed region
    /// ([`tools::StrokeWet`]), so a translucent color cannot double-blend
    /// at the frame joints. `None` for the pencil (the trail's dedupe is
    /// its translucency guard) and outside gestures.
    stroke_wet: Option<StrokeWet>,
    /// Whether the freehand gesture in flight WROTE at least one pixel of
    /// the active layer (owner request 2026-12-05: a gesture that changes
    /// nothing — a stray press outside the canvas, a stroke fully outside
    /// the selection — records no history node and no Tool Log row). Set
    /// by the paint tails when their rasterizer reports a write, consumed
    /// by the release's commit, cleared with the gesture state.
    stroke_painted: bool,
    /// §3.11 placement state of the four floating windows (owner request
    /// 2026-11-11 added the Tool Log/Layers pair); the Tools one also carries
    /// the one-shot §3.2 first-open vertical ratio (40%/60%).
    tools_placement: WindowPlacement,
    /// Magnetized tool-settings panel (owner request 2026-11-17): the
    /// panel's last drawn size, feeding the below/above flip and the edge
    /// alignment of its next frame; state and math in [`placement`].
    tool_settings_placement: ToolSettingsPlacement,
    palette_placement: WindowPlacement,
    history_placement: WindowPlacement,
    layers_placement: WindowPlacement,
    /// Pending gesture of the Line/Shape preview tools (owner request
    /// 2026-11-10); interaction and commits live in [`preview`].
    preview: PreviewState,
    /// The selection (owner request 2026-11-20): regions + the derived
    /// pixel truth and boundary loops. The pure domain is
    /// [`crate::selection`], the gestures and the ops in [`selection`].
    /// DOCUMENT state, not history: cleared on New/Open/resize/crop.
    selection: crate::selection::Selection,
    /// The selection mask SNAPSHOT of the freehand gesture in flight (owner
    /// request 2026-11-21: a selection confines every painting tool). Built
    /// once at stroke start — the selection cannot change while the pointer
    /// drags a stroke (the OPS buttons need Select active) — and cleared
    /// with the gesture; `None` = no selection, no clipping.
    stroke_clip: Option<crate::selection::Mask>,
    /// The in-app clipboard (owner request 2026-11-20): the last copied or
    /// cut pixels of the ACTIVE layer, mask-shaped. Not the OS image
    /// clipboard; survives document switches.
    clipboard: Option<tiny_skia::Pixmap>,
    /// The token the LAST copy/cut wrote into the system clipboard (owner
    /// request 2026-12-23, the F18 OS-interop half): a random
    /// 16-character string minted per copy (app/clipboard.rs); the paste
    /// decision compares the OS clipboard's text against it — a match
    /// means "our content" and the in-app clipboard's piece floats. The
    /// system clipboard carries ONLY the string, never the pixels.
    clipboard_token: Option<String>,
    /// The OS-clipboard bridge (owner request 2026-12-23, the F18
    /// OS-interop half; `file_io/clipboard.rs`): the one arboard handle
    /// (native) or the quiet stub (web — the tests' `disabled()` bridge
    /// too) that reads the system clipboard on paste. The token WRITE
    /// rides egui's own `copy_text` (egui-winit's clipboard), not this.
    os_clipboard: crate::file_io::OsClipboard,
    /// The "Paste Image" question's pending piece (owner request
    /// 2026-12-23): an OS-clipboard image LARGER than the canvas in
    /// either axis parks here while the modal asks — scale down to fit,
    /// keep full size (the overflow clips at the stamp), or cancel;
    /// [`clipboard`](clipboard) owns the answers, [`dialogs`] the
    /// window. A document reset clears it (the canvas it was sized
    /// against is gone).
    pending_paste_image: Option<tiny_skia::Pixmap>,
    /// Pending gesture of the Select tool (owner request 2026-11-20); the
    /// region drags, the move lift/restore and the ops live in [`selection`].
    select_gesture: SelectGesture,
    /// The pending paste (owner request 2026-12-22, the DEBTS-functional
    /// F18 half): the clipboard's piece floats ABOVE the canvas — nothing
    /// is stamped until the user places it (a drag inside the piece, any
    /// canvas press, or Enter commits; Esc, a pan, a tool switch or a
    /// document reset discards it). Seeded by `paste_clipboard`; the
    /// interaction, the commit and the cancel live in
    /// [`selection::paste_drag`], the rendering in [`selection::overlay`].
    paste_drag: Option<PasteDrag>,
    /// Pending text entry of the Text tool (owner request 2026-11-10);
    /// the input window and commit live in [`text_tool`].
    text_edit: Option<TextEditState>,
    /// Read-only action log behind the "Tool Log" window (owner request
    /// 2026-11-10; the window was named "History" until 2026-11-13).
    action_log: ActionLog,
    last_panel_rect: Rect,
    /// `ctx.content_rect()` of the previous frame; a change means the main
    /// window was resized and floating windows must be re-proportioned.
    last_content_rect: Option<Rect>,
    /// The zoom % label's galley rect AS PAINTED THIS FRAME (`draw_canvas`
    /// runs before the windows render, so the same-frame rect is already
    /// stored when `layers_window` builds its first-open `default_pos`):
    /// the Layers window's first-open lift reads it so the label keeps the
    /// same breathing room above (to the window) as below (to the panel
    /// edge; owner request 2026-12-16 — see
    /// `placement::layers_first_open_lift`). `None` only before the
    /// canvas's first painted frame (the lift falls back to its former
    /// static value then).
    zoom_label_rect: Option<Rect>,
    #[cfg(not(target_arch = "wasm32"))]
    current_path: Option<PathBuf>,
    /// The ONE in-flight file task (F21, owner pick of variant A
    /// 2026-11-21): the Open picker (both platforms), the Save download
    /// (web) or the native folder pick of the Save dialog. The blocking
    /// rfd call runs on the task's worker thread — the UI loop never
    /// stops; [`document::poll_file_task`] consumes the result per frame.
    /// The slot doubles as the SINGLE-DIALOG GUARD: while `Some`, every
    /// new picker request is rejected (the first chooser keeps the
    /// screen; the Open menu item and the Save dialog's Browse… button
    /// gray while it lasts). `None` = nothing in flight: polling is one
    /// option check, no threads or channels exist.
    file_task: Option<FileTask>,
    /// The Save click that opened the native folder picker continues once
    /// the pick answers with a folder (the pre-F21 one-click save; F21).
    /// Cleared whenever ANY task resolves — the continuation belongs to
    /// its own pick only.
    save_after_folder_pick: bool,
    display_name: String,
    dirty: bool,
    show_new_dialog: bool,
    new_width: f32,
    new_height: f32,
    show_resize_dialog: bool,
    resize_width: f32,
    resize_height: f32,
    /// Resize-dialog choices that outlive the open dialog (owner request
    /// 2026-11-17): the mode (Canvas / Image), the resampling filter of
    /// the Image mode and the Image mode's aspect-ratio lock. Defaults
    /// are (re)set on every open. The Canvas mode's 3×3 anchor is BACK
    /// (owner request 2026-12-16: "сетка 3×3-якорей очень даже нужна при
    /// resize" — the same-day restoration after the size model's rework
    /// had dropped it): it decides where the canvas rect sits over the
    /// content plane; the layers' pixels never move. Default center, the
    /// Paint.NET convention and the pre-rework default.
    resize_mode: ResizeMode,
    resize_anchor: ResizeAnchor,
    resize_filter: ResizeFilter,
    resize_aspect: bool,
    /// "Save Image" dialog state (owner request 2026-11-19; dialog in
    /// [`save_dialog`], glue in [`document`]): the raw file name (the
    /// extension comes from the chosen format), the format radio — the
    /// PNG/JPEG choice lives IN the dialog — the per-format encoding knob
    /// (the PNG compression 0..=9, the JPEG quality 1..=100; both kept
    /// across opens) and the folder picked with the dialog's Browse…
    /// button (the document's own folder prefills it; the row is HIDDEN on
    /// web — the browser owns the download location — but the field stays
    /// on both platforms so the shared dialog code compiles unchanged).
    show_save_dialog: bool,
    save_file_name: String,
    save_format: SaveFormat,
    save_quality: u8,
    save_png_compression: u8,
    save_dir: Option<PathBuf>,
    pending_action: Option<PendingAction>,
    error_popup: Option<String>,
    show_about: bool,
    window_title: String,
    /// The menu-bar theme switcher's choice (owner request 2026-11-18):
    /// Dark, Light or System (the OS preference — the default). The
    /// PREFERENCE is stored (egui's `ThemePreference`); `ctx.theme()`
    /// resolves it to the active `Theme` for the icon atlas.
    /// Applied through [`App::apply_theme`], which is also the MCP
    /// `set_theme` tool's code path.
    theme: egui::ThemePreference,
    /// The Mouse4/Mouse5 Undo/Redo setting (owner request 2026-11-23,
    /// SPEC §3.9 + §3.14): the persisted Ask/Always/Never mode (the
    /// app's ONE saved setting — loaded in `new_with`, written in
    /// `save`) plus the ask modal's open flag. State machine, press
    /// routing and the dialog in [`mouse_side`].
    mouse_side: mouse_side::MouseSideButtons,
    /// The "Settings" window (owner request 2026-11-23, SPEC §3.14):
    /// opened from the menu bar's Settings menu; the window itself and
    /// its one dropdown live in [`settings_window`].
    settings_window_open: bool,
    /// The STARTUP PROMPT's screenshot (owner request 2026-12-21, SPEC
    /// §3.15): the path of an image written within the last minute before
    /// the app opened, found ONCE by the Windows probe at launch
    /// (`file_io::find_recent_screenshot` in `new_with` — Linux/macOS are
    /// the recorded debt F29, the non-Windows stub answers None there).
    /// `None` = nothing fresh (or a non-Windows platform): no prompt.
    /// Answering consumes the option — Yes hands the path to
    /// `open_startup_prompt` (the file-task slot), No/✕/Esc just clears
    /// it. `startup_prompt_dialog` (in [`dialogs`]) renders the question.
    startup_prompt: Option<PathBuf>,
    /// Whether the startup prompt's YES button has already received its
    /// one-time keyboard focus (owner request 2026-12-21: the default
    /// focus sits on Yes, so Enter answers Yes): the request fires on the
    /// prompt's FIRST rendered frame only — a permanent re-request would
    /// pin the focus and make Tab-to-No unreachable. Consuming Enter/Esc
    /// happens in the dialog itself; the §3.9 hotkey ladder stands down
    /// while the prompt is open (`input/hotkeys.rs`).
    startup_prompt_focus_done: bool,
}

/// The transparency checkerboard under the canvas (SPEC §3.4): a 2×2 tile
/// the GPU repeats at ~16 screen px, diagonal layout. The DARK cells stay
/// `#CCCCCC`; the LIGHT cells read slightly BELOW pure white (`#EEEEEE` —
/// owner request 2026-12-23: soften the checker's contrast against the
/// `#404040` backdrop, the dark cells untouched; the former `#FFFFFF`
/// glared). Pure so the shades stay unit-testable — `App::new` only
/// uploads the image into the "checker" texture.
fn checker_image() -> egui::ColorImage {
    let light = Color32::from_rgb(0xEE, 0xEE, 0xEE);
    let dark = Color32::from_rgb(0xCC, 0xCC, 0xCC);
    egui::ColorImage::new([2, 2], vec![light, dark, dark, light])
}

impl App {
    /// The eframe entry constructor: the REAL launch arguments of this
    /// process (`app/launch.rs`; empty on wasm — the web build takes no
    /// arguments) applied to a fresh `App`. Both entry points in `main.rs`
    /// go through here. The ONE persisted setting (the Mouse4/Mouse5 mode,
    /// SPEC §3.14) is read from eframe's storage HERE — the only place
    /// the creation context's storage is reachable; a missing or corrupt
    /// value leaves the fresh-session default untouched.
    pub fn new_with(cc: &eframe::CreationContext<'_>, launch: &LaunchConfig) -> Self {
        let mut app = Self::build(cc.egui_ctx.clone(), launch);
        if let Some(storage) = cc.storage {
            app.mouse_side.load(storage);
        }
        // The startup prompt's probe (owner request 2026-12-21, SPEC
        // §3.15): the app's opening moment — a screenshot written within
        // the last minute asks for editing (the Windows scan; the
        // non-Windows stub answers None). The call passes NO clock
        // argument: the wall-clock read lives INSIDE the Windows probe —
        // on wasm32 std::time is unimplemented and a call-site
        // `SystemTime::now()` argument panicked before the stub body ran
        // (the 2026-12-22 web launch crash). The TEST-only constructors
        // skip this line (no filesystem, no wall-clock in tests).
        app.startup_prompt = crate::file_io::find_recent_screenshot();
        app
    }

    /// Test-only constructor of the whole-app scenario suite
    /// ([`scenarios`], owner request 2026-11-17): the REAL build path with
    /// a default egui `Context` — no renderer, no egui passes (a bare
    /// `CreationContext` is not constructible outside eframe: its window
    /// handles are `pub(crate)`). With the `mcp` feature this spawns the
    /// stdio server reader on the test process's piped stdin — harmless
    /// (immediate EOF, nothing joins the thread).
    #[cfg(test)]
    fn new_headless() -> Self {
        let mut app = Self::build(egui::Context::default(), &LaunchConfig::default());
        // The headless suites never touch the machine's real clipboard —
        // the bridge is force-disabled (file_io/clipboard.rs), so every
        // paste decision falls back to the in-app clipboard exactly like
        // a web build.
        app.os_clipboard = crate::file_io::OsClipboard::disabled();
        app
    }

    /// Same with explicit launch arguments: the launch-arguments tests
    /// ([`launch::tests`]) drive the REAL build path with a non-default
    /// config.
    #[cfg(test)]
    fn new_headless_with(launch: &LaunchConfig) -> Self {
        let mut app = Self::build(egui::Context::default(), launch);
        app.os_clipboard = crate::file_io::OsClipboard::disabled();
        app
    }

    /// Every field of a fresh `App`, shared by both entry points and the
    /// test-only constructors above (ONE point of maintenance: a new field
    /// lands here and every constructor stays in sync). The launch
    /// arguments ([`launch`], owner request 2026-11-17) are applied here:
    /// the canvas size constructs the buffers, the color wells and the
    /// startup tool land via `apply_to` after the literal.
    fn build(ctx: egui::Context, launch: &LaunchConfig) -> Self {
        // Owner request 2026-11-11: NO drop shadows on the app's windows —
        // a flat look. `window_shadow` covers every `egui::Window` (Tools,
        // Palette, Tool Log, Layers, the Text input and all dialogs) in BOTH
        // themes; menu/popup shadows (`visuals.popup_shadow`) stay as egui
        // draws them — popups are not "windows" in the owner's sense.
        ctx.all_styles_mut(|style| {
            style.visuals.window_shadow = egui::Shadow::NONE;
        });
        // The theme switcher's default (owner request 2026-11-18): follow the
        // OS preference; the menu-bar button or the MCP tool changes it later.
        ctx.set_theme(egui::ThemePreference::System);

        // The STARTUP canvas (owner request 2026-11-17): the parsed launch
        // arguments (`--canvas-size`, already clamped 1..=4096 at parse
        // time) override the default; the New dialog keeps its
        // NEW_WIDTH/NEW_HEIGHT constants — see `document::open_new_dialog`.
        let (width, height) = launch.canvas.unwrap_or((NEW_WIDTH, NEW_HEIGHT));
        let canvas = Canvas::new(width, height, Color32::TRANSPARENT);
        let canvas_tex = ctx.load_texture(
            "canvas",
            egui::ColorImage::from_rgba_premultiplied(
                [canvas.width as usize, canvas.height as usize],
                canvas.data(),
            ),
            CANVAS_TEXTURE_CRISP, // initial zoom is 100%
        );

        let checker = checker_image();
        let checker_options = egui::TextureOptions {
            magnification: egui::TextureFilter::Nearest,
            minification: egui::TextureFilter::Nearest,
            wrap_mode: egui::TextureWrapMode::Repeat,
            mipmap_mode: None,
        };
        let checker_tex = ctx.load_texture("checker", checker, checker_options);

        let mut app = Self {
            ctx: ctx.clone(),
            canvas,
            canvas_tex,
            checker_tex,
            line_layers: None,
            wet: None,
            tools: ToolState::new(),
            last_tool: Tool::Pencil,
            layers: LayerStack::new(width, height),
            #[cfg(all(feature = "mcp", not(target_arch = "wasm32")))]
            mcp: mcp::McpServer::maybe_spawn(ctx.clone()),
            zoom: 1.0,
            pan: Vec2::ZERO,
            pan_key_latch: camera::PanKeyLatch::default(),
            touch_gesture: camera::TouchGesture::default(),
            touch_baseline: None,
            smartphone_session: None,
            is_stroking: false,
            stroke_smooth: SmoothStroke::new(Pos2::ZERO),
            stroke_trail: PencilTrail::default(),
            stroke_button: None,
            tool_icons: None,
            atlas_test: false,
            tools_window_open: true,
            palette_window_open: true,
            // The Tool Log window starts HIDDEN on every platform (owner
            // request 2026-12-16 — the former smartphone-only compact rule
            // made global): View ▸ Tool Log is the lever that opens it,
            // and the log keeps recording underneath while it is closed.
            history_window_open: false,
            layers_window_open: true,
            layer_delete_confirm: None,
            layer_rename: None,
            canvas_row_selected: false,
            layer_drag: None,
            layer_thumbs: Vec::new(),
            layers_archive_mode: false,
            layers_archive_selected: HashSet::new(),
            layer_arch_thumbs: Vec::new(),
            layer_row_rects: Vec::new(),
            layer_list_viewport: None,
            layer_drag_scroll: 0.0,
            layers_height_user_set: false,
            layer_below_scroll_reserve: None,
            layer_height_drag: None,
            tree_window_open: true,
            tree_views: vec![TreeView::main()],
            tree_clones: 0,
            stroke_paint: None,
            stroke_tool: None,
            stroke_wet: None,
            stroke_painted: false,
            // The first-open gaps are DROPPED gaps (owner bug fix 2026-11-17:
            // a never-dragged window had free axes, so its first-open gaps
            // scaled with the free space and drifted off the magnet
            // boundaries on the first main-window resize). Per-window:
            // Tools — 0.5rem from the LEFT edge (§3.2), vertical stays a
            // free 40/60 ratio; Palette — 0.5rem from LEFT and BOTTOM
            // (§3.3); Tool Log — bottom edge FLUSH (gap 0), horizontal
            // stays centered (free); Layers — 0.5rem from the RIGHT edge,
            // the zoom-label-derived lift above the bottom edge (the
            // label's breathing room stays symmetric — owner request
            // 2026-12-16).
            tools_placement: WindowPlacement::first_open_at_ratio(TOOLS_FIRST_OPEN_RATIO)
                .with_first_open_anchors(WindowAnchor {
                    x: AxisAnchor::Min,
                    y: AxisAnchor::None,
                }),
            tool_settings_placement: ToolSettingsPlacement::default(),
            palette_placement: WindowPlacement::default().with_first_open_anchors(WindowAnchor {
                x: AxisAnchor::Min,
                y: AxisAnchor::Max,
            }),
            history_placement: WindowPlacement::default().with_first_open_anchors(WindowAnchor {
                x: AxisAnchor::None,
                y: AxisAnchor::Max,
            }),
            layers_placement: WindowPlacement::default().with_first_open_anchors(WindowAnchor {
                x: AxisAnchor::Max,
                y: AxisAnchor::Max,
            }),
            preview: PreviewState::None,
            selection: crate::selection::Selection::default(),
            stroke_clip: None,
            clipboard: None,
            clipboard_token: None,
            os_clipboard: crate::file_io::OsClipboard::new(),
            pending_paste_image: None,
            select_gesture: SelectGesture::None,
            paste_drag: None,
            text_edit: None,
            action_log: ActionLog::new(),
            last_panel_rect: ctx.content_rect(),
            last_content_rect: None,
            zoom_label_rect: None,
            #[cfg(not(target_arch = "wasm32"))]
            current_path: None,
            save_dir: None,
            file_task: None,
            save_after_folder_pick: false,
            display_name: "Untitled".to_string(),
            dirty: false,
            show_new_dialog: false,
            new_width: NEW_WIDTH as f32,
            new_height: NEW_HEIGHT as f32,
            show_resize_dialog: false,
            resize_width: NEW_WIDTH as f32,
            resize_height: NEW_HEIGHT as f32,
            resize_mode: ResizeMode::Canvas,
            resize_anchor: ResizeAnchor::Center,
            resize_filter: ResizeFilter::Bicubic,
            resize_aspect: true,
            show_save_dialog: false,
            save_file_name: "Untitled".to_string(),
            save_format: SaveFormat::Png,
            save_quality: crate::file_io::DEFAULT_JPEG_QUALITY,
            save_png_compression: crate::file_io::DEFAULT_PNG_COMPRESSION,
            pending_action: None,
            error_popup: None,
            show_about: false,
            window_title: String::new(),
            // The switcher's default: follow the OS preference (owner
            // request 2026-11-18 — "also the choice of the system color").
            theme: egui::ThemePreference::System,
            // The side-button setting starts at its default (Ask: the
            // first Mouse4/Mouse5 press opens the modal, `mouse_side`);
            // `new_with` overrides it from eframe's storage.
            mouse_side: mouse_side::MouseSideButtons::default(),
            settings_window_open: false,
            startup_prompt: None,
            startup_prompt_focus_done: false,
        };
        // The parsed launch arguments land AFTER the literal (the config
        // tweaks existing fields; see `launch::LaunchConfig::apply_to`).
        launch.apply_to(&mut app);
        // The canvas pixmap is created TRANSPARENT above, but the fresh
        // stack's bottom Background layer is WHITE (owner request
        // 2026-11-13, the two-layer startup of 2026-12-22): blend it into
        // the display buffer once, or the first frame would show the
        // checkerboard through the white Background.
        app.refresh_composite();
        app
    }

    /// Shared action behind the Edit menu ([`menu`]) and the hotkeys
    /// ([`input`]): one node back on the ACTIVE layer's history tree — the
    /// pixels come from that node's PNG snapshot (owner request 2026-11-13:
    /// the per-layer trees ARE the history). While the canvas-size
    /// pseudo-row is the Layers window's selection (owner request
    /// 2026-12-17) the same action steps the CANVAS tree instead: the head
    /// moves one resize node back and the canvas size AND placement follow
    /// it — no layer's pixels are ever recalculated (the size pseudo-layer
    /// lives its own life).
    pub(super) fn undo(&mut self) {
        if self.canvas_row_selected {
            if self.layers.canvas_undo() {
                self.canvas_head_moved();
                self.action_log.push("Undo");
            }
            return;
        }
        if self.layers.undo() {
            self.restore_active_layer_state();
            self.dirty = true;
            self.action_log.push("Undo");
        }
    }

    /// Shared action behind the Edit menu ([`menu`]) and the hotkeys
    /// ([`input`]): one node forward on the ACTIVE layer's history tree
    /// (the "last left branch" rule lives in `LayerTree::redo`). While the
    /// canvas-size pseudo-row is the selection the CANVAS tree steps
    /// forward instead (owner request 2026-12-17).
    pub(super) fn redo(&mut self) {
        if self.canvas_row_selected {
            if self.layers.canvas_redo() {
                self.canvas_head_moved();
                self.action_log.push("Redo");
            }
            return;
        }
        if self.layers.redo() {
            self.restore_active_layer_state();
            self.dirty = true;
            self.action_log.push("Redo");
        }
    }

    /// Can undo fire right now (owner request 2026-12-17)? The undo
    /// consumers' gate ([`input`]'s hotkeys, [`menu`]'s Edit items,
    /// [`mouse_side`]'s Mouse4/Mouse5): the canvas tree's stack while the
    /// canvas-size pseudo-row is the Layers window's selection, the
    /// active layer's otherwise — mirroring [`App::undo`]'s own branch.
    pub(super) fn can_undo_now(&self) -> bool {
        if self.canvas_row_selected {
            self.layers.canvas_can_undo()
        } else {
            self.layers.can_undo()
        }
    }

    /// Can redo fire right now? [`App::can_undo_now`]'s redo twin.
    pub(super) fn can_redo_now(&self) -> bool {
        if self.canvas_row_selected {
            self.layers.canvas_can_redo()
        } else {
            self.layers.can_redo()
        }
    }

    /// A canvas gesture is in flight (a freehand stroke, a Line/Shape
    /// preview drag, a Select region/move drag or an open Text entry):
    /// every consumer that would corrupt a pending commit under it
    /// guards — the Mouse4/Mouse5 side buttons ([`mouse_side`]) must not
    /// undo/redo mid-gesture, and the Select All hotkey ([`input`]) must
    /// not replace the selection a move drag is carrying.
    pub(super) fn canvas_gesture_active(&self) -> bool {
        self.is_stroking
            || self.preview.is_active()
            || self.select_gesture.is_active()
            || self.text_edit.is_some()
    }

    /// The shared action behind the menu-bar theme switcher ([`menu`]) and
    /// the MCP `set_theme` tool (owner request 2026-11-18): applies
    /// immediately — egui re-styles every widget next pass, and the icon
    /// atlas re-rasterizes through its `(pixels_per_point, theme)` key.
    pub(super) fn apply_theme(&mut self, theme: egui::ThemePreference) {
        self.theme = theme;
        self.ctx.set_theme(theme);
        self.action_log.push(match theme {
            egui::ThemePreference::Dark => "Theme: Dark",
            egui::ThemePreference::Light => "Theme: Light",
            egui::ThemePreference::System => "Theme: System",
        });
    }

    /// Node-dot click in a History Tree window: the head moves to the
    /// clicked node and the canvas shows its PNG snapshot. A stroke right
    /// after that forks the tree git-style.
    pub(super) fn jump_to_history_node(&mut self, id: NodeId) {
        if self.layers.jump_to(id) {
            self.restore_active_layer_state();
            self.dirty = true;
            self.action_log.push("History jump");
        }
    }

    /// Node-dot click in a CANVAS-subject History Tree window (owner
    /// request 2026-12-16): the canvas size follows the clicked node and
    /// NOTHING else — the layers are never recalculated (the size
    /// pseudo-layer lives its own life; its mismatched layers fit lazily
    /// when drawn on). The same resets a canvas resize applies: pending
    /// gestures drop (their canvas coordinates may point outside the new
    /// bounds) and the selection clears (its bounds may have shifted
    /// off-canvas).
    pub(super) fn jump_canvas_node(&mut self, id: NodeId) {
        if self.layers.canvas_jump_to(id).is_none() {
            return;
        }
        let (width, height) = self.canvas_head_moved();
        self.action_log
            .push(format!("Canvas size {width}×{height} (history jump)"));
    }

    /// The shared follow-up of every CANVAS-tree head move (a history
    /// jump, a canvas undo/redo, a debug removal — owner request
    /// 2026-12-17): the display canvas re-rasterizes at the new head's
    /// size, pending gestures drop (their canvas coordinates may point
    /// outside the new bounds) and the selection clears (its bounds may
    /// have shifted off-canvas) — the same resets a dialog resize applies.
    /// The layers are never recalculated; the composite re-reads them
    /// against the head's rect (size AND plane position). Returns the
    /// head's (width, height) for the caller's Tool Log row.
    fn canvas_head_moved(&mut self) -> (u32, u32) {
        let (width, height) = self.layers.canvas_size();
        self.cancel_preview();
        self.cancel_text_edit();
        self.cancel_select_gesture();
        self.cancel_paste();
        self.cancel_paste_image();
        self.selection.clear();
        self.canvas.resize_canvas(width, height);
        self.refresh_composite();
        self.dirty = true;
        (width, height)
    }

    /// The debug "-" of a canvas-subject History Tree window: remove the
    /// canvas tree's head node (refused at the Start root) and follow the
    /// canvas size to the new head. The layers are never recalculated.
    pub(super) fn remove_canvas_last_action(&mut self) {
        let Some(removal) = self.layers.canvas_remove_last() else {
            return;
        };
        self.canvas_head_moved();
        self.retarget_views_after_removal(&removal);
    }

    /// THE SIZE MODEL'S DRAW GATE (owner request 2026-12-16): a drawing
    /// gesture is about to write to the active layer — when the layer's
    /// size differs from the canvas, it fits FIRST (a visually neutral
    /// top-left crop/pad, [`LayerStack::fit_active_to_canvas`]) and
    /// records its own `resize` node; the gesture's node lands on top of
    /// it. The fit never changes a visible pixel (the composite draws at
    /// (0,0)), so no composite/texture work belongs here — only the
    /// Tool Log row that explains the node the user will find in their
    /// tree, and the dirty flag (the document's undo history grew).
    pub(super) fn fit_active_layer_to_canvas(&mut self) {
        let (width, height) = self.layers.canvas_size();
        if self.layers.fit_active_to_canvas() {
            self.dirty = true;
            self.action_log
                .push(format!("Layer fit to canvas {width}×{height}"));
        }
    }

    /// Decodes the active layer's head snapshot and restores it at its
    /// NATIVE size AND PLACEMENT (owner request 2026-11-17: nodes keep the
    /// size at commit time; the 2026-12-16 anchor restoration adds the
    /// commit-time plane position — a layer fitted onto a moved canvas
    /// rect returns to the rect it covered when the node was made). The
    /// layer just becomes smaller/larger than the canvas and the composite
    /// clips/pads it at the layer's plane position — the CANVAS size and
    /// placement are the size pseudo-layer's own state and no layer
    /// restore ever touches them (owner request 2026-12-16: the former
    /// bottom-layer-owns-the-canvas rule is repealed). Called after every
    /// successful undo / redo / jump / debug removal.
    pub(super) fn restore_active_layer_state(&mut self) {
        let Some(head) = self.layers.head() else {
            return;
        };
        let Some((bytes, pos)) = self
            .layers
            .node(head)
            .map(|node| (node.snapshot.clone(), node.pos))
        else {
            return;
        };
        match crate::layers::decode_snapshot(&bytes) {
            Ok(pixmap) => {
                let layer = self.layers.active_mut();
                layer.set_pixmap(pixmap);
                layer.set_pos(pos);
                self.refresh_composite();
            }
            Err(error) => self.error_popup = Some(error),
        }
    }

    /// One Resize-dialog commit (owner request 2026-11-17; the size
    /// model's 2026-12-16 rework, the 3×3 anchor restored the same day):
    /// the CANVAS's own half always records ONE `resize` node in the
    /// canvas's tree ([`LayerStack::record_canvas_resize`]) and resizes
    /// the display buffer. The layers:
    /// Canvas mode — NOT recalculated at all (the size pseudo-layer lives
    /// its own life; a mismatched layer fits lazily when drawn on); the
    /// ANCHOR repositions the canvas rect over the content plane (the
    /// resolved placement rides the node's `pos`, so a history jump
    /// restores it). Image mode — every layer rescales proportionally by
    /// the canvas factor with the chosen filter, one `resize` node per
    /// layer, and the origin scales with the plane. Pending gestures
    /// whose canvas coordinates may no longer be meaningful drop, and the
    /// selection clears (its bounds shift off-canvas). Zoom and pan do
    /// not change (SPEC §3.8). A Canvas-mode request that would change
    /// nothing (the size already matches) is a silent no-op — no nodes,
    /// no dirty; Image mode additionally requires every layer to already
    /// sit at its scaled target.
    pub(super) fn apply_resize(
        &mut self,
        mode: ResizeMode,
        width: u32,
        height: u32,
        anchor: ResizeAnchor,
        filter: ResizeFilter,
    ) {
        let width = width.clamp(MIN_CANVAS, MAX_CANVAS);
        let height = height.clamp(MIN_CANVAS, MAX_CANVAS);
        let (old_w, old_h) = self.layers.canvas_size();
        match mode {
            ResizeMode::Canvas if (width, height) == (old_w, old_h) => return,
            ResizeMode::Image
                if (width, height) == (old_w, old_h)
                    && self.layers.all_layers_match(width, height) =>
            {
                return;
            }
            _ => {}
        }
        self.cancel_preview();
        self.cancel_text_edit();
        // The selection's bounds shift off-canvas (owner request
        // 2026-11-20): the pending Select gesture restores a lifted move,
        // the selection clears — the same reset the crop applies.
        self.cancel_select_gesture();
        self.cancel_paste();
        self.cancel_paste_image();
        self.selection.clear();
        // The canvas node first: the record reads the CURRENT size as its
        // `from`, and an Image-mode rescale needs the old size back. The
        // Canvas anchor resolves the NEW placement here; the Image origin
        // scales with the plane.
        let (from_w, from_h) = match mode {
            ResizeMode::Canvas => {
                let origin = crate::layers::reanchored_origin(
                    self.layers.canvas_origin(),
                    (old_w, old_h),
                    (width, height),
                    anchor,
                );
                self.layers
                    .record_canvas_resize((width, height), origin, mode, None, Some(anchor))
            }
            ResizeMode::Image => {
                let origin = crate::layers::scaled_origin(
                    self.layers.canvas_origin(),
                    (old_w, old_h),
                    (width, height),
                );
                self.layers
                    .record_canvas_resize((width, height), origin, mode, Some(filter), None)
            }
        };
        if mode == ResizeMode::Image {
            self.layers
                .rescale_all_layers(from_w, from_h, width, height, filter);
        }
        self.canvas.resize_canvas(width, height);
        self.refresh_composite();
        self.dirty = true;
        let detail = match mode {
            ResizeMode::Canvas => anchor.label().to_string(),
            ResizeMode::Image => filter.label().to_string(),
        };
        self.action_log.push(format!(
            "{} resized to {width}×{height} ({detail})",
            mode.label(),
        ));
    }

    /// One completed gesture on the ACTIVE layer: the post-action buffer
    /// becomes the node's PNG snapshot. `color` is the gesture's main
    /// color, `color2` the second one of a two-color gesture (the Shape
    /// fill next to the outline — owner request 2026-11-16; single-color
    /// tools pass `None`). Encoding failures (practically impossible)
    /// surface through the error popup instead of panicking.
    pub(super) fn record_active_action(
        &mut self,
        kind: ActionKind,
        color: Color32,
        color2: Option<Color32>,
    ) {
        if let Err(error) = self.layers.record_action(kind, color, color2) {
            self.error_popup = Some(error);
        }
    }

    /// Re-blends the whole composite and uploads the full texture — after
    /// undo/redo/jumps, layer ops and document resets. The wet display (a
    /// pending preview's ink) is part of NO layer state — the full re-blend
    /// already erased it, so only the state drops (the next preview frame
    /// restarts it against the current layers).
    pub(super) fn refresh_composite(&mut self) {
        self.wet = None;
        let (width, height) = (self.canvas.width, self.canvas.height);
        let origin = self.layers.canvas_origin();
        crate::layers::composite(
            self.layers.stack(),
            self.canvas.pixmap_mut(),
            0,
            0,
            width,
            height,
            origin,
        );
        self.repaint_full();
    }

    /// Re-blends ONLY the stroke's dirty region into the display buffer —
    /// the per-segment hot path of the freehand tools. A pending preview's
    /// wet display must go first: no layer write can be pending alongside
    /// it (a preview tool holds the pointer; the exotic coexistences — an
    /// undo/redo or another writer mid-polyline — stale the wet's base),
    /// so the restore recomposites the touched rect and the state drops.
    /// A no-op whenever no preview is pending (the hot paths' case).
    pub(super) fn composite_dirty(&mut self, x: u32, y: u32, w: u32, h: u32) {
        self.wet_clear();
        let origin = self.layers.canvas_origin();
        crate::layers::composite(
            self.layers.stack(),
            self.canvas.pixmap_mut(),
            x,
            y,
            w,
            h,
            origin,
        );
    }

    /// Dirty-rect texture update, called from [`input`] after each
    /// painted segment and from the document paths in [`document`].
    pub(super) fn sync_texture(&mut self, x: u32, y: u32, w: u32, h: u32) {
        let x0 = x.min(self.canvas.width);
        let y0 = y.min(self.canvas.height);
        let x1 = x.saturating_add(w).min(self.canvas.width);
        let y1 = y.saturating_add(h).min(self.canvas.height);
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        if x0 == 0 && y0 == 0 && x1 == self.canvas.width && y1 == self.canvas.height {
            self.repaint_full();
            return;
        }
        let region_w = x1 - x0;
        let region_h = y1 - y0;
        let bytes = self.canvas.region_bytes(x0, y0, region_w, region_h);
        let image = egui::ColorImage::from_rgba_premultiplied(
            [region_w as usize, region_h as usize],
            &bytes,
        );
        self.canvas_tex.set_partial(
            [x0 as usize, y0 as usize],
            image,
            self.canvas_texture_options(),
        );
    }

    /// Full texture upload after undo/redo and document resets — callers
    /// in this file and in [`document`].
    pub(super) fn repaint_full(&mut self) {
        let image = egui::ColorImage::from_rgba_premultiplied(
            [self.canvas.width as usize, self.canvas.height as usize],
            self.canvas.data(),
        );
        self.canvas_tex.set(image, self.canvas_texture_options());
    }

    /// Freezes the session's smartphone decision ONCE (owner request
    /// 2026-11-26 — the STARTUP-only compact rules): the FIRST frame's
    /// viewport check is stored and never re-evaluated — a later rotation
    /// (or a desktop browser window resized across the threshold) must
    /// not make windows appear or disappear on their own. The frozen
    /// verdict drives the compact first-open gaps (SPEC §3.11). It no
    /// longer touches the Tool Log's visibility: the window starts
    /// hidden on EVERY platform since the owner request 2026-12-16 (the
    /// `history_window_open` default), so the phone branch is gone.
    /// Pure latch — `phone_now` is passed in (the first frame's
    /// `is_smartphone_viewport` verdict) so a native test can drive BOTH
    /// sides of the branch.
    fn latch_smartphone_session(&mut self, phone_now: bool) {
        if self.smartphone_session.is_none() {
            self.smartphone_session = Some(phone_now);
        }
    }

    /// The frozen smartphone decision (see
    /// [`Self::latch_smartphone_session`]); `false` while no frame has
    /// run yet (the headless builders — the latch only exists to be read
    /// by the frame flow, never before it).
    fn smartphone_session(&self) -> bool {
        self.smartphone_session.unwrap_or(false)
    }

    fn draw_canvas(&mut self, ui: &mut egui::Ui, panel_rect: Rect) {
        self.last_panel_rect = panel_rect;
        let response = ui.interact(
            panel_rect,
            ui.scope_id().with("canvas_interaction"),
            Sense::click_and_drag(),
        );

        self.handle_scroll(ui, panel_rect, response.hovered());
        // A tool switch (hotkey, Tools window, menu) cancels any pending
        // preview gesture or text entry — they are tool-bound states. The
        // Select gesture restores a lifted move before dropping; the
        // pending paste is a pure state drop (nothing was ever stamped).
        if self.last_tool != self.tools.tool {
            self.last_tool = self.tools.tool;
            self.cancel_preview();
            self.cancel_text_edit();
            self.cancel_select_gesture();
            self.cancel_paste();
            // A mid-gesture tool switch abandons the pending visual node.
            self.stroke_paint = None;
        }
        // The multi-touch gesture (owner requests 2026-11-25/2026-11-26,
        // the F20 web slices): a two-plus-finger gesture pans by the
        // touches' average movement and pinch-zooms by the spreading
        // ratio, and the SECOND finger's landing frame — the raw Touch
        // stream's 1→2 id transition, whichever frame the finger
        // actually lands in (owner bug reports 2026-11-26: fingers land
        // at DIFFERENT times; the third pass additionally found the web
        // pipeline's per-tap DOUBLE press — the browser's real
        // `pointerdown` runs an app pass BEFORE any touch event, then
        // the touchstart's emulated press follows) — reverts
        // everything the touch session has painted so far
        // ([`input::touch_takeover`]; eframe-web's emulated primary press
        // makes the session's first finger paint before any gesture can
        // engage — a zoom/pan attempt leaves no tool marks and NO history
        // node). The session stays "panning" until the last finger
        // lifts, so the leftover finger paints nothing — even when the
        // gesture never engages.
        let touch = self.handle_touch_gesture(ui, panel_rect);
        if touch.second_finger {
            self.touch_takeover();
        }
        // The session poison and a real pan hijack reset the freehand
        // stroke; the web tap's DUPLICATE press (the touchstart's emulated
        // press after the browser's own pointerdown pass) must only
        // suppress the DISPATCH of a new action on its own pass — the
        // freehand stroke the bare press pass started SURVIVES it (owner
        // report 2026-11-26, fourth pass: folding the duplicate into
        // `panning` reset the stroke every tap's second pass, orphaning
        // the already-painted press dot as a phantom mark no node ever
        // recorded — the line never followed and the release committed
        // nothing; pencil and brush could not draw at all on a phone).
        // The non-freehand tools keep the suppression: a stateless click
        // tool (Fill) would fire twice per tap otherwise. The Select tool
        // needs BOTH halves of the split (owner report 2026-12-02, fifth
        // pass): the in-flight region/move drag must survive the duplicate
        // like the stroke does (it received `dispatch_suppressed` and its
        // `panning` gate CANCELLED the gesture every tap's second pass —
        // rect/lasso/move never started on a phone), while its gesture-
        // less press dispatch (the Wand's instant flood) still answers to
        // the suppression.
        let panning = self.handle_pan(ui, &response) || touch.session;
        let dispatch_suppressed = panning || touch.press_duplicate;
        let rect = self.canvas_rect(panel_rect);
        if self.paste_drag.is_some() {
            // The pending paste owns the canvas input (owner request
            // 2026-12-22): the piece floats until the user places it — a
            // drag's release, any canvas press or Enter commits, Esc or a
            // pan discards — and the per-tool dispatch stands down while
            // it waits (the modal contract: the click that resolves the
            // piece never also starts a stroke/region/text gesture).
            self.handle_paste_input(ui, rect, &response, panning, dispatch_suppressed);
        } else {
            match self.tools.tool {
                Tool::Pencil | Tool::Brush | Tool::Eraser => {
                    self.handle_stroke(ui, rect, &response, panning);
                }
                Tool::Eyedropper => self.handle_pick(ui, rect, &response, dispatch_suppressed),
                Tool::Fill => self.handle_fill_input(ui, rect, &response, dispatch_suppressed),
                Tool::Line | Tool::Shape => {
                    self.handle_preview_input(ui, rect, &response, dispatch_suppressed)
                }
                Tool::Text => self.handle_text_input(ui, rect, &response, dispatch_suppressed),
                Tool::Select => {
                    self.handle_select_input(ui, rect, &response, panning, dispatch_suppressed)
                }
            }
        }

        let painter = ui.painter_at(panel_rect);
        painter.rect_filled(panel_rect, 0.0, Color32::from_rgb(0x40, 0x40, 0x40));

        let screen_size = rect.size();

        let checker_uv = Rect::from_min_max(
            egui::pos2(0.0, 0.0),
            egui::pos2(screen_size.x / 16.0, screen_size.y / 16.0),
        );
        painter.image(self.checker_tex.id(), rect, checker_uv, Color32::WHITE);

        let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        painter.image(self.canvas_tex.id(), rect, uv, Color32::WHITE);

        // Pending-gesture previews (Line/Curve/Shape/Text), on top of the
        // canvas texture; they never touch the Pixmap.
        self.draw_preview_overlay(&painter, rect);
        self.draw_text_preview(&painter, rect);
        // The selection's boundary loops (owner request 2026-11-20) draw
        // under EVERY tool — the selection is document state — plus the
        // pending Select gesture's outline. Overlay shapes only. During a
        // move drag the floating pixels ride a FOREGROUND overlay above
        // everything (owner redesign 2026-11-20: a separate element,
        // visible past the canvas bounds; the canvas is written only at
        // the lift and the release).
        self.draw_selection_overlay(&painter, rect);
        self.draw_move_overlay(rect);
        self.draw_paste_overlay(rect);

        // The zoom % label (owner request 2026-11-10): its painted galley
        // rect is stored for the Layers window's first-open lift (owner
        // request 2026-12-16 — the label's breathing room above, to the
        // window, must equal its inset below, to the panel edge).
        let zoom_label = format!("{}%", (self.zoom * 100.0).round() as i32);
        self.zoom_label_rect = Some(painter.text(
            panel_rect.right_bottom() - egui::vec2(ZOOM_LABEL_INSET_RIGHT, ZOOM_LABEL_INSET_BOTTOM),
            egui::Align2::RIGHT_BOTTOM,
            zoom_label,
            egui::FontId::proportional(ZOOM_LABEL_FONT_SIZE),
            Color32::from_gray(140),
        ));

        if response.hovered() {
            // The pending paste's cursor (owner request 2026-12-22): the
            // MOVE arrow over the floating piece (the press there starts
            // the drag) — the per-tool cursor logic stands down while the
            // piece owns the canvas input.
            if self.paste_drag.is_some()
                && let Some(hover) = ui.input(|i| i.pointer.hover_pos())
            {
                let inside = self.paste_hit(self.canvas_pos(rect, hover));
                if inside {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Move);
                }
            }
            let tool = self.tools.tool;
            if self.paste_drag.is_none()
                && matches!(
                    tool,
                    Tool::Eyedropper | Tool::Line | Tool::Shape | Tool::Text
                )
            {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
            }
            // The Select tool's cursor (owner request 2026-11-20): a
            // crosshair over empty canvas, the MOVE arrow over the selection
            // (the press there starts the move drag).
            if tool == Tool::Select
                && self.paste_drag.is_none()
                && let Some(hover) = ui.input(|i| i.pointer.hover_pos())
                && rect.contains(hover)
            {
                let inside = self.selection.contains(self.canvas_pos(rect, hover));
                ui.ctx().set_cursor_icon(if inside {
                    egui::CursorIcon::Move
                } else {
                    egui::CursorIcon::Crosshair
                });
            }
            // The Eyedropper's cursor is the pipette icon itself (owner
            // request 2026-11-18): the bitmap cursor sits where the icon
            // points — its hotspot is the pipette tip. `set_cursor_image`
            // is native-only (web silently falls back to the Crosshair
            // above); egui-winit dedupes by Arc identity, so pushing the
            // same image every frame is cheap.
            if tool == Tool::Eyedropper
                && self.paste_drag.is_none()
                && let Some(image) = self
                    .tool_icons
                    .as_ref()
                    .and_then(|a| a.pipette_cursor.clone())
            {
                ui.ctx().set_cursor_image(Some(image));
            }
            if matches!(tool, Tool::Brush | Tool::Eraser | Tool::Line | Tool::Shape)
                && let Some(cursor) = ui.input(|i| i.pointer.hover_pos())
            {
                let ppp = self.ctx.pixels_per_point();
                let radius = (self.tools.size * self.zoom * 0.5 / ppp).max(0.5);
                painter.circle_stroke(
                    cursor,
                    radius + 1.0,
                    egui::Stroke::new(1.0, Color32::from_black_alpha(180)),
                );
                painter.circle_stroke(
                    cursor,
                    radius,
                    egui::Stroke::new(1.0, Color32::from_white_alpha(220)),
                );
            }
        }
    }

    /// F13 step-0 diagnostics (owner OK 2026-11-16, temporary
    /// `diagnostics` feature): one `[diagnostics]` line per frame whose
    /// content rect changed — the raw material for the Wayland/Web
    /// resize-jitter analysis (non-monotonic configure series). Compiled out
    /// without `--features diagnostics`; removed together with the feature
    /// when F12/F13 close.
    #[cfg(feature = "diagnostics")]
    fn diagnostics_main_resize(&self) {
        let Some(prev) = self.last_content_rect else {
            return;
        };
        let now = self.ctx.content_rect();
        if prev == now {
            return;
        }
        eprintln!(
            "[diagnostics] main resize: content min=({:.0},{:.0}) size=({:.0},{:.0}) -> min=({:.0},{:.0}) size=({:.0},{:.0})",
            prev.min.x,
            prev.min.y,
            prev.width(),
            prev.height(),
            now.min.x,
            now.min.y,
            now.width(),
            now.height(),
        );
    }
}

/// The eframe entry point. Runs after `App::new`; owns the whole frame.
impl eframe::App for App {
    /// The LOGIC lane (eframe 0.37: `logic` runs on BOTH lanes — the
    /// visible one before `ui`, and the minimized/occluded logic-only one
    /// where no egui pass and no `ui` run at all). The close gate lives
    /// here (owner request 2026-12-28): a close request (the title bar's
    /// ✕, Alt+F4, File ▸ Exit) must be answered with `CancelClose` in the
    /// SAME frame that saw it, on whichever lane it arrived — the window's
    /// logic-only lane is exactly where a minimized-window close would
    /// otherwise slip past any `ui`-placed gate. Everything else stays in
    /// `ui` (it needs widgets).
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.gate_close_request(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // The smartphone compact rules LATCH here, on the session's FIRST
        // frame (owner request 2026-11-26): the viewport is checked ONCE —
        // every later frame (a phone ROTATION included) reads the frozen
        // decision (`smartphone_session`), so no window ever appears or
        // disappears on its own. Before the top menu and the windows: the
        // latched phone hides the Tool Log window BEFORE anything could
        // draw it, and the first-open gaps read the frozen value too.
        self.latch_smartphone_session(crate::is_smartphone_viewport(
            self.ctx.content_rect().width(),
        ));
        // MCP events first: tool calls land before anything else draws.
        #[cfg(all(feature = "mcp", not(target_arch = "wasm32")))]
        self.mcp_poll();
        self.poll_file_task();
        self.handle_hotkeys(&ctx);
        self.handle_mouse_side_buttons(&ctx);
        // The icon atlas must exist before the canvas (the Eyedropper's
        // pipette cursor) and the Tools window (the icon buttons) draw. It
        // is scale-keyed only — theme-independent since the v4 pass and
        // kind-independent since the owner request 2026-11-20 (the Shape
        // panel's MODE radios draw the Shape tool's emblem); the
        // `--atlas-test` flag turns on the 1 px speckle edge ring (owner
        // request 2026-11-21).
        tool_icons::ensure(&mut self.tool_icons, &ctx, self.atlas_test);
        self.top_menu(ui);

        // no_frame: zero margin, the gray canvas background reaches the
        // window edges (default panel frame leaves an 8 pt dark border).
        egui::CentralPanel::no_frame().show(ui, |ui| {
            let panel_rect = ui.max_rect();
            self.draw_canvas(ui, panel_rect);
        });

        self.tools_window(&ctx);
        self.palette_window(&ctx);
        self.history_window(&ctx);
        self.layers_window(&ctx);
        self.tree_windows(&ctx);
        self.text_tool_window(&ctx);
        self.settings_window(&ctx);
        // Both windows must observe the resize before the tracker flips.
        #[cfg(feature = "diagnostics")]
        self.diagnostics_main_resize();
        self.last_content_rect = Some(ctx.content_rect());
        self.discard_dialog(&ctx);
        self.new_dialog(&ctx);
        self.resize_dialog(&ctx);
        self.layer_delete_dialog(&ctx);
        self.save_dialog(&ctx);
        self.error_dialog(&ctx);
        self.paste_image_dialog(&ctx);
        self.about_dialog(&ctx);
        self.mouse_side_dialog(&ctx);
        // The startup prompt renders LAST — the topmost window of its
        // frame (owner request 2026-12-21: the opening question is the
        // app's first business). Its Enter/Esc answers are consumed
        // inside; the §3.9 hotkey ladder stands down while it is open.
        self.startup_prompt_dialog(&ctx);
        self.update_title(&ctx);
    }

    // --- eframe `persistence` (owner request 2026-11-23) ---
    //
    // The `persistence` feature is compiled in (Cargo.toml). The two
    // AUTOMATIC save channels stay off: `persist_window: false` in main.rs
    // (the OS window's geometry) and `persist_egui_memory() -> false` below
    // (the whole egui Memory — window positions, z-orders, collapse states,
    // the theme preference). The app's OWN hook saves exactly ONE thing —
    // the Mouse4/Mouse5 mode (`mouse_side`, SPEC §3.14): nothing else may
    // dirty the storage (pinned by `app/tests.rs`), and the default (`Ask`)
    // keeps the storage byte-empty — no `app.ron` at all. eframe calls
    // `save` on its 30-s autosave and at exit; there is no request-save
    // API (AGENTS.md quirk).

    /// egui memory (ALL floating-window/dialog positions, z-orders, collapse
    /// states, scroll offsets, the theme preference and the launch-time
    /// input/interaction options) must NOT persist: windows would reopen
    /// where they were closed and every launch would no longer be fresh —
    /// the documented `Window::default_pos` / §3.11 placement behavior
    /// (fresh session) depends on this. `false` keeps eframe from writing
    /// (or loading) the "egui" key of app.ron — on web, the
    /// `egui_memory_ron` localStorage entry.
    fn persist_egui_memory(&self) -> bool {
        false
    }

    /// The app's OWN storage hook (SPEC §3.14): the Mouse4/Mouse5 mode —
    /// the app's ONE persisted setting — written by [`mouse_side`] as a
    /// plain string under its key (`Ask` removes the key, so an undecided
    /// user keeps an empty storage). Everything else stays out: the
    /// automatic channels are off (above) and no other state may land
    /// here without a deliberate settings decision (pinned by
    /// `app/tests.rs::a_fresh_app_persists_nothing`).
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.mouse_side.persist(storage);
    }
}

#[cfg(test)]
mod tests;
