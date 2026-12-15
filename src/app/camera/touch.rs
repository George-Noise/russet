//! The MULTI-TOUCH gesture half of the viewport (the F20 web slices,
//! owner requests 2026-11-25/26): the pure session machine
//! ([`TouchGesture`]) behind `handle_touch_gesture` — two or more fingers
//! PAN by the average movement and PINCH-zoom by the spreading distance
//! ratio, the session stays "panning" until the last finger lifts, the
//! SECOND finger's raw-stream landing fires the takeover flag (the revert
//! lives in [`super::super::input::touch_takeover`]), and the web
//! pipeline's per-tap duplicate press is deduped. Pure code motion out of
//! the parent (the 2026-12-15 split round): every line moved verbatim, no
//! behavior change.

use eframe::egui::{self, Pos2, Rect, Vec2};

use super::super::App;

impl App {
    /// The MULTI-TOUCH gesture step (owner requests 2026-11-25/2026-11-26,
    /// the F20 web slices): while TWO OR MORE fingers are down egui
    /// reports a multi-touch gesture — its `translation_delta` (the
    /// average movement of all touch points) pans the view, the content
    /// following the fingers (the same convention as the mouse drag pan
    /// above), and its `zoom_delta` (the ratio of the touches' average
    /// pairwise distance to the previous frame's) is the PINCH zoom: a
    /// phone user has neither keyboard nor wheel, so the same two fingers
    /// carry BOTH jobs — dragging them pans, spreading/pinching them
    /// zooms. The takeover and the suppression, though, ride the RAW
    /// Touch stream (owner bug reports 2026-11-26: a real phone's fingers
    /// land in DIFFERENT frames and the gesture may engage LATE or never,
    /// and the third pass found the web pipeline's own shape — the tap's
    /// first press runs in a pass of its own BEFORE any touch event
    /// exists): the SECOND finger's landing frame
    /// ([`TouchGestureFrame::second_finger`]) reverts everything the
    /// touch session has painted so far
    /// ([`App::touch_takeover`]), and the
    /// session stays "panning"
    /// ([`TouchGestureFrame::session`]) — no stroke starts or resumes
    /// — until the last finger lifts, gesture or no gesture. The web
    /// pipeline's per-tap DOUBLE press (the browser's real `pointerdown`
    /// in its own pass, then the touchstart's emulated press) is deduped
    /// by [`TouchGestureFrame::press_duplicate`] so a stateless click
    /// tool (Fill) fires once per tap. egui itself zeroes BOTH deltas on
    /// the frames the finger COUNT changes (finger add/remove
    /// re-baselines the average), so no debounce is needed on this side
    /// either.
    pub(in crate::app) fn handle_touch_gesture(
        &mut self,
        ui: &egui::Ui,
        panel_rect: Rect,
    ) -> TouchGestureFrame {
        let (multi, touches_down, primary_pressed, fold) = ui.input(|i| {
            (
                i.multi_touch(),
                i.any_touches(),
                i.pointer.primary_pressed(),
                fold_touch_ids(&i.raw.events),
            )
        });
        let frame = self
            .touch_gesture
            .step(&fold.0, &fold.1, touches_down, primary_pressed, multi);
        // The ROLLING takeover baseline (owner report 2026-11-26, third
        // pass: the old birth-pass latch came one pass too late for
        // instant tools — the web pipeline runs a tap's first press in
        // its OWN pass, before any Touch event exists, so a Fill fired
        // and recorded its node BEFORE the touch session's birth could
        // latch anything, and the takeover could never revert it):
        // latched at every QUIET pass (no touches down, pointer up) and
        // at every FRESH primary press with no touches down — always
        // BEFORE the same pass's tool dispatch (which runs later in
        // `draw_canvas`), so it is the last stable PRE-TAP state of the
        // active layer: head + Tool Log length. The SECOND finger's
        // landing frame (`frame.second_finger`, handled by the caller in
        // `draw_canvas`) reverts the active layer's history to this
        // baseline — see [`App::touch_takeover`].
        let quiet = !touches_down && !ui.input(|i| i.pointer.any_down());
        let fresh_press = primary_pressed && !touches_down;
        if quiet || fresh_press {
            self.touch_baseline = Some((
                self.layers.active_layer(),
                self.layers.head(),
                self.action_log.items().len(),
            ));
        }
        // Zoom FIRST, pan SECOND — the exact fingers-follow math: scaling
        // around the OLD midpoint keeps the canvas point that was under it
        // fixed there, and the pan delta (the midpoint's own movement)
        // then carries it to the NEW midpoint. (Applied in the other order
        // the anchor would read the already-shifted canvas and the content
        // would drift off the fingers by (f-1)·delta each frame.)
        if frame.zoom_factor != 1.0 && frame.zoom_factor.is_finite() {
            // The anchor is the PREVIOUS frame's gesture center (see
            // [`TouchGestureFrame::anchor`]); `None` (no prior center —
            // practically only a re-baselined first frame, whose factor is
            // 1.0 anyway) takes `set_zoom`'s plain panel-center path.
            // `is_finite` guards a degenerate device report: egui computes
            // the ratio of two average distances, and two fingers resting
            // on the SAME point make the previous average 0 — the ratio
            // turns inf (or 0/0 NaN) and would poison the zoom state;
            // the frame is dropped instead.
            self.set_zoom(self.zoom * frame.zoom_factor, frame.anchor, panel_rect);
            ui.ctx().request_repaint();
        }
        if frame.delta != Vec2::ZERO {
            self.pan += frame.delta;
            ui.ctx().request_repaint();
        }
        frame
    }
}

/// The multi-touch gesture session (owner requests 2026-11-25/2026-11-26,
/// the F20 web slices; the pure machine behind
/// [`App::handle_touch_gesture`]). egui's `multi_touch()` reports a gesture
/// while two or more fingers are down; this state keeps the SESSION alive
/// after the gesture proper ends (one finger still down): the whole rest of
/// the touch session counts as "panning", so the leftover finger cannot
/// resume painting until every finger has lifted (the standard paint-app
/// convention). `second_finger` flags the second finger's landing frame —
/// the takeover moment, on which the caller REVERTS everything the touch
/// session has painted so far ([`App::touch_takeover`]; the previous
/// convention — committing the in-flight stroke, the painted pixels
/// staying — was the owner's bug report 2026-11-26; the third pass made
/// the revert a REMOVAL — no node at all). The state also remembers the
/// PREVIOUS frame's gesture center — the pinch zoom's anchor (see
/// [`TouchGestureFrame::anchor`]) — and whether a BARE primary press (a
/// press observed with NO touch down) was seen since the last quiet pass,
/// which is what identifies the web pipeline's per-tap DUPLICATE press
/// (see [`TouchGestureFrame::press_duplicate`]). Pure so the convention is
/// unit-testable without an egui context; App carries it next to `pan`
/// (like `PanKeyLatch`).
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::app) struct TouchGesture {
    /// The touch ids the raw stream says are on the glass RIGHT NOW —
    /// [`fold_touch_ids`] of each frame's `Event::Touch` stream adds ids
    /// on `Start` and removes them on `End`/`Cancel` (a `Move` carries no
    /// id change). The set is the machine's own truth, reconciled against
    /// egui's `any_touches()` each step.
    active: Vec<egui::TouchId>,
    /// Has this touch session already seen a SECOND finger? Set on the
    /// 1→2 id transition (or a `multi_touch()` report — whichever
    /// comes first) and held until the last finger lifts; while it holds,
    /// the caller suppresses all tool input for the session.
    poisoned: bool,
    /// The PREVIOUS gesture frame's center — the pinch zoom's anchor.
    prev_center: Option<Pos2>,
    /// Was a primary press seen with NO touch down since the last quiet
    /// pass (a pass with no touches and no press)? The WEB backend fires
    /// a tap's press TWICE — the browser's real `pointerdown` runs a
    /// whole app pass in its own handler BEFORE the `touchstart`'s
    /// emulated press — so the SECOND press of a tap arrives while the
    /// touch is already down; on native winit the one emulated press
    /// arrives in the SAME pass as the touch, so the flag is always
    /// false there when it matters and the single press dispatches.
    /// This flag is what separates "the same tap's duplicate" (suppress)
    /// from "a fresh interaction's first press" (dispatch).
    bare_press_seen: bool,
}

/// What one frame of [`TouchGesture::step`] decided.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::app) struct TouchGestureFrame {
    /// The pan delta to apply THIS frame — zero on every frame without an
    /// active multi-touch gesture, including the finger-count-change
    /// frames where egui itself zeroes the delta.
    pub(in crate::app) delta: Vec2,
    /// The pinch zoom factor to apply THIS frame — a MULTIPLICATIVE
    /// ratio (1.0 = none; > 1 spread, < 1 pinch), zeroed to 1.0 by egui
    /// on the finger-count-change frames exactly like `delta`.
    pub(in crate::app) zoom_factor: f32,
    /// The PREVIOUS frame's gesture center — the zoom's anchor: keeping
    /// THAT screen point fixed while scaling by `zoom_factor`, THEN
    /// applying `delta`, lands the canvas point that was under the old
    /// midpoint exactly under the new one (the content follows the
    /// fingers). `None` when no gesture frame preceded this one
    /// (practically only a re-baselined first frame — its `zoom_factor`
    /// is 1.0 anyway, so the anchor is never read there).
    pub(in crate::app) anchor: Option<Pos2>,
    /// True on the frame the SECOND finger lands — the takeover
    /// moment: the raw Touch stream's 1→2 id transition (a simultaneous
    /// landing births AND takes over in one pass), or the first
    /// `multi_touch()` report if the raw fold somehow missed the starts.
    /// The caller reverts the session's tool marks
    /// ([`App::touch_takeover`]) and the session turns "panning" from
    /// this frame.
    pub(in crate::app) second_finger: bool,
    /// True while the touch session is POISONED — a second finger has
    /// landed and not every finger has lifted yet — the caller treats it
    /// as "panning" (no stroke starts or resumes). A lone-finger drawing
    /// session never poisons; the leftover finger of a pinch keeps the
    /// poison until it too lifts.
    pub(in crate::app) session: bool,
    /// True on a pass whose primary press is the WEB pipeline's per-tap
    /// DUPLICATE — a press observed while a touch is already down AND a
    /// BARE press (no touch) was seen since the last quiet pass. eframe-web
    /// fires each tap twice: the browser's real `pointerdown` runs the
    /// app pass synchronously in its own handler (before ANY touch event
    /// exists), and the following `touchstart` pushes a second,
    /// emulated press alongside the Touch start. A stateless click tool
    /// (Fill) would fire on BOTH presses (owner report 2026-11-26, third
    /// pass: "the fill applies twice on a single finger's touch") — the
    /// caller suppresses the tool dispatch for this pass instead. On
    /// native winit the touch and its one emulated press share a pass, so
    /// the flag never fires there: the single press dispatches normally.
    pub(in crate::app) press_duplicate: bool,
}

impl TouchGesture {
    /// The derived session state: poisoned AND some finger still on the
    /// glass — what the caller's "panning" gate reads (the frame carries
    /// it as `session`; this accessor is for between-pass assertions).
    pub(super) fn session_live(&self) -> bool {
        self.poisoned && !self.active.is_empty()
    }

    /// One frame's decision. `started`/`ended` are the frame's raw
    /// Touch-stream id changes ([`fold_touch_ids`] of `i.raw.events`),
    /// `any_touches` is egui's authoritative "is any finger down"
    /// (reconciles the id set), `primary_pressed` is whether the pointer
    /// pressed Primary this pass, and `multi` is the frame's multi-touch
    /// info — `Some` exactly while a two-plus-finger gesture is
    /// underway — egui computes `translation_delta` and `zoom_delta`
    /// against the previous gesture state, zeroing BOTH on
    /// finger-count-change frames. The takeover and the suppression are
    /// decided from the RAW ids alone: a second finger that lands while
    /// the gesture has not (yet) engaged still fires `second_finger` and
    /// poisons the session (owner report 2026-11-26: a phone's fingers
    /// land in DIFFERENT frames, and the gesture may never engage).
    pub(super) fn step(
        &mut self,
        started: &[egui::TouchId],
        ended: &[egui::TouchId],
        any_touches: bool,
        primary_pressed: bool,
        multi: Option<egui::MultiTouchInfo>,
    ) -> TouchGestureFrame {
        // The raw fold: remove the ended ids, add the started ones (the
        // set is order-proof — an End and a Start of the same id in one
        // frame leaves it down, a re-Start of a live id is a no-op).
        for id in ended {
            self.active.retain(|a| a != id);
        }
        for id in started {
            if !self.active.contains(id) {
                self.active.push(*id);
            }
        }
        // Reconcile with egui's touch state: if no finger is down there,
        // the whole set is stale (a missed End/Cancel) — clear it, so a
        // lost end cannot wedge the session poisoned forever.
        if !any_touches {
            self.active.clear();
        }
        // The web pipeline's per-tap DOUBLE press, deduped (owner report
        // 2026-11-26, third pass: "the fill applies twice on a single
        // finger's touch"): a press observed while a touch is already
        // down, AFTER a bare press (no touch) was seen, is the tap's
        // SECOND press — the tap already dispatched on the bare one. The
        // bookkeeping runs BEFORE `second_finger`/poison so a takeover
        // pass's own emulated press counts as a duplicate too. Native
        // winit never trips this (its one emulated press shares the
        // touch's own pass, so no bare press precedes it).
        let press_duplicate = primary_pressed && !self.active.is_empty() && self.bare_press_seen;
        if primary_pressed && self.active.is_empty() {
            self.bare_press_seen = true;
        }
        // A quiet pass (no touch, no press) ends the interaction: the
        // next bare press is a fresh tap's first press, not a duplicate.
        if !any_touches && !primary_pressed {
            self.bare_press_seen = false;
        }
        // The second finger: the 1→2 raw transition, or the gesture report
        // as a belt-and-braces fallback (a seeded gesture implies two
        // live touches, so the fold must have seen the starts).
        let second_finger = !self.poisoned && (self.active.len() >= 2 || multi.is_some());
        if second_finger {
            self.poisoned = true;
        }
        // The session ends with the last finger: the poison lifts only
        // when the glass is empty again.
        if self.active.is_empty() {
            self.poisoned = false;
            self.prev_center = None;
        }
        let (delta, zoom_factor, anchor) = match multi {
            Some(m) => {
                // The zoom anchors at the PREVIOUS center (the exact
                // content-follows-the-fingers math — see
                // `TouchGestureFrame::anchor`); this frame's center becomes
                // the next frame's previous.
                let anchor = self.prev_center;
                self.prev_center = Some(m.center_pos);
                (m.translation_delta, m.zoom_delta, anchor)
            }
            None => (Vec2::ZERO, 1.0, None),
        };
        TouchGestureFrame {
            delta,
            zoom_factor,
            anchor,
            second_finger,
            session: self.session_live(),
            press_duplicate,
        }
    }
}

/// The raw Touch stream's per-frame fold: which touch ids STARTED this
/// frame, which ENDED (`End` or `Cancel` — both take the finger off the
/// glass). `Move` events carry no id change, and multiple coalesced
/// events of one id in a frame fold to the same result. Feeding
/// [`TouchGesture::step`] from THIS fold — not from egui's gesture —
/// is what makes the takeover and the suppression independent of the
/// gesture's backend-specific seeding (owner report 2026-11-26).
pub(super) fn fold_touch_ids(events: &[egui::Event]) -> (Vec<egui::TouchId>, Vec<egui::TouchId>) {
    let mut started = Vec::new();
    let mut ended = Vec::new();
    for event in events {
        if let egui::Event::Touch { id, phase, .. } = event {
            match phase {
                egui::TouchPhase::Start => {
                    if !started.contains(id) {
                        started.push(*id);
                    }
                }
                egui::TouchPhase::End | egui::TouchPhase::Cancel => {
                    if !ended.contains(id) {
                        ended.push(*id);
                    }
                }
                egui::TouchPhase::Move => {}
            }
        }
    }
    (started, ended)
}
