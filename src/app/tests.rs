//! `app.rs`'s own tests: the eframe `persistence` behavior (owner request
//! 2026-11-23). The framework's two AUTOMATIC save channels stay switched
//! off (`persist_window: false` in main.rs, `persist_egui_memory() ->
//! false` below); the app's own `App::save` writes EXACTLY ONE thing —
//! the Mouse4/Mouse5 mode (SPEC §3.14). These tests pin that intent: any
//! future state landing in `save` must be a conscious settings decision,
//! not an accident.
//!
//! Topic files under `tests/` (the ~300-line guard split): the startup
//! prompt's app-level behavior (`startup_prompt`).

mod startup_prompt;

use super::*;

/// A test double of `eframe::Storage` that RECORDS every write: the
/// `App::save` hook must never touch anything beyond the ONE persisted
/// setting.
#[derive(Default)]
struct RecordingStorage {
    sets: Vec<(String, String)>,
    removes: Vec<String>,
    flushed: usize,
}

impl eframe::Storage for RecordingStorage {
    fn get_string(&self, key: &str) -> Option<String> {
        self.sets
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
    }

    fn set_string(&mut self, key: &str, value: String) {
        self.sets.push((key.to_owned(), value));
    }

    fn remove_string(&mut self, key: &str) {
        self.removes.push(key.to_owned());
    }

    fn flush(&mut self) {
        self.flushed += 1;
    }
}

/// The egui-memory save channel is OFF: eframe must never persist window
/// positions, collapse states or the theme preference (every launch stays
/// fresh — the §3.11 placement behavior depends on it).
#[test]
fn persist_egui_memory_is_off() {
    let app = App::new_headless();

    assert!(
        !eframe::App::persist_egui_memory(&app),
        "persist_egui_memory must stay false; flipping it writes the whole \
         egui Memory (window positions, z-order, collapse states) into app.ron"
    );
}

/// A fresh, undecided app writes NOTHING: the default (`Ask` mode) keeps
/// the storage byte-empty — no `app.ron` on disk at all (SPEC §1).
#[test]
fn a_fresh_app_persists_nothing() {
    let mut app = App::new_headless();
    let mut storage = RecordingStorage::default();

    eframe::App::save(&mut app, &mut storage);

    assert!(
        storage.sets.is_empty(),
        "the undecided default must not write: {:?}",
        storage.sets
    );
    assert!(
        storage.removes.is_empty(),
        "and it must not remove keys either"
    );
}

/// The app's own hook saves EXACTLY ONE thing: the Mouse4/Mouse5 mode
/// under its one key, as a plain string (SPEC §3.14).
#[test]
fn the_answered_choice_is_the_only_thing_save_writes() {
    for (mode, saved) in [
        (mouse_side::MouseSideMode::Always, "always"),
        (mouse_side::MouseSideMode::Never, "never"),
    ] {
        let mut app = App::new_headless();
        app.set_mouse_side_mode(mode);
        let mut storage = RecordingStorage::default();

        eframe::App::save(&mut app, &mut storage);

        assert_eq!(
            storage.sets,
            vec![("settings/mouse_side_buttons".to_owned(), saved.to_owned())],
            "the {saved:?} choice is the ONE persisted value"
        );
        assert!(storage.removes.is_empty());
    }
}

/// Resetting to `Ask` removes the saved key — and touches nothing else.
#[test]
fn resetting_to_ask_removes_the_saved_key() {
    let mut app = App::new_headless();
    app.set_mouse_side_mode(mouse_side::MouseSideMode::Always);
    let mut storage = RecordingStorage::default();
    // The key is already on disk from a previous session.
    storage.sets.push((
        "settings/mouse_side_buttons".to_owned(),
        "always".to_owned(),
    ));

    app.set_mouse_side_mode(mouse_side::MouseSideMode::Ask);
    eframe::App::save(&mut app, &mut storage);

    assert_eq!(
        storage.removes,
        vec!["settings/mouse_side_buttons".to_owned()],
        "the Ask reset removes the stale key"
    );
    assert!(
        storage.sets.len() == 1,
        "no new write accompanies the removal (only the pre-seeded value)"
    );
}

/// The loaded mode lands in the SAME state the press handler reads: a
/// storage value set before `load` sets the mode (the `new_with` wiring's
/// stand-in — a bare `CreationContext` is not constructible outside
/// eframe; the routing-given-a-mode cases live in `mouse_side/tests.rs`).
#[test]
fn the_startup_load_applies_the_saved_mode() {
    let mut app = App::new_headless();
    let mut storage = RecordingStorage::default();
    storage.sets.push((
        "settings/mouse_side_buttons".to_owned(),
        "always".to_owned(),
    ));

    app.mouse_side.load(&storage);

    assert_eq!(app.mouse_side.mode(), mouse_side::MouseSideMode::Always);
}

/// The smartphone compact rules LATCH ONCE at startup (owner request
/// 2026-11-26): the first frame's viewport verdict freezes for the whole
/// session — a later "rotation" (the viewport verdict flipping) never
/// revisits the decision, so no window appears or disappears on its own.
/// Since the owner request 2026-12-16 the latch no longer touches the
/// Tool Log's visibility (the hidden-at-start rule is the GLOBAL
/// default now); the frozen verdict only drives the compact first-open
/// gaps (SPEC §3.11).
#[test]
fn the_smartphone_rules_latch_once_at_startup_and_survive_rotation() {
    let mut app = App::new_headless();

    assert!(
        !app.smartphone_session(),
        "before the first frame the latch reads as not-a-phone"
    );

    // The session starts on a phone-width viewport: the rules latch.
    app.latch_smartphone_session(true);

    assert!(app.smartphone_session(), "the verdict is frozen as true");
    assert!(
        !app.history_window_open,
        "the Tool Log window starts hidden — by the GLOBAL default now"
    );

    // The user turns the log back on from the View menu.
    app.history_window_open = true;

    // The phone ROTATES — the viewport verdict is now "desktop-wide": the
    // latch never re-runs, nothing toggles on its own.
    app.latch_smartphone_session(false);

    assert!(
        app.smartphone_session(),
        "the startup decision stays frozen after a rotation"
    );
    assert!(
        app.history_window_open,
        "the user's own toggle survives the rotation"
    );
}

/// The Tool Log window starts HIDDEN on EVERY platform (owner request
/// 2026-12-16 — the former smartphone-only compact rule made global):
/// a fresh session opens with the window closed while the OTHER floating
/// windows keep their startup visibility, the log itself keeps recording
/// underneath while the window is closed, and the View ▸ Tool Log
/// checkbox (the user's own lever) re-opens it.
#[test]
fn the_tool_log_window_starts_hidden_and_keeps_recording_underneath() {
    let mut app = App::new_headless();

    assert!(
        !app.history_window_open,
        "the Tool Log window starts hidden on every platform"
    );
    assert!(
        app.tools_window_open && app.palette_window_open,
        "the Tools and Palette windows keep their startup visibility"
    );
    assert!(
        app.layers_window_open && app.tree_window_open,
        "the Layers and History Tree windows keep their startup visibility"
    );

    // The log records underneath the closed window: an action that pushes
    // a row (the theme switch, the same path the menu and MCP drive) must
    // land in the ActionLog while `history_window_open` is false.
    assert!(
        app.action_log.items().is_empty(),
        "a fresh session's log is empty"
    );
    app.apply_theme(egui::ThemePreference::Dark);

    assert!(
        !app.action_log.items().is_empty(),
        "the log records while the Tool Log window is closed"
    );

    // The View toggle is the only lever: flipping it on opens the window
    // (nothing else force-shows or force-hides it afterwards).
    app.history_window_open = true;

    assert!(app.history_window_open, "the View toggle re-opens the log");
}

/// The transparency checker (SPEC §3.4, owner request 2026-12-23): the
/// LIGHT cells sit slightly BELOW pure white — the former `#FFFFFF`
/// glared against the dark-gray backdrop — while the DARK cells stay
/// `#CCCCCC`, and the tile keeps its 2×2 diagonal layout.
#[test]
fn the_checker_light_cells_read_below_white_and_the_dark_cells_stay() {
    let img = checker_image();

    assert_eq!(img.size, [2, 2], "the tile stays 2×2 (four texels)");
    let [tl, tr, bl, br] = [img.pixels[0], img.pixels[1], img.pixels[2], img.pixels[3]];

    assert_eq!(tl, br, "the light cells sit on one diagonal");
    assert_eq!(tr, bl, "the dark cells sit on the other diagonal");
    assert_eq!(
        tl,
        Color32::from_rgb(0xEE, 0xEE, 0xEE),
        "the light cells read #EEEEEE, not the former #FFFFFF"
    );
    assert_eq!(
        tr,
        Color32::from_rgb(0xCC, 0xCC, 0xCC),
        "the dark cells stay #CCCCCC (untouched)"
    );
    assert!(tl.r() < 255, "the light cells left pure white behind");
    assert!(tl.r() > tr.r(), "the checker still reads as two tones");
}
