//! Modal dialogs (SPEC §3.7 / §3.8): "New", "Resize Canvas", the
//! unsaved-changes confirmation and the "Error" popup. All of them are
//! built through [`dialog_window`] (centered on the main window, owner
//! request 2026-11-15) and all their affirmative/dismissive button rows go
//! through [`dialog_button_row`] (owner request 2026-11-13: the IBM Carbon
//! / Apple HIG / Google Material order — right-aligned, the primary button
//! rightmost; the Text tool window and the Delete-layer confirmation use
//! the same helpers). A child module of `app`, so it can touch `App`'s
//! private fields; `app.rs` stays the orchestrator.

use eframe::egui::{self, Align2, AreaState, Context, Id, LayerId, Order};

use super::App;
use super::document::{MAX_CANVAS, MIN_CANVAS, PendingAction};
use crate::history_tree::{ResizeAnchor, ResizeFilter, ResizeMode};

/// The GitHub repository the About window links (owner request 2026-11-18):
/// the `ui.hyperlink_to` target — opens the system browser on native builds
/// (eframe's `links` feature) and a new tab on web.
pub(super) const ABOUT_REPO_URL: &str = "https://github.com/George-Noise/russet";

/// The About window hyperlink's visible label (owner request 2026-11-18).
pub(super) const ABOUT_REPO_LABEL: &str = "GitHub: George-Noise/russet";

/// The About window's one-line description (owner request 2026-11-18: the
/// window must say the project is written in Rust — SPEC §3.1 / §7.20).
pub(super) const ABOUT_DESCRIPTION: &str =
    "A tiny bitmap paint program written in Rust with egui/eframe.";

/// Stable area id of a modal dialog (needed to reset its stored position
/// on close — see [`forget_dialog_position`]).
pub(super) fn dialog_id(name: &str) -> Id {
    // `Id::new` is deprecated in egui 0.37; `Id::unique` is its
    // deterministic replacement (same hash every frame — stable ids are
    // what lets [`forget_dialog_position`] address the area).
    Id::unique(format!("russet_dialog_{name}"))
}

/// The shared builder of every modal dialog (SPEC §3.7–§3.8): not
/// collapsible, not resizable, and positioned so that it ARISES at the
/// main window's center (owner request 2026-11-15: dialogs
/// "appear centered on the main window", not at egui's cascade position
/// slightly right/below of the floating windows). The CENTER_CENTER pivot
/// makes `default_pos` mean "put the dialog's center here", so the center
/// lands exactly on `content_rect().center()` even before the window size
/// is known. While open the dialog stays draggable like any other window;
/// [`forget_dialog_position`] on every close path re-centers the NEXT open.
pub(super) fn dialog_window<'a>(title: &'a str, id: Id, ctx: &'a Context) -> egui::Window<'a> {
    egui::Window::new(title)
        .id(id)
        .collapsible(false)
        .resizable(false)
        .pivot(Align2::CENTER_CENTER)
        .default_pos(ctx.content_rect().center())
}

/// Wipes a dialog's stored area position. Called on EVERY close path of a
/// modal dialog, so the next open consumes `default_pos` again and is
/// centered (egui keeps an `AreaState` for an area that was shown before;
/// `default_pos` is only ever consumed while `pivot_pos` is None — the
/// fresh-state condition). Runs AFTER `Window::show` on the closing frame:
/// the next frame the dialog is skipped entirely, so nothing re-stores a
/// position. A fresh [`AreaState`] is exactly what `Area::begin` sees
/// before the first show ever (same field pattern as egui's own fallback).
pub(super) fn forget_dialog_position(ctx: &Context, id: Id) {
    ctx.memory_mut(|mem| {
        mem.areas_mut().set_state(
            LayerId::new(Order::Middle, id),
            AreaState {
                pivot_pos: None,
                pivot: Align2::CENTER_CENTER,
                size: None,
                interactable: true,
                last_became_visible_at: None,
            },
        );
    });
}

impl App {
    pub(super) fn new_dialog(&mut self, ctx: &Context) {
        if !self.show_new_dialog {
            return;
        }
        let mut open = true;
        let mut ok = false;
        let mut cancel = false;
        let id = dialog_id("new");
        dialog_window("New", id, ctx)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Width");
                    ui.add(
                        egui::DragValue::new(&mut self.new_width)
                            .range(MIN_CANVAS as f32..=MAX_CANVAS as f32)
                            .speed(1.0)
                            .max_decimals(0),
                    );
                });
                ui.horizontal(|ui| {
                    ui.label("Height");
                    ui.add(
                        egui::DragValue::new(&mut self.new_height)
                            .range(MIN_CANVAS as f32..=MAX_CANVAS as f32)
                            .speed(1.0)
                            .max_decimals(0),
                    );
                });
                let (ok_hit, cancel_hit) = dialog_button_row(ui, "OK", "Cancel");
                ok = ok_hit;
                cancel = cancel_hit;
            });
        if ok {
            let width = self.new_width.round() as u32;
            let height = self.new_height.round() as u32;
            self.reset_canvas(width, height);
            self.show_new_dialog = false;
            forget_dialog_position(ctx, id);
        } else if cancel || !open {
            self.show_new_dialog = false;
            forget_dialog_position(ctx, id);
        }
    }

    /// "Resize Canvas…" (the Canvas menu): prefill the fields from the
    /// current canvas and reset every choice to its default (Canvas mode,
    /// center anchor, bicubic filter, aspect lock on) — the anchor is BACK
    /// with the 2026-12-16 restoration (owner request in chat) and keeps
    /// its pre-rework default, the Paint.NET convention.
    pub(super) fn open_resize_dialog(&mut self) {
        let (width, height) = self.layers.canvas_size();
        self.resize_width = width as f32;
        self.resize_height = height as f32;
        self.resize_mode = ResizeMode::Canvas;
        self.resize_anchor = ResizeAnchor::Center;
        self.resize_filter = ResizeFilter::Bicubic;
        self.resize_aspect = true;
        self.show_resize_dialog = true;
    }

    pub(super) fn resize_dialog(&mut self, ctx: &Context) {
        if !self.show_resize_dialog {
            return;
        }
        let mut open = true;
        let mut ok = false;
        let mut cancel = false;
        let id = dialog_id("resize");
        // Aspect-lock anchor: the canvas ratio at dialog open (the fields
        // are prefilled from the canvas, so the lock keeps THAT ratio).
        let canvas_ratio = self.canvas.height as f32 / self.canvas.width as f32;
        let (w0, h0) = (self.resize_width, self.resize_height);
        // The ratio buttons' reference size: the CURRENT canvas — every
        // click recomputes both fields from it, whatever they hold.
        let canvas = self.layers.canvas_size();
        dialog_window("Resize Canvas", id, ctx)
            .open(&mut open)
            .show(ctx, |ui| {
                // The mode switch sits at the very top (owner request
                // 2026-12-23): two padded buttons, the chosen one painting
                // the selection fill; the stretch one stays disabled until
                // the Image-size mode is verified (DEBTS-functional F30).
                let (_, chosen) = resize_mode_buttons(ui, self.resize_mode);
                if let Some(mode) = chosen {
                    self.resize_mode = mode;
                }
                ui.horizontal(|ui| {
                    ui.label("Width");
                    ui.add(
                        egui::DragValue::new(&mut self.resize_width)
                            .range(MIN_CANVAS as f32..=MAX_CANVAS as f32)
                            .speed(1.0)
                            .max_decimals(0),
                    );
                    ui.label("Height");
                    ui.add(
                        egui::DragValue::new(&mut self.resize_height)
                            .range(MIN_CANVAS as f32..=MAX_CANVAS as f32)
                            .speed(1.0)
                            .max_decimals(0),
                    );
                });
                // The canvas-ratio buttons (owner request 2026-12-23):
                // each sets BOTH fields relative to the canvas size in
                // plain Rust integer math — division truncates, the
                // result clamps into the canvas bounds. A same-frame
                // two-field write also keeps the Image-mode aspect lock
                // out of the way (both fields "changed", so they win
                // as-is).
                ui.horizontal(|ui| {
                    ui.weak("Canvas:");
                    for (label, div, mul) in RATIO_BUTTONS {
                        let response = ui.button(label);
                        if response.clicked() {
                            let (w, h) = ratio_target(canvas, (div, mul));
                            self.resize_width = w as f32;
                            self.resize_height = h as f32;
                        }
                        let hint = if mul > 1 {
                            format!("Canvas size x {mul}")
                        } else if div > 1 {
                            format!("Canvas size / {div} (whole points)")
                        } else {
                            "The current canvas size".to_owned()
                        };
                        response.on_hover_text(hint);
                    }
                });
                if self.resize_mode == ResizeMode::Canvas {
                    // The Paint.NET 3×3 anchor is BACK (owner request
                    // 2026-12-16, the same-day restoration): which part of
                    // the picture stays in place while the canvas rect
                    // repositions over the content plane. The layers'
                    // pixels never move — a mismatched layer fits lazily
                    // when drawn on.
                    ui.label("Anchor — the part that stays in place");
                    anchor_grid(ui, &mut self.resize_anchor);
                    ui.weak(
                        "Layers keep their pixels; a mismatched layer fits lazily when drawn on.",
                    );
                } else {
                    ui.checkbox(&mut self.resize_aspect, "Maintain aspect ratio");
                    ui.label("Resampling");
                    ui.horizontal(|ui| {
                        ui.radio_value(
                            &mut self.resize_filter,
                            ResizeFilter::Nearest,
                            "Nearest neighbor",
                        );
                        ui.radio_value(&mut self.resize_filter, ResizeFilter::Bilinear, "Bilinear");
                    });
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut self.resize_filter, ResizeFilter::Bicubic, "Bicubic");
                        ui.radio_value(&mut self.resize_filter, ResizeFilter::Lanczos3, "Lanczos3");
                    });
                }
                let (ok_hit, cancel_hit) = dialog_button_row(ui, "OK", "Cancel");
                ok = ok_hit;
                cancel = cancel_hit;
            });
        // Aspect lock (Image mode only): whichever field the user CHANGED
        // this frame drives the other one along the canvas ratio.
        if self.resize_mode == ResizeMode::Image && self.resize_aspect && !ok && !cancel {
            let (w, h) = aspect_linked(w0, h0, self.resize_width, self.resize_height, canvas_ratio);
            self.resize_width = w;
            self.resize_height = h;
        }
        if ok {
            self.apply_resize(
                self.resize_mode,
                self.resize_width.round() as u32,
                self.resize_height.round() as u32,
                self.resize_anchor,
                self.resize_filter,
            );
            self.show_resize_dialog = false;
            forget_dialog_position(ctx, id);
        } else if cancel || !open {
            self.show_resize_dialog = false;
            forget_dialog_position(ctx, id);
        }
    }

    /// The unsaved-changes gate (SPEC §3.7): the SAME dialog guards New,
    /// Open AND the app's own close (owner request 2026-12-28 — the ✕ /
    /// Alt+F4 / File ▸ Exit close parks [`PendingAction::Close`] from
    /// `App::gate_close_request` and completes here). The question names
    /// the action it guards; OK (rightmost) confirms it — for the close
    /// the confirmation discards (the dirty flag drops — its protection
    /// is consumed) and sends `ViewportCommand::Close`, which turns into
    /// the platform Close event the pass after, where the now-clean
    /// document lets eframe quit. Cancel keeps the app open as-is.
    pub(super) fn discard_dialog(&mut self, ctx: &Context) {
        let Some(action) = self.pending_action else {
            return;
        };
        let mut confirmed = false;
        let mut cancel = false;
        let id = dialog_id("unsaved");
        let question = match action {
            PendingAction::New | PendingAction::Open => {
                "You have unsaved changes. Discard them and continue?"
            }
            PendingAction::Close => "You have unsaved changes. Discard them and close?",
        };
        dialog_window("Unsaved Changes", id, ctx).show(ctx, |ui| {
            ui.label(question);
            let (ok_hit, cancel_hit) = dialog_button_row(ui, "OK", "Cancel");
            confirmed = ok_hit;
            cancel = cancel_hit;
        });
        if confirmed {
            self.pending_action = None;
            forget_dialog_position(ctx, id);
            match action {
                PendingAction::New => self.open_new_dialog(),
                PendingAction::Open => self.open_now(ctx),
                PendingAction::Close => {
                    self.dirty = false;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        } else if cancel {
            self.pending_action = None;
            forget_dialog_position(ctx, id);
        }
    }

    pub(super) fn error_dialog(&mut self, ctx: &Context) {
        let Some(message) = self.error_popup.clone() else {
            return;
        };
        let mut close = false;
        let id = dialog_id("error");
        dialog_window("Error", id, ctx).show(ctx, |ui| {
            ui.label(message);
            let (close_hit, _) = dialog_button_row(ui, "OK", "");
            close = close_hit;
        });
        if close {
            self.error_popup = None;
            forget_dialog_position(ctx, id);
        }
    }

    /// The "Paste Image" question (owner request 2026-12-23, the F18
    /// OS-interop half): an OS-clipboard image LARGER than the canvas in
    /// either axis parks in `App::pending_paste_image` and asks here —
    /// **Scale to fit** resamples the piece down to the largest
    /// canvas-fitting size (the aspect kept, the resize machinery's
    /// Lanczos3), **Full size** floats it at native size (the commit
    /// clips the overflow to the canvas — the drag doubles as the
    /// crop-by-placement tool), **Cancel** / ✕ drops the piece (the
    /// in-app clipboard untouched). The hotkey ladder stands down while
    /// the question is open (`App::handle_hotkeys`), a document reset
    /// cancels it ([`clipboard`](super::clipboard)). Built through the
    /// shared helpers; the three-button row keeps the dialog
    /// convention — the primary (Scale to fit) RIGHTMOST.
    pub(super) fn paste_image_dialog(&mut self, ctx: &Context) {
        let Some(image) = self.pending_paste_image.as_ref() else {
            return;
        };
        let (image_w, image_h) = (image.width(), image.height());
        let (canvas_w, canvas_h) = (self.canvas.width, self.canvas.height);
        let mut open = true;
        let (mut scaled, mut full, mut cancel) = (false, false, false);
        let id = dialog_id("paste_image");
        dialog_window("Paste Image", id, ctx)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(format!(
                    "The pasted image is {}×{} px, the canvas is {}×{} px.",
                    image_w, image_h, canvas_w, canvas_h
                ));
                ui.label(
                    "Scale it down to fit, keep it full size \
                     (the overflow clips at the paste), or cancel.",
                );
                // Three answers, the primary rightmost: the row is laid
                // out left-to-right, so the LAST button added lands at
                // the right edge.
                ui.horizontal(|ui| {
                    cancel = ui.button("Cancel").clicked();
                    full = ui.button("Full size").clicked();
                    scaled = ui.button("Scale to fit").clicked();
                });
            });
        if scaled {
            self.paste_image_scaled();
            forget_dialog_position(ctx, id);
        } else if full {
            self.paste_image_full_size();
            forget_dialog_position(ctx, id);
        } else if cancel || !open {
            self.cancel_paste_image();
            forget_dialog_position(ctx, id);
        }
    }

    /// The "About Russet" window (owner request 2026-11-09). The CONTENT —
    /// name, version, the one-line description ("written in Rust", owner
    /// request 2026-11-18), the GitHub repository hyperlink (same request),
    /// the platform/renderer lines and the Close row — lives in the free
    /// [`about_window_content`], so the headless-egui test in `dialogs/tests.rs`
    /// renders the REAL body without an `App`. The platform/renderer strings
    /// come from `main.rs` (`crate::platform_label` / `crate::renderer_label`),
    /// the place where platform knowledge is allowed to live (AGENTS.md
    /// "Repo facts").
    pub(super) fn about_dialog(&mut self, ctx: &Context) {
        if !self.show_about {
            return;
        }
        let mut close = false;
        let id = dialog_id("about");
        dialog_window("About Russet", id, ctx).show(ctx, |ui| {
            close = about_window_content(ui);
        });
        if close {
            self.show_about = false;
            forget_dialog_position(ctx, id);
        }
    }

    /// The STARTUP PROMPT (owner request 2026-12-21, SPEC §3.15): if the
    /// user made a screenshot within the last minute before the app
    /// opened, the app asks at STARTUP — the modal "Edit last
    /// screenshot?" (the shortest readable form of the question — the
    /// owner asked to spend none of the user's reading time). The row is
    /// the §3.7 convention (Yes = the affirmative, rightmost, via
    /// [`dialog_button_row_focused`]); the YES button holds the keyboard
    /// focus from the first rendered frame (the one-time request —
    /// `startup_prompt_focus_done`), so ENTER answers Yes and ESC answers
    /// No; the buttons click the same answers, and the ✕ close counts as
    /// No (the prompt is one-shot — it never re-asks in the session, so
    /// there is no "answered nothing" state). The keys are CONSUMED here
    /// (nothing else in the frame sees them); the §3.9 hotkey ladder
    /// stands down while the prompt is open (`input/hotkeys.rs`),
    /// covering the focus-lost edge case too.
    ///
    /// YES consumes the prompt through [`App::open_startup_prompt`] (the
    /// file-task slot + the worker-thread decode — the Open route); NO
    /// just clears the field. Every close path calls
    /// [`forget_dialog_position`] (the §3.7 dialog-epoch rule).
    pub(super) fn startup_prompt_dialog(&mut self, ctx: &Context) {
        if self.startup_prompt.is_none() {
            return;
        }
        let mut yes = false;
        let mut no = false;
        let mut open = true;
        let id = dialog_id("startup_prompt");
        let focus_yes = !self.startup_prompt_focus_done;
        dialog_window("Edit last screenshot?", id, ctx)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label("Edit last screenshot?");
                let (yes_hit, no_hit) = dialog_button_row_focused(ui, "Yes", "No", focus_yes);
                yes = yes_hit;
                no = no_hit;
            });
        // The keyboard answers: the modal owns Enter/Esc while it is
        // open (the hotkey ladder stands down — the gate in
        // `input/hotkeys.rs` — so consuming here is the frame's ONLY
        // reader of either key).
        let (enter, escape) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::NONE, egui::Key::Enter),
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
            )
        });
        self.startup_prompt_focus_done = true;
        if yes || enter {
            self.open_startup_prompt(ctx);
            forget_dialog_position(ctx, id);
        } else if no || escape || !open {
            self.startup_prompt = None;
            forget_dialog_position(ctx, id);
        }
    }
}

/// The About window's whole content, minus the window plumbing (owner
/// request 2026-11-09 for the window; 2026-11-18 for the language line and
/// the repository link). Free of `App` state on purpose: the only variable
/// inputs are the crate version (compile-time) and the platform/renderer
/// labels, so the headless-egui test can show this through the SAME
/// [`dialog_window`] builder the real dialog uses. Returns whether the
/// Close row was clicked.
fn about_window_content(ui: &mut egui::Ui) -> bool {
    ui.heading("Russet");
    ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
    ui.add_space(4.0);
    ui.label(ABOUT_DESCRIPTION);
    ui.hyperlink_to(ABOUT_REPO_LABEL, ABOUT_REPO_URL);
    ui.add_space(4.0);
    ui.label(format!("Platform: {}", crate::platform_label()));
    ui.label(format!("Renderer: {}", crate::renderer_label()));
    ui.add_space(6.0);
    let (close, _) = dialog_button_row(ui, "Close", "");
    close
}

/// The resize dialog's canvas-ratio buttons (owner request 2026-12-23):
/// label + the (divisor, multiplier) pair applied to the CURRENT canvas
/// size. `/N` divides, `xN` multiplies, `x1` is the canvas size itself.
const RATIO_BUTTONS: [(&str, u32, u32); 7] = [
    ("/4", 4, 1),
    ("/3", 3, 1),
    ("/2", 2, 1),
    ("x1", 1, 1),
    ("x2", 1, 2),
    ("x3", 1, 3),
    ("x4", 1, 4),
];

/// One ratio button's target size: the canvas size scaled by the
/// (divisor, multiplier) pair in PLAIN RUST INTEGER MATH — division
/// truncates (owner request 2026-12-23: round the way Rust's math wants,
/// no rounding policy on top) — and the result clamps into the canvas
/// bounds, so a tiny canvas never divides down to 0 and a multiplication
/// never passes the 4096 limit. Both sides scale independently.
fn ratio_target(canvas: (u32, u32), (div, mul): (u32, u32)) -> (u32, u32) {
    let scale = |v: u32| v / div * mul;
    (
        scale(canvas.0).clamp(MIN_CANVAS, MAX_CANVAS),
        scale(canvas.1).clamp(MIN_CANVAS, MAX_CANVAS),
    )
}

/// The resize dialog's mode switch (owner request 2026-12-23): the two
/// PADDED buttons at the very top of the dialog replaced the old "Mode"
/// radio row. Each button rides egui's `selected` semantics — the selected
/// one paints the selection fill, so the chosen mode reads at a glance.
/// The stretch button stands for the Image-size (stretching) mode and
/// stays DISABLED: the owner never verified that mode works
/// (DEBTS-functional F30) — the debt pays by verifying it, then dropping
/// the `enabled(false)`. Returns the two buttons' responses (canvas,
/// stretch) and the mode a click chose (None = nothing clicked; the
/// disabled stretch button can never click).
fn resize_mode_buttons(
    ui: &mut egui::Ui,
    mode: ResizeMode,
) -> ((egui::Response, egui::Response), Option<ResizeMode>) {
    ui.horizontal(|ui| {
        // The increased padding (owner request 2026-12-23): the switch
        // reads as a pair of chunky tabs, not two ordinary buttons.
        ui.spacing_mut().button_padding = egui::vec2(14.0, 8.0);
        let canvas = ui
            .add(egui::Button::new("Canvas size").selected(mode == ResizeMode::Canvas))
            .on_hover_text("Resize the canvas rect; the layers keep their pixels");
        let stretch = ui
            .add_enabled(
                false,
                egui::Button::new("Stretch image").selected(mode == ResizeMode::Image),
            )
            .on_disabled_hover_text("The image-stretching resize is not available yet");
        let chosen = if canvas.clicked() {
            Some(ResizeMode::Canvas)
        } else if stretch.clicked() {
            // Unreachable while the button is disabled; the branch turns
            // live the moment F30 drops the enabled(false).
            Some(ResizeMode::Image)
        } else {
            None
        };
        ((canvas, stretch), chosen)
    })
    .inner
}

/// The Image mode's aspect-ratio lock: whichever field the user changed
/// this frame drives the other one along the canvas ratio (`ratio` =
/// canvas height / width); a field the user did not touch follows, a
/// simultaneous edit of both wins as-is. Rounded to whole points, min 1.
fn aspect_linked(w0: f32, h0: f32, w1: f32, h1: f32, ratio: f32) -> (f32, f32) {
    let width_changed = (w1 - w0).abs() > f32::EPSILON;
    let height_changed = (h1 - h0).abs() > f32::EPSILON;
    match (width_changed, height_changed) {
        (true, false) => (w1, (w1 * ratio).round().max(1.0)),
        (false, true) => ((h1 / ratio).round().max(1.0), h1),
        _ => (w1, h1),
    }
}

/// The Paint.NET-style 3×3 anchor grid of the Canvas-mode resize (owner
/// request 2026-11-17; restored 2026-12-16 after the size model's rework
/// had dropped it — owner request in chat). Nine clickable cells, one
/// painted dot each — the selected cell's dot is filled with the selection
/// color plus a ring, the others stay small text-colored dots. Painted (no
/// font glyphs), like the Layers window's eye and triangle buttons.
fn anchor_grid(ui: &mut egui::Ui, selected: &mut ResizeAnchor) {
    const CELL: f32 = 18.0;
    let rows: [[ResizeAnchor; 3]; 3] = [
        [
            ResizeAnchor::TopLeft,
            ResizeAnchor::TopCenter,
            ResizeAnchor::TopRight,
        ],
        [
            ResizeAnchor::MiddleLeft,
            ResizeAnchor::Center,
            ResizeAnchor::MiddleRight,
        ],
        [
            ResizeAnchor::BottomLeft,
            ResizeAnchor::BottomCenter,
            ResizeAnchor::BottomRight,
        ],
    ];
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(3.0, 3.0);
        for row in rows {
            ui.horizontal(|ui| {
                for anchor in row {
                    let (rect, response) =
                        ui.allocate_exact_size(egui::Vec2::splat(CELL), egui::Sense::click());
                    let is_selected = *selected == anchor;
                    let cell_fill = if response.hovered() {
                        ui.visuals().widgets.hovered.bg_fill
                    } else {
                        ui.visuals().extreme_bg_color
                    };
                    ui.painter().rect_filled(rect, 3.0, cell_fill);
                    ui.painter().rect_stroke(
                        rect,
                        3.0,
                        egui::Stroke::new(1.0, ui.visuals().widgets.inactive.bg_stroke.color),
                        egui::StrokeKind::Inside,
                    );
                    let center = rect.center();
                    if is_selected {
                        ui.painter()
                            .circle_filled(center, 5.0, ui.visuals().selection.bg_fill);
                        ui.painter().circle_stroke(
                            center,
                            5.0,
                            egui::Stroke::new(1.5, ui.visuals().text_color()),
                        );
                    } else {
                        ui.painter()
                            .circle_filled(center, 2.5, ui.visuals().text_color());
                    }
                    if response.clicked() {
                        *selected = anchor;
                    }
                    if response.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    response.on_hover_text(anchor.label());
                }
            });
        }
    });
}

/// The affirmative/dismissive button row of every dialog and of the Text
/// tool window, laid out per the IBM Carbon / Apple HIG / Google Material
/// convention (owner request 2026-11-13: "like every other app"): the row is
/// right-aligned and the AFFIRMATIVE (primary) button is the RIGHTMOST one,
/// with the dismissive button to its left. Microsoft Windows's opposite
/// order (primary leftmost) is deliberately not followed. Returns
/// `(primary_clicked, secondary_clicked)`; pass an empty `secondary` label
/// for a single-button row.
///
/// The row is laid out in a BOUNDED scope, one interact-size tall across
/// the available width. A bare [`egui::Ui::with_layout`] inherits the WHOLE
/// remaining available rect — inside a Window that is taller than its
/// content (egui's default outer window size is 340×420) the row is
/// anchored into that empty space, the content's measured size never
/// shrinks back and the dialog stays tall with the buttons detached below
/// the fields (owner report 2026-11-15: dialogs "stretched all the way
/// down"). Reading `available_width` is safe here: every caller is a
/// window with egui's stored default width — never an `.auto_sized()`
/// window, whose first-pass available width is the whole screen (the
/// quirk recorded in AGENTS.md).
pub(super) fn dialog_button_row(ui: &mut egui::Ui, primary: &str, secondary: &str) -> (bool, bool) {
    dialog_button_row_focused(ui, primary, secondary, false)
}

/// [`dialog_button_row`] with the primary button handed the keyboard focus
/// on demand (the startup prompt's default-focus-Yes, owner request
/// 2026-12-21: Enter answers the focused Yes). Re-running the request is
/// IDEMPOTENT — a fresh window's sizing pass may run the closure twice
/// (the recorded `request_discard` quirk) and focusing the
/// already-focused widget changes nothing. The caller decides WHEN to
/// request (the startup prompt asks on its first rendered frame only, so
/// Tab-to-No stays reachable afterward).
pub(super) fn dialog_button_row_focused(
    ui: &mut egui::Ui,
    primary: &str,
    secondary: &str,
    focus_primary: bool,
) -> (bool, bool) {
    let mut primary_clicked = false;
    let mut secondary_clicked = false;
    // `right_to_left`: the FIRST widget added lands rightmost, so the
    // primary button is added first. The height may overflow onto the
    // buttons' real height — overflow only grows the scope, never clips.
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), ui.spacing().interact_size.y),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            let primary_response = ui.button(primary);
            if focus_primary {
                primary_response.request_focus();
            }
            if primary_response.clicked() {
                primary_clicked = true;
            }
            if !secondary.is_empty() && ui.button(secondary).clicked() {
                secondary_clicked = true;
            }
        },
    );
    (primary_clicked, secondary_clicked)
}

#[cfg(test)]
mod tests;
