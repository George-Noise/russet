//! Document lifecycle of `App`: New / Open / Save / Save As (native AND
//! web paths), the unsaved-changes gate (`pending_action` — New / Open
//! AND the window's own close, owner request 2026-12-28), the startup
//! prompt's YES open (§3.15 — the platform cfg glue lives here, the
//! document-glue exception of AGENTS.md "Repo facts"), the resets a
//! NEW document implies (history, visual tree, views, log, camera), and
//! the window title that mirrors the document state.
//!
//! Split-off note (owner request 2026-11-13): this is the file-glue half
//! of the former `app.rs`. The dialogs that ASK before acting live in
//! [`super::dialogs`], the "Save Image" dialog (owner request 2026-11-19 —
//! BOTH Save and Save As open it) in [`super::save_dialog`], the actual
//! platform I/O in [`crate::file_io`], and the orchestrator — `App` state
//! and the frame flow — in [`super`]. Platform `cfg` branches are allowed
//! here like in `file_io.rs` (AGENTS.md "Repo facts"): the save dialog's
//! native prefill refinement and the Save-click glue are them.

use eframe::egui::{self, Color32, Vec2};

use super::App;
use super::dialogs::{dialog_id, forget_dialog_position};
#[cfg(not(target_arch = "wasm32"))]
use super::save_dialog::base_name_of;
use super::save_dialog::compose_file_name;
use crate::canvas::Canvas;
use crate::file_io;
use crate::file_io::FileOutcome;
#[cfg(not(target_arch = "wasm32"))]
use crate::file_io::SaveFormat;
use crate::layers::LayerStack;

/// Default document size: the New dialog's initial values and the default
/// startup canvas (see `App::build` in [`super`]; the native launch
/// arguments `--canvas-size` override the startup part — `app/launch.rs`).
pub(super) const NEW_WIDTH: u32 = 800;
pub(super) const NEW_HEIGHT: u32 = 600;
/// Canvas dimension clamps of the New / Resize dialogs ([`super::dialogs`]).
pub(super) const MIN_CANVAS: u32 = 1;
pub(super) const MAX_CANVAS: u32 = 4096;

/// A New/Open/CLOSE was requested while the document had unsaved changes:
/// the discard dialog ([`super::dialogs`]) asks first and completes the
/// request from there. `Close` covers every close path at once — the
/// title bar's ✕, Alt+F4 and File ▸ Exit all arrive as the same platform
/// Close event (the menu's `ViewportCommand::Close` turns into one a
/// pass later), so the gate is written once and guards them all.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum PendingAction {
    New,
    Open,
    Close,
}

impl App {
    /// New-document body shared by "New" and the resize-apply path: one
    /// transparent layer with a fresh history tree, plus every reset that
    /// comes with it.
    pub(super) fn reset_canvas(&mut self, width: u32, height: u32) {
        let width = width.clamp(MIN_CANVAS, MAX_CANVAS);
        let height = height.clamp(MIN_CANVAS, MAX_CANVAS);
        self.canvas = Canvas::new(width, height, Color32::TRANSPARENT);
        // A fresh document: the WHITE Background at the bottom and the
        // TRANSPARENT, ACTIVE "Layer 1" above it (owner request 2026-12-22
        // — the first stroke lands on its own layer; the §3.8 white New
        // canvas shows through). Every layer added later is transparent.
        self.layers = LayerStack::new(width, height);
        self.layer_delete_confirm = None;
        self.layer_rename = None;
        // The ARCHIVE view's session state resets with the document (owner
        // request 2026-12-28): the fresh LayerStack has an empty archive —
        // a stuck archive view or stale selection indices would show
        // nothing/ghost rows.
        self.layers_archive_mode = false;
        self.layers_archive_selected.clear();
        self.layer_arch_thumbs.clear();
        self.reset_tree_views();
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.current_path = None;
        }
        self.display_name = "Untitled".to_string();
        self.dirty = false;
        // A new document: drop pending gestures and restart the log. The
        // selection clears (its bounds belonged to the old canvas); the
        // in-app clipboard survives — the owner may paste into the new
        // document (owner request 2026-11-20).
        self.cancel_preview();
        self.cancel_text_edit();
        self.cancel_select_gesture();
        self.cancel_paste();
        self.cancel_paste_image();
        self.selection.clear();
        self.action_log.clear();
        self.action_log.push(format!("New canvas {width}×{height}"));
        self.set_zoom(1.0, None, self.last_panel_rect);
        self.pan = Vec2::ZERO;
        // The white Background must reach the display buffer (the canvas
        // pixmap was created transparent above): blend + full upload.
        self.refresh_composite();
    }

    /// Fresh dimensions for the New dialog, then show it.
    pub(super) fn open_new_dialog(&mut self) {
        self.new_width = NEW_WIDTH as f32;
        self.new_height = NEW_HEIGHT as f32;
        self.show_new_dialog = true;
    }

    /// "New": ask before discarding unsaved changes.
    pub(super) fn request_new(&mut self) {
        if self.dirty {
            self.pending_action = Some(PendingAction::New);
        } else {
            self.open_new_dialog();
        }
    }

    /// The per-frame close gate (owner request 2026-12-28): when the user
    /// asks to close the app — the title bar's ✕, Alt+F4, File ▸ Exit — and
    /// the document has unsaved changes, the close is CANCELLED for this
    /// frame (`ViewportCommand::CancelClose`; eframe quits only when the
    /// frame that saw the close event sent none) and the SAME unsaved-changes
    /// dialog that guards New/Open asks, its action [`PendingAction::Close`].
    /// A clean document closes exactly as before — no ask, no cancel.
    ///
    /// Runs in [`eframe::App::logic`] (app.rs), which eframe calls on BOTH
    /// lanes: the visible lane (logic, then ui) and the minimized/occluded
    /// logic-only lane — so a close requested while the window is hidden is
    /// cancelled too, and the ask renders when the window is visible again.
    /// A close click while ANOTHER gate dialog is open (New/Open pending)
    /// only cancels the close — the visible dialog keeps asking its own
    /// action (no action swap behind the user's back).
    pub(super) fn gate_close_request(&mut self, ctx: &egui::Context) {
        if !ctx.input(|input| input.viewport().close_requested()) {
            return;
        }
        if !self.dirty {
            return;
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        if self.pending_action.is_none() {
            self.pending_action = Some(PendingAction::Close);
        }
    }

    /// "Open" gate first (a picker is already open — do not even ask about
    /// the unsaved changes), then [`App::open_now`].
    pub(super) fn request_open(&mut self, ctx: &egui::Context) {
        if self.file_task.is_some() {
            return;
        }
        if self.dirty {
            self.pending_action = Some(PendingAction::Open);
        } else {
            self.open_now(ctx);
        }
    }

    fn apply_loaded(&mut self, loaded: file_io::LoadedImage) {
        // Open: ONE layer whose canvas and Start snapshot are the loaded
        // picture; the history restarts (SPEC §3.6).
        self.canvas.set_pixmap(loaded.pixmap.clone());
        self.layers = LayerStack::with_root(loaded.pixmap);
        self.layer_delete_confirm = None;
        self.layer_rename = None;
        // The ARCHIVE view's session state resets with the document (the
        // same rule the New path applies — owner request 2026-12-28).
        self.layers_archive_mode = false;
        self.layers_archive_selected.clear();
        self.layer_arch_thumbs.clear();
        self.reset_tree_views();
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.current_path = Some(loaded.path);
        }
        self.display_name = loaded.name;
        self.dirty = false;
        // A new document: drop pending gestures and restart the log. The
        // selection clears; the in-app clipboard survives (owner request
        // 2026-11-20, the same rule the New path applies).
        self.cancel_preview();
        self.cancel_text_edit();
        self.cancel_select_gesture();
        self.cancel_paste();
        self.cancel_paste_image();
        self.selection.clear();
        self.action_log.clear();
        let name = self.display_name.clone();
        self.action_log.push(format!("Opened {name}"));
        self.set_zoom(1.0, None, self.last_panel_rect);
        self.pan = Vec2::ZERO;
        self.repaint_full();
    }

    fn apply_saved(&mut self, saved: file_io::SavedImage) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.current_path = Some(saved.path);
        }
        self.display_name = saved.name;
        self.dirty = false;
    }

    /// "Open" without the unsaved-changes gate (the gate already passed).
    /// F21: the picker is ASYNC — the task parks in the ONE slot (the
    /// single-dialog guard: a request while a picker is open is rejected,
    /// the first chooser keeps the screen) and the frame poll applies the
    /// answer; the UI loop never stops.
    pub(super) fn open_now(&mut self, ctx: &egui::Context) {
        if self.file_task.is_some() {
            return;
        }
        self.file_task = Some(file_io::open_image(ctx));
    }

    /// The STARTUP PROMPT's YES (owner request 2026-12-21, SPEC §3.15):
    /// the probe's path goes through the SAME file-task slot and
    /// worker-thread decode as Open (`file_io::open_image_at` — the
    /// no-freeze rule, F21) and lands in `apply_loaded` like any Open:
    /// one layer whose canvas is the picture, `current_path` set, the
    /// history restarted, zoom 100%, pan (0,0). The slot guard keeps the
    /// single-task invariant (a fresh app's slot is always empty — this
    /// is the defensive branch, not a reachable one); a busy slot would
    /// close the prompt without spawning. The prompt field is consumed
    /// here — the dialog closes with it. Web never runs this path (the
    /// probe answers None there and the dialog never opens); the wasm
    /// stub keeps the shared dialog code compiling (the platform cfg
    /// lives here per AGENTS.md "Repo facts" — the document glue).
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn open_startup_prompt(&mut self, ctx: &egui::Context) {
        let Some(path) = self.startup_prompt.take() else {
            return;
        };
        if self.file_task.is_none() {
            self.file_task = Some(file_io::open_image_at(ctx, path));
        }
    }

    /// The wasm stub of the startup prompt's YES: unreachable (the probe
    /// answers None on web), present so the shared dialog code compiles
    /// unchanged.
    #[cfg(target_arch = "wasm32")]
    pub(super) fn open_startup_prompt(&mut self, _ctx: &egui::Context) {
        self.startup_prompt = None;
    }

    /// "Save" (Ctrl+S): opens the in-app "Save Image" dialog (owner request
    /// 2026-11-19) — the format choice (PNG/JPEG), the file name, the JPEG
    /// quality and the native folder live THERE, so Save no longer writes
    /// silently to the current path; it saves the same dialog prefilled
    /// from the document.
    pub(super) fn save(&mut self) {
        self.open_save_dialog();
        #[cfg(not(target_arch = "wasm32"))]
        self.prefill_save_from_path();
    }

    /// "Save As": the SAME dialog since the owner request 2026-11-19 (the
    /// format is chosen in the dialog, so Save and Save As converge).
    pub(super) fn save_as(&mut self) {
        self.save();
    }

    /// Native refinement of the dialog prefill (platform cfg lives here per
    /// AGENTS.md): the document's own folder becomes the dialog's folder and
    /// the current path's extension picks the format radio. Runs AFTER
    /// `open_save_dialog` — the path's facts beat the display-name defaults.
    #[cfg(not(target_arch = "wasm32"))]
    fn prefill_save_from_path(&mut self) {
        let Some(path) = self.current_path.clone() else {
            return;
        };
        self.save_dir = path.parent().map(std::path::Path::to_path_buf);
        if let Some(format) = path
            .extension()
            .and_then(|ext| SaveFormat::from_extension(&ext.to_string_lossy()))
        {
            self.save_format = format;
        }
        if let Some(name) = path.file_name() {
            self.save_file_name = base_name_of(&name.to_string_lossy());
        }
    }

    /// The dialog's Save click (the glue behind
    /// [`super::save_dialog::save_dialog`]): composes the final name,
    /// gathers the dialog's encoding choices into a [`file_io::SaveOptions`]
    /// (both knobs clamped — the slider bounds are not the only writers),
    /// resolves the native folder — the dialog's pick, else the document's
    /// own folder, else the folder picker opens right from the click (F21:
    /// ASYNC — the dialog stays open and the Save CONTINUES when the pick
    /// answers with a folder, `save_after_folder_pick`; a cancelled pick
    /// keeps the dialog open) — and writes. Returns whether the dialog may
    /// close: success (or, on web, the spawned download task); a write
    /// error surfaces through the error popup and the dialog STAYS OPEN so
    /// the name can be fixed.
    pub(super) fn commit_save_dialog(&mut self) -> bool {
        // The save encodes the DISPLAY buffer — a pending preview's wet
        // ink must leave it first (the pending paint is not document
        // state; the next preview frame re-integrates it).
        self.wet_clear();
        self.save_quality = self.save_quality.clamp(1, 100);
        self.save_png_compression = self.save_png_compression.min(9);
        let name = compose_file_name(&self.save_file_name, self.save_format);
        let options = file_io::SaveOptions {
            format: self.save_format,
            jpeg_quality: self.save_quality,
            png_compression: self.save_png_compression,
        };
        #[cfg(not(target_arch = "wasm32"))]
        {
            let dir = match self.save_dir.clone() {
                Some(dir) => dir,
                None => {
                    match self
                        .current_path
                        .as_ref()
                        .and_then(|path| path.parent().map(std::path::Path::to_path_buf))
                    {
                        Some(dir) => dir,
                        None => {
                            // No folder known: the folder picker opens right
                            // from the click — now ASYNC (F21): the task
                            // parks in the ONE slot (occupied while another
                            // pick runs — no second chooser stacks), the
                            // dialog STAYS OPEN, and the Save continues
                            // when the pick answers
                            // (`save_after_folder_pick`).
                            if self.file_task.is_none() {
                                self.file_task = Some(file_io::pick_save_folder(
                                    &self.ctx,
                                    self.save_dir.as_deref(),
                                ));
                            }
                            self.save_after_folder_pick = true;
                            return false;
                        }
                    }
                }
            };
            match file_io::save_image_as(self.canvas.pixmap(), &dir, &name, options) {
                Ok(saved) => {
                    self.apply_saved(saved);
                    true
                }
                Err(error) => {
                    self.error_popup = Some(error);
                    false
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.file_task = Some(file_io::save_image_as(
                &self.ctx,
                self.canvas.pixmap().clone(),
                name,
                options,
            ));
            true
        }
    }

    /// The per-frame poll of the ONE in-flight file task (F21; BOTH
    /// platforms — the web `AsyncFileDialog` and the native worker-thread
    /// picker resolve through the same slot). `None` = still running: the
    /// task goes back into the slot, nothing else happens this frame. A
    /// resolved task frees the slot (a new request may spawn from the next
    /// frame on) and routes: Open applies the loaded image, Save applies
    /// the saved one, the native Folder pick fills the Save dialog's row —
    /// and CONTINUES the Save click that opened it
    /// (`save_after_folder_pick`, the pre-F21 one-click save) while the
    /// dialog is still open. Any error is the "Error" popup.
    pub(super) fn poll_file_task(&mut self) {
        let Some(mut task) = self.file_task.take() else {
            return;
        };
        let Some(outcome) = task.poll() else {
            self.file_task = Some(task);
            return;
        };
        // The slot is free from here. A pending save-continuation belongs
        // to its OWN pick only — any other resolution drops it.
        let save_after_pick = self.save_after_folder_pick;
        self.save_after_folder_pick = false;
        match outcome {
            Ok(FileOutcome::Opened(Some(loaded))) => self.apply_loaded(loaded),
            Ok(FileOutcome::Opened(None))
            | Ok(FileOutcome::Saved(None))
            | Ok(FileOutcome::Folder(None)) => {}
            Ok(FileOutcome::Saved(Some(saved))) => self.apply_saved(saved),
            Ok(FileOutcome::Folder(Some(picked))) => {
                self.save_dir = Some(picked);
                if save_after_pick && self.show_save_dialog && self.commit_save_dialog() {
                    self.show_save_dialog = false;
                    forget_dialog_position(&self.ctx, dialog_id("save"));
                }
            }
            Err(error) => self.error_popup = Some(error),
        }
    }

    /// "*name - Russet" while the document has unsaved changes.
    pub(super) fn update_title(&mut self, ctx: &egui::Context) {
        let title = format!(
            "{}{} - Russet",
            if self.dirty { "*" } else { "" },
            self.display_name
        );
        if title != self.window_title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.window_title = title;
        }
    }
}
