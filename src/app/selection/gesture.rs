//! The Select tool's input gesture: the press/drag/release dispatch
//! (rectangle drag, lasso path, the Wand's instant flood), the
//! add (Shift) / subtract (Alt) modifier freeze at press, the move-drag
//! frame tracking, and the region application to the selection. Pure
//! code motion out of the parent (the 2026-12-15 split round): every
//! line moved verbatim, no behavior change.

use eframe::egui::{self, Key, Modifiers, PointerButton, Pos2, Rect};

use super::{App, RegionOp, SelectGesture};
use crate::selection::{self, Region};
use crate::tools::SelectMode;

impl App {
    /// Press/drag/release handling of the Select tool (the dispatch lives
    /// in `draw_canvas`, the same pattern as the freehand and preview
    /// handlers). The two camera flags arrive SPLIT (owner report
    /// 2026-12-02, fifth pass): `panning` is the REAL pan (the
    /// Space/middle drag; the multi-touch session) — it takes the pointer
    /// and cancels the pending gesture — while `dispatch_suppressed` adds
    /// the web tap's duplicate press, which only suppresses THIS pass's
    /// own new dispatch (the Wand's instant flood; a fresh gesture start)
    /// and must never cancel the in-flight gesture the bare press pass
    /// started one pass earlier.
    pub(in crate::app) fn handle_select_input(
        &mut self,
        ui: &egui::Ui,
        rect: Rect,
        response: &egui::Response,
        panning: bool,
        dispatch_suppressed: bool,
    ) {
        let (cursor, primary_pressed, any_released, pointer_moves) = ui.input(|i| {
            (
                i.pointer.latest_pos(),
                i.pointer.button_pressed(PointerButton::Primary),
                i.pointer.any_released(),
                super::super::input::pointer_move_positions(&i.events),
            )
        });
        let (escape, shift, alt) = ui.input(|i| {
            (
                i.key_pressed(Key::Escape),
                i.modifiers.contains(Modifiers::SHIFT),
                i.modifiers.contains(Modifiers::ALT),
            )
        });
        let pos = cursor.map(|c| self.canvas_pos(rect, c));

        // Esc first: cancel a pending gesture, or deselect.
        if escape {
            if matches!(self.select_gesture, SelectGesture::MoveDrag { .. }) {
                self.cancel_select_gesture();
            } else {
                self.select_gesture = SelectGesture::None;
            }
            if !self.selection.is_empty() {
                self.selection.clear();
                self.action_log.push("Deselected");
            }
            return;
        }
        // A REAL pan takes the pointer (the Space/middle-button drag; the
        // multi-touch touch session): a region drag is dropped (nothing
        // was touched), a move restores the lift. The web tap's DUPLICATE
        // press is NOT a pan — cancelling here killed the gesture the
        // bare press pass had started one pass earlier (owner report
        // 2026-12-02: rect/lasso/move could never begin on a phone, the
        // same family as the fourth pass's stroke reset); it only
        // suppresses this pass's own NEW dispatch, gated at the press
        // routing below — the same split the freehand stroke got.
        if panning {
            self.cancel_select_gesture();
            return;
        }

        // The move drag consumes the frame: track the offset (the canvas
        // is not written during the drag — the overlay carries the pixels),
        // commit the stamp on release.
        if let SelectGesture::MoveDrag { grab, offset, .. } = &self.select_gesture {
            let (grab, last) = (*grab, *offset);
            let offset = match pos {
                Some(p) => ((p.x - grab.x).round() as i64, (p.y - grab.y).round() as i64),
                None => last,
            };
            if any_released {
                self.commit_move(offset);
            } else if offset != last {
                self.update_move(offset);
            }
            return;
        }
        // The rectangle drag: the latest pointer wins (the rect is the two
        // corners).
        if let SelectGesture::RectDrag { current, .. } = &mut self.select_gesture {
            if let Some(p) = pos {
                *current = p;
            }
            ui.ctx().request_repaint();
            if any_released {
                let state = std::mem::replace(&mut self.select_gesture, SelectGesture::None);
                if let SelectGesture::RectDrag { start, current, op } = state {
                    self.apply_region(
                        Region::Rect {
                            a: start,
                            b: current,
                        },
                        op,
                    );
                }
            }
            return;
        }
        // The lasso drag: EVERY coalesced move of the frame feeds the path,
        // one canvas point per at least a canvas pixel of travel (the same
        // frame batching the freehand stroke rides). The canvas conversion
        // runs BEFORE the gesture borrow (canvas_pos reads `self`).
        let canvas_moves: Vec<Pos2> = pointer_moves
            .iter()
            .map(|screen| self.canvas_pos(rect, *screen))
            .collect();
        if let SelectGesture::LassoDrag { points, .. } = &mut self.select_gesture {
            for p in canvas_moves {
                if points.last().is_none_or(|last| last.distance(p) >= 1.0) {
                    points.push(p);
                }
            }
            ui.ctx().request_repaint();
            if any_released {
                let state = std::mem::replace(&mut self.select_gesture, SelectGesture::None);
                if let SelectGesture::LassoDrag { points, op } = state {
                    self.apply_region(Region::Lasso { points }, op);
                }
            }
            return;
        }

        // No pending gesture: a press routes to a move or a region drag.
        if !primary_pressed || !response.hovered() {
            return;
        }
        // The web tap's duplicate press never dispatches a NEW action: the
        // Wand would re-apply (the Fill double-fire rule), and the in-
        // flight gesture arms above already returned — this gate only
        // answers gesture-less press passes (a gesture the bare press
        // pass started can no longer be reached here).
        if dispatch_suppressed {
            return;
        }
        let Some(p) = pos else {
            return;
        };
        // The modifiers win over the move: pressing inside the selection
        // WITH Shift/Alt still edits the region set.
        let op = if shift {
            RegionOp::Add
        } else if alt {
            RegionOp::Subtract
        } else {
            RegionOp::Replace
        };
        if op == RegionOp::Replace && self.selection.contains(p) {
            self.start_move(p);
            return;
        }
        match self.tools.select_mode {
            SelectMode::Rect => {
                self.select_gesture = SelectGesture::RectDrag {
                    start: p,
                    current: p,
                    op,
                };
            }
            SelectMode::Lasso => {
                self.select_gesture = SelectGesture::LassoDrag {
                    points: vec![p],
                    op,
                };
            }
            SelectMode::Wand => {
                // The wand is instant (owner request 2026-11-23: the
                // Paint.NET click-select): the flood runs AT PRESS, no drag
                // state. Pressing inside the selection still re-wands (the
                // move gesture stays a Rect/Lasso-mode affordance).
                let region = self.wand_region(p);
                self.apply_region(region, op);
            }
        }
    }

    /// Floods the clicked color band on the ACTIVE LAYER (the layer the
    /// fill paints — not the composite) and packs the reached pixels as a
    /// [`Region::Wand`]. A click off the canvas or an empty flood yields an
    /// empty pixel set — the same degenerate rule the lasso click follows
    /// (a replace with it deselects).
    fn wand_region(&self, p: Pos2) -> Region {
        let seed = (p.x.floor() as i64, p.y.floor() as i64);
        let tolerance = crate::selection::tolerance_from_percent(self.tools.flood_tolerance_pct);
        let pixels = {
            let pm = self.layers.active().pixmap();
            let (width, height) = (pm.width(), pm.height());
            selection::flood_pixels(width, height, seed, tolerance, |px, py| {
                crate::tools::pick_color(pm, px as u32, py as u32)
            })
        };
        Region::Wand { pixels }
    }

    /// Applies a finished region gesture to the selection. A replace with
    /// an EMPTY region (a plain lasso click — fewer than 3 points)
    /// deselects; a rect click selects its one pixel.
    fn apply_region(&mut self, region: Region, op: RegionOp) {
        let (width, height) = (self.canvas.width, self.canvas.height);
        let empty = region.pixel_rect().is_none();
        match op {
            RegionOp::Replace => {
                if empty {
                    self.selection.replace(None, width, height);
                    self.action_log.push("Deselected");
                } else {
                    self.selection.replace(Some(region), width, height);
                    self.action_log.push("Selection replaced");
                }
            }
            RegionOp::Add => {
                if !empty {
                    self.selection.add(region, width, height);
                    self.action_log.push("Selection added");
                }
            }
            RegionOp::Subtract => {
                if !empty {
                    self.selection.subtract(region, width, height);
                    self.action_log.push("Selection subtracted");
                }
            }
        }
    }
}
