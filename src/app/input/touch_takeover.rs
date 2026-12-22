//! The multi-touch TAKEOVER's revert machinery (the input-side half of
//! the touch session — the machine itself is `camera/touch.rs`'s
//! `TouchGesture`, the REAL-pipeline regressions in
//! `camera/tests/touch_takeover*.rs`): the second finger's landing frame
//! hands the session to the camera, and the attempt must leave NOTHING —
//! no pixels, no history node, no fork, no Tool Log row, no pending
//! gesture. Pure code motion out of the parent (the 2026-12-15 split
//! round): every line moved verbatim, no behavior change.

use super::super::App;

impl App {
    /// The multi-touch TAKEOVER (owner bug reports 2026-11-26, three
    /// passes: "the selected tool is still used during zoom/pan", then
    /// "fingers land at different times", then "a new node is still
    /// created — no node should happen at all"): the second finger's
    /// landing frame hands the touch session to the camera — and the
    /// attempt must leave NOTHING: no pixels, no history node, no fork,
    /// no Tool Log row, no pending gesture.
    ///
    /// 1. Any in-flight freehand stroke is DISCARDED, never committed —
    ///    the old commit-then-revert left an ordinary tree fork behind
    ///    (the owner's "a new node is still created" report).
    /// 2. Every node the session created — a Fill that fired on the
    ///    first finger's press pass, covered by the ROLLING pre-tap
    ///    BASELINE ([`App::touch_baseline`], latched before the press's
    ///    own dispatch) — is REMOVED (`remove_last`, not `undo`): the
    ///    tree returns to its exact pre-tap shape, no fork left for a
    ///    redo to resurface.
    /// 3. The active layer's pixels restore from the baseline head's
    ///    snapshot — the wet stroke pixels and the fills all revert.
    /// 4. The Tool Log rows the session pushed truncate back to the
    ///    baseline's length; the pending visual states a first finger
    ///    may have opened are cancelled (the Line/Shape preview, the
    ///    Text entry, the Select gesture, the pending paste).
    ///
    /// The session's own suppression (the caller's `panning` flag) keeps
    /// every later gesture frame paint-free until the last finger lifts.
    pub(in crate::app) fn touch_takeover(&mut self) {
        self.reset_stroke_state();
        self.cancel_preview();
        self.cancel_text_edit();
        self.cancel_select_gesture();
        self.cancel_paste();
        if let Some((layer, baseline, log_len)) = self.touch_baseline
            && self.layers.active_layer() == layer
            && self.layers.head_descends_from(baseline)
        {
            while self.layers.head() != baseline && self.layers.remove_last().is_some() {}
            self.action_log.truncate_to(log_len);
        }
        // The pixel restore runs regardless: an in-flight stroke's wet
        // pixels sit on the layer even when no node was ever recorded,
        // and the (now baseline-) head's snapshot reverts them too.
        self.restore_active_layer_state();
        self.dirty = true;
        self.ctx.request_repaint();
    }
}
