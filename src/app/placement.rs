//! Floating window placement (SPEC §3.11): drop-time edge anchoring (the
//! window stays where the user dropped it) and per-axis repositioning when
//! the main window is resized. Everything about §3.11 lives here: the
//! `WindowPlacement` state kept per window in `App`, the pure anchor /
//! reposition math, the glue that applies it after each `Window::show`, and
//! all of its unit tests (in the sibling `placement/tests.rs`). `app.rs` stays
//! the orchestrator. Since the owner request 2026-11-11 this covers all four
//! floating windows — "Tools", "Palette", "History" and "Layers" — and also
//! hosts the one-shot §3.2 first-open ratio of the Tools window and the
//! magnetized tool-settings panel's position math (owner request 2026-11-17).

use eframe::egui::{self, AreaState, Id, LayerId, Order, Pos2, Rect, Vec2};

/// One CSS-style `rem`: egui 0.37 has no rem API, so this is the 16 pt
/// default body font size. The floating windows' first-open offsets
/// (§3.2/§3.3) and the §3.11 snap distance are expressed in it.
const REM: f32 = 16.0;

/// 0.5rem — the gap between a floating window and the main-window edges on
/// its FIRST open (§3.2/§3.3): the Tools window is offset 0.5rem from the
/// left edge, the Palette window 0.5rem from both the left and the bottom
/// edge. Applied to the `Window::default_pos` anchors in [`super::windows`];
/// afterwards the §3.11 placement logic treats the offset as a dropped gap.
pub(super) const FIRST_OPEN_GAP: f32 = 0.5 * REM;

/// 1.75rem — the FORMER static first-open LIFT of the "Layers" window
/// (owner request 2026-11-10): its bottom edge sat 0.5rem + 1.75rem above
/// the main window's bottom edge so the zoom % label in the canvas's
/// bottom-right corner stayed readable. Since the owner request 2026-12-16
/// the lift is DERIVED from the label's painted galley rect
/// ([`layers_first_open_lift`]); this static value survives only as the
/// fallback for a frame where the canvas has not painted the label yet.
pub(super) const LAYERS_FIRST_OPEN_LIFT_FALLBACK: f32 = 1.75 * REM;

/// The FIRST-OPEN edge gap for the current viewport (owner request
/// 2026-11-25): the usual 0.5rem, but FLUSH 0 on a smartphone web
/// session — every floating window sits edge-to-edge on phones (SPEC
/// §3.11's smartphone rule). Pure so the rule is unit-testable; the
/// smartphone flag comes from the session's frozen startup latch
/// (`App::smartphone_session`, since 2026-11-26).
pub(super) fn first_open_gap(smartphone: bool) -> f32 {
    if smartphone { 0.0 } else { FIRST_OPEN_GAP }
}

/// The "Layers" window's first-open LIFT above the bottom edge (owner
/// request 2026-12-16, amending the 2026-11-10 static lift): the gap
/// between the window's bottom edge and the zoom % label's TOP edge equals
/// the label's own inset from the bottom edge
/// ([`super::ZOOM_LABEL_INSET_BOTTOM`]) — the label keeps the same
/// breathing room above (to the window) as below (to the screen edge).
/// The relation is measured from the label's ACTUAL painted galley rect
/// ([`super::App::zoom_label_rect`]; the canvas paints before the windows,
/// so the same-frame rect is in), which keeps it true through any font or
/// font-size change. `content` is the main window's content rect,
/// `zoom_label` that painted galley rect — `None` (canvas not drawn yet,
/// unreachable in the current frame order) falls back to the former static
/// [`LAYERS_FIRST_OPEN_LIFT_FALLBACK`]. FLUSH 0 on a smartphone — the same
/// smartphone rule as [`first_open_gap`]; with both at 0 the window hugs
/// the bottom edge.
pub(super) fn layers_first_open_lift(
    smartphone: bool,
    content: Rect,
    zoom_label: Option<Rect>,
) -> f32 {
    if smartphone {
        return 0.0;
    }
    let Some(zoom_label) = zoom_label else {
        return LAYERS_FIRST_OPEN_LIFT_FALLBACK;
    };
    // The window's bottom edge = content.bottom − FIRST_OPEN_GAP − lift;
    // the desired bottom edge sits ZOOM_LABEL_INSET_BOTTOM above the
    // label's galley top (its top edge rides exactly one bottom inset
    // above the panel edge by construction). Solving the first equation
    // against the second gives the lift:
    content.bottom() - (zoom_label.top() - super::ZOOM_LABEL_INSET_BOTTOM) - FIRST_OPEN_GAP
}

/// Floating-window magnetism (§3.11): when a window is DROPPED with an
/// edge closer than this distance to a main-window edge, that axis anchors
/// to the edge at the dropped gap — the window is never pulled flush. 2rem;
/// egui 0.37 has no rem API, so this is 2 × the 16 pt default body font
/// size (see [`REM`]). Anchors are decided only when a drag ends — never on
/// main-window resizes.
const WINDOW_SNAP_DISTANCE: f32 = 2.0 * REM;

/// First-open vertical gap ratio of the "Tools" window (§3.2, owner request
/// 2026-11-11): 40% of the FREE vertical space sits above the window and
/// 60% below it — a bit higher than the former dead center (owner: "40% of the gap to the top edge,
/// 60% to the bottom"). Applied once, on the first frame
/// the window is shown, when its auto-sized height is first known (see
/// [`WindowPlacement::first_open_ratio_y`]); afterwards §3.11 takes over and
/// the user's placement always wins.
pub(super) const TOOLS_FIRST_OPEN_RATIO: f32 = 0.4;

/// 0.25rem — the gap between the "Tools" window and its magnetized settings
/// panel (owner request 2026-11-17).
pub(super) const TOOL_SETTINGS_GAP: f32 = 0.25 * REM;

/// Placement bookkeeping for one floating window ("Tools"/"Palette"/
/// "History"/"Layers"/"History Tree"). `Copy` so a tree-window render pass
/// can work on a local copy and write it back (see `app/tree_window.rs`).
#[derive(Clone, Copy, Default)]
pub(super) struct WindowPlacement {
    /// Rect of the last frame the window was shown.
    rect: Option<Rect>,
    /// True while the window is dragged by its title bar; the falling edge
    /// (drag end) is where §3.11 anchors are decided.
    dragging: bool,
    /// Edge anchors fixed when the last drag ended. An anchored axis keeps
    /// its dropped gap to that main-window edge on resizes; a free axis
    /// keeps its relative placement (gap-ratio formula).
    anchor: WindowAnchor,
    /// One-shot §3.2 first-open placement of the Tools window (owner request
    /// 2026-11-11): on the FIRST frame the window is shown its auto-sized
    /// height becomes known, and the window is moved so the free vertical
    /// space splits [`TOOLS_FIRST_OPEN_RATIO`] above / the rest below. A
    /// `pivot` + `default_pos` alone cannot express this (the pivot anchors
    /// a corner/edge, and the height is unknown before the first layout),
    /// so the ratio is applied exactly once through the same `set_window_pos`
    /// persistence the §3.11 repositioning uses. `None` = no first-open fix
    /// (Palette/History/Layers anchor to window edges instead).
    first_open_ratio_y: Option<f32>,
    /// Reference state pinned while a main-window resize is in progress (F13
    /// variant A, owner pick 2026-11-16): `(window rect, content rect)` frozen
    /// on the FIRST frame whose content rect differs from the previous
    /// frame's; every resize frame recomputes from this pin (see
    /// [`resize_step`]) instead of chaining off the previous frame, so the
    /// non-monotonic content-rect series of Wayland/Web resizes cannot
    /// accumulate drift — the "wobbles" fix. Cleared on the first stable
    /// frame; the next resize pins fresh.
    resizing: Option<(Rect, Rect)>,
}

impl WindowPlacement {
    /// Placement state of a window whose first-open position needs its own
    /// auto-sized height (§3.2 Tools window: 40%/60% of the free vertical
    /// space below/above — see [`TOOLS_FIRST_OPEN_RATIO`]).
    pub(super) fn first_open_at_ratio(ratio: f32) -> Self {
        Self {
            first_open_ratio_y: Some(ratio),
            ..Self::default()
        }
    }

    /// Sets the FIRST-OPEN anchors of a window whose first-open position
    /// sits at fixed gaps to main-window edges (§3.2/§3.3 Tools/Palette,
    /// Tool Log, Layers, History Tree): those gaps are treated as DROPPED
    /// gaps — an anchored axis keeps its first-open gap on main-window
    /// resizes even before the user's first drag. Owner bug report
    /// 2026-11-17: the never-dragged windows had FREE axes (anchors are
    /// decided only on drag-end), so their first-open gaps scaled with the
    /// free space and the windows drifted off their magnet boundaries on
    /// the very first main-window resize; a manual re-drag re-anchored
    /// them, which is how the bug showed. A drag-end still overwrites the
    /// anchor with the user's dropped gaps — the user's placement always
    /// wins (see [`Self::first_open_at_ratio`] for the Tools window, whose
    /// vertical placement is a free-axis ratio by design).
    pub(super) fn with_first_open_anchors(mut self, anchor: WindowAnchor) -> Self {
        self.anchor = anchor;
        self
    }
}

/// Placement bookkeeping of the magnetized tool-settings panel (owner
/// request 2026-11-17): the per-tool settings of the "Tools" window live in
/// their own title-bar-less, immovable window (see [`super::windows`]) whose
/// position is recomputed EVERY frame from the Tools window's drawn rect —
/// `Window::fixed_pos` re-applies the position on every frame, so no stored
/// area position (a drag, a stale state) can ever win over it and the panel
/// cannot be detached from the Tools window. The only state needed here is
/// the panel's LAST DRAWN SIZE: egui knows the true size of an auto-sized
/// window only after its first (invisible) layout pass, and both the
/// below/above flip and the edge alignment are decided from that size.
#[derive(Clone, Copy, Default)]
pub(super) struct ToolSettingsPlacement {
    /// Outer size of the panel as drawn last frame; `None` before the first
    /// draw. A zero size is assumed then: the first layout pass renders
    /// invisibly and the position settles on the second frame.
    size: Option<Vec2>,
}

impl ToolSettingsPlacement {
    /// The left-top position the panel is drawn at THIS frame, derived from
    /// the Tools window's drawn rect and the last known panel size.
    pub(super) fn pos(&self, tools_rect: Rect, content: Rect) -> Pos2 {
        magnet_settings_pos(
            tools_rect,
            self.size.unwrap_or_default(),
            content,
            TOOL_SETTINGS_GAP,
        )
    }

    /// Records the panel's drawn rect (right after `Window::show`): its size
    /// feeds the next frame's position decision.
    pub(super) fn record(&mut self, rect: Rect) {
        self.size = Some(rect.size());
    }
}

/// Left-top position of the magnetized tool-settings panel for one frame
/// (pure, owner request 2026-11-17):
///
/// - vertically the panel prefers the space BELOW the Tools window: its top
///   edge sits `gap` below the Tools window's bottom edge. When it would not
///   fit between that edge and the main window's bottom edge, it flips ABOVE
///   the Tools window — its bottom edge sits `gap` above the Tools top edge;
/// - horizontally the panel aligns the edge matching the side of the
///   main-window center the Tools window is on: Tools window left of center
///   → the panel's LEFT edge aligns with the Tools window's left edge;
///   otherwise (right of center; exactly centered counts as right) the
///   RIGHT edges align;
/// - the result is clamped into the main window so a panel that fits nowhere
///   (pathologically small main window) stays on-screen — egui's own area
///   constrain is the backstop, this keeps the math total.
pub(super) fn magnet_settings_pos(
    tools_rect: Rect,
    panel_size: Vec2,
    content: Rect,
    gap: f32,
) -> Pos2 {
    let x = if tools_rect.center().x < content.center().x {
        tools_rect.min.x
    } else {
        tools_rect.max.x - panel_size.x
    };
    let fits_below = tools_rect.max.y + gap + panel_size.y <= content.max.y;
    let y = if fits_below {
        tools_rect.max.y + gap
    } else {
        tools_rect.min.y - gap - panel_size.y
    };
    let max_x = (content.max.x - panel_size.x).max(content.min.x);
    let max_y = (content.max.y - panel_size.y).max(content.min.y);
    egui::pos2(x.clamp(content.min.x, max_x), y.clamp(content.min.y, max_y))
}

/// Per-axis anchor of a floating window to one main-window edge (§3.11).
/// `pub(super)`: `app.rs` builds the FIRST-OPEN anchors of its windows with
/// it (see [`WindowPlacement::with_first_open_anchors`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum AxisAnchor {
    /// Free axis: keeps its relative placement (gap-ratio formula) on
    /// main-window resizes.
    #[default]
    None,
    /// Anchored to the lower-coordinate edge (left on x, top on y): keeps
    /// the gap the user dropped the window at.
    Min,
    /// Anchored to the higher-coordinate edge (right on x, bottom on y).
    Max,
}

/// Anchors of one floating window, fixed when its last title-bar drag ended
/// (and at FIRST OPEN for windows with a first-open edge position — see
/// [`WindowPlacement::with_first_open_anchors`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct WindowAnchor {
    pub(super) x: AxisAnchor,
    pub(super) y: AxisAnchor,
}

/// One axis of the drop-time magnetism: the axis anchors to an edge if the
/// window edge was dropped closer than `distance` to it. If BOTH edges
/// qualify at once (window nearly as wide/tall as the main window),
/// `conflict` wins — left on the horizontal axis, bottom on the vertical
/// one (§3.11).
fn anchor_axis(min_gap: f32, max_gap: f32, distance: f32, conflict: AxisAnchor) -> AxisAnchor {
    let min_close = min_gap < distance;
    let max_close = max_gap < distance;
    if min_close && max_close {
        conflict
    } else if min_close {
        AxisAnchor::Min
    } else if max_close {
        AxisAnchor::Max
    } else {
        AxisAnchor::None
    }
}

/// Anchors of a dropped window: per axis, the edge it was dropped closer
/// than `distance` to (left on horizontal ties, bottom on vertical ones).
/// The window itself stays exactly where the user dropped it — the anchor
/// only decides how it follows that edge on later main-window resizes.
fn window_anchor(rect: Rect, area: Rect, distance: f32) -> WindowAnchor {
    WindowAnchor {
        x: anchor_axis(
            rect.min.x - area.min.x,
            area.max.x - rect.max.x,
            distance,
            AxisAnchor::Min, // horizontal conflict → left
        ),
        y: anchor_axis(
            rect.min.y - area.min.y,
            area.max.y - rect.max.y,
            distance,
            AxisAnchor::Max, // vertical conflict → bottom
        ),
    }
}

/// New window LEFT/TOP coordinate along one axis after the available range
/// changed from `old` to `new` (§3.11). An anchored axis slides with its
/// edge, keeping the gap the user dropped the window at (clamped into the
/// new range); a free axis keeps its relative placement: the ratio between
/// the gap to the lower edge (`win.0 - old.0`) and the gap to the higher
/// edge (`old.1 - win.1`) is preserved (0 = flush left/top, 1 = flush
/// right/bottom, 0.5 = centered). Pure repositioning — it never moves a
/// window flush and never changes anchors.
fn reposition_axis(old: (f32, f32), new: (f32, f32), win: (f32, f32), anchor: AxisAnchor) -> f32 {
    let free_new = ((new.1 - new.0) - (win.1 - win.0)).max(0.0);
    let lo = new.0;
    let hi = new.0 + free_new;
    match anchor {
        AxisAnchor::Min => (lo + (win.0 - old.0).max(0.0)).min(hi),
        AxisAnchor::Max => (hi - (old.1 - win.1).max(0.0)).max(lo),
        AxisAnchor::None => {
            let min_gap = (win.0 - old.0).max(0.0);
            let max_gap = (old.1 - win.1).max(0.0);
            let free_old = min_gap + max_gap;
            let ratio = if free_old > 0.0 {
                min_gap / free_old
            } else {
                0.0
            };
            (lo + ratio * (hi - lo)).clamp(lo, hi)
        }
    }
}

/// The F13-A repositioning decision for ONE frame (pure, testable without an
/// egui context): given the window's drawn rect of the previous frame, the
/// previous and current content rects, the pinned resize reference (if any)
/// and the window's anchors, returns the NEW pin plus the position to persist
/// (if the window must move this frame).
///
/// - `prev_content` is `None` (first frame ever) or the window has no drawn
///   rect yet: nothing to compare against — no pin, no move;
/// - content unchanged from the previous frame (`prev == current`): the main
///   window is not being resized — any pin clears, no move. The NEXT resize
///   pins the then-current state fresh;
/// - first CHANGED frame and no pin yet: the pre-resize state is pinned
///   (`prev_rect`, `prev_content`);
/// - later changed frames (pin exists): the position is recomputed FROM THE
///   PIN every frame — never from the previous frame's drawn rect — so a
///   non-monotonic resize series (Wayland/Web double-buffered configure
///   events) re-derives each intermediate target from the same anchor and
///   cannot accumulate drift.
fn resize_step(
    prev_rect: Option<Rect>,
    prev_content: Option<Rect>,
    content: Rect,
    pin: Option<(Rect, Rect)>,
    anchor: WindowAnchor,
) -> (Option<(Rect, Rect)>, Option<Pos2>) {
    let (Some(prev_content), Some(prev_rect)) = (prev_content, prev_rect) else {
        return (None, None);
    };
    if prev_content == content {
        // Stable frame: the resize is over — the last computed position
        // persists; drop the reference so the next resize pins fresh.
        return (None, None);
    }
    let reference = pin.unwrap_or((prev_rect, prev_content));
    let left_top = reposition_window_pos(reference.0, reference.1, content, anchor);
    (Some(reference), Some(left_top))
}

/// Left-top position that splits the FREE vertical space of `area` around
/// `win_rect` into `ratio` above / `1 - ratio` below (§3.2 first open of the
/// Tools window: 0.4 above, 0.6 below — a bit above center). The horizontal
/// position of the window is kept; a window taller than the area is clamped
/// flush to the top edge. Pure helper of the one-shot first-open placement.
fn first_open_ratio_pos(area: Rect, win_rect: Rect, ratio: f32) -> Pos2 {
    let free = (area.height() - win_rect.height()).max(0.0);
    egui::pos2(win_rect.min.x, area.min.y + ratio.clamp(0.0, 1.0) * free)
}

/// New left-top of a floating window after the available area changed, so
/// that an axis anchored to an edge keeps the dropped gap, a top-left
/// window stays top-left, a centered window stays centered and a
/// bottom-right window stays bottom-right (§3.11).
fn reposition_window_pos(
    prev_rect: Rect,
    prev_area: Rect,
    new_area: Rect,
    anchor: WindowAnchor,
) -> Pos2 {
    egui::pos2(
        reposition_axis(
            (prev_area.min.x, prev_area.max.x),
            (new_area.min.x, new_area.max.x),
            (prev_rect.min.x, prev_rect.max.x),
            anchor.x,
        ),
        reposition_axis(
            (prev_area.min.y, prev_area.max.y),
            (new_area.min.y, new_area.max.y),
            (prev_rect.min.y, prev_rect.max.y),
            anchor.y,
        ),
    )
}

/// Moves a floating window's underlying area to `left_top`.
///
/// `Window::current_pos` cannot be used here: in title-bar mode
/// `Window::show_dyn` discards it every frame (it restores the pre-begin
/// position, which is how title-bar drags are applied). Rewriting the area
/// state right after `Window::show` persists into the next frame instead.
///
/// Also used outside §3.11 for one-shot repositioning of transient tool
/// windows (the Text tool moves its input window to the placed anchor).
pub(super) fn set_window_pos(ctx: &egui::Context, area_id: Id, left_top: Pos2) {
    if let Some(mut state) = AreaState::load(ctx, area_id) {
        state.set_left_top_pos(left_top);
        // Windows live in `Order::Middle` (the `Window`/`Area` default);
        // `Areas::get_mut` is `pub(crate)`, `set_state` is public.
        ctx.memory_mut(|mem| {
            mem.areas_mut()
                .set_state(LayerId::new(Order::Middle, area_id), state)
        });
    }
}

/// Pins a floating window's stored pivot point to `pivot_y` on the y
/// axis (owner bug report 2026-12-15, the Layers window's height resize):
/// egui's own edge-drag resize re-derives the area position through
/// `set_left_top_pos`, which converts through the stored pivot with the
/// LAGGING size — on a pivot-anchored window (`RIGHT_BOTTOM`) a
/// bottom-edge drag pinned the pivot corner (the window grew upward, the
/// dragged edge never followed the pointer) and a top-edge drag doubled
/// the per-frame delta. The Layers window pins the pivot to its ABSOLUTE
/// intended position every drag frame right after `Window::show` (the
/// pointer for a bottom-edge drag, the drag-start bottom edge for a
/// top-edge one), so the dragged edge tracks the pointer and the opposite
/// edge stays. The quirk is recorded in `docs/agents/egui-quirks.md`.
pub(super) fn set_window_pivot_y(ctx: &egui::Context, area_id: Id, pivot_y: f32) {
    if let Some(mut state) = AreaState::load(ctx, area_id)
        && let Some(pivot_pos) = state.pivot_pos.as_mut()
    {
        pivot_pos.y = pivot_y;
        ctx.memory_mut(|mem| {
            mem.areas_mut()
                .set_state(LayerId::new(Order::Middle, area_id), state)
        });
    }
}

/// Placement logic for one floating window, run right after `Window::show`:
///
/// - while the window is dragged by its title bar it follows the pointer
///   freely — §3.11 magnetism never moves a window during the drag and
///   never pulls it flush to an edge;
/// - when the drag ends, each axis whose edge the window was dropped
///   closer than `WINDOW_SNAP_DISTANCE` to a main-window edge is anchored
///   to that edge AT THE DROPPED GAP — the window stays exactly where the
///   user placed it (left wins over right, bottom over top); dropping
///   outside the 2rem zones clears all anchors;
/// - after a main-window resize — and never while dragging — an anchored
///   axis keeps its dropped gap and a free axis keeps its relative
///   placement via the gap-ratio formula, RECOMPUTED FROM A PINNED
///   PRE-RESIZE REFERENCE every resize frame (F13 variant A, owner pick
///   2026-11-16): the reference — the window's and the main window's rect
///   of the last stable frame — is pinned on the first changed frame and
///   cleared on the first stable one, so the non-monotonic content-rect
///   series of Wayland/Web resizes cannot accumulate the per-frame drift
///   that showed as "wobbles". Resizes never anchor, unanchor or move
///   anything flush.
/// - on the very first frame a window with a first-open ratio is shown
///   (§3.2 Tools window), the ratio is applied exactly — the auto-sized
///   height is known only after this first layout, so the position is
///   persisted for the next frame through the same `set_window_pos` path.
pub(super) fn place_floating_window(
    ctx: &egui::Context,
    area_id: Id,
    rect: Rect,
    content: Rect,
    prev_content: Option<Rect>,
    place: &mut WindowPlacement,
) {
    // The title-bar drag response; the same id `window.rs` uses internally.
    let dragging = ctx
        .read_response(area_id.with("__title_click"))
        .is_some_and(|response| response.dragged());

    if dragging {
        place.dragging = true;
        // A user move obsoletes any resize reference; a resize that continues
        // after the drag re-pins from the then-current state.
        place.resizing = None;
    } else if place.dragging {
        // Drag just ended: fix the window where the USER dropped it.
        place.anchor = window_anchor(rect, content, WINDOW_SNAP_DISTANCE);
        place.dragging = false;
        place.resizing = None;
    } else if let Some(ratio) = place.first_open_ratio_y.take() {
        // First frame this window is ever shown: its auto-sized height is
        // now known, so the §3.2 first-open ratio can be applied exactly.
        // `place.rect` is still None here (rect is recorded below), which
        // makes this branch unreachable on every later frame — reopening
        // the window via View never re-fires it.
        let left_top = first_open_ratio_pos(content, rect, ratio);
        set_window_pos(ctx, area_id, left_top);
        place.rect = Some(Rect::from_min_size(left_top, rect.size()));
        return;
    } else {
        // §3.11 repositioning during a main-window resize — F13 variant A:
        // recompute from the PINNED pre-resize reference (see [`resize_step`]).
        let (pin, left_top) = resize_step(
            place.rect,
            prev_content,
            content,
            place.resizing,
            place.anchor,
        );
        place.resizing = pin;
        if let Some(left_top) = left_top {
            #[cfg(feature = "diagnostics")]
            eprintln!(
                "[diagnostics] place {} resize: content={:?} pin={:?} -> left_top={:?}",
                area_id.short_debug_format(),
                content,
                place.resizing,
                left_top
            );
            set_window_pos(ctx, area_id, left_top);
        }
    }
    place.rect = Some(rect);
}

#[cfg(test)]
mod tests;
