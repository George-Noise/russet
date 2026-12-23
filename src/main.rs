#![warn(clippy::all, rust_2018_idioms)]
// The owner's law (2026-12-23): unsafe is FORBIDDEN project-wide — see
// AGENTS.md "Repo facts". `forbid` (not `warn`/`deny`) so a later
// `#[allow(unsafe_code)]` cannot silently reopen the door; system interop
// goes through safe wrapper crates only.
#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // no console in release on Windows

mod app;
mod canvas;
mod file_io;
mod history;
mod history_tree;
mod layers;
mod palette;
mod selection;
mod text;
mod tools;

use app::App;
use app::launch::LaunchConfig;
#[cfg(not(target_arch = "wasm32"))]
use eframe::egui;

/// The `--help` text of the native launch arguments (owner request
/// 2026-11-17, parsed in `app/launch.rs`). The string lives HERE because
/// printing is entry-point logic and web-only-by-cfg is allowed only in
/// main.rs (AGENTS.md "Repo facts") — the web build has no argv and never
/// prints it. The tool-name list stays in sync with `app/launch.rs`'s
/// `TOOL_NAMES` — pinned by a test.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const USAGE: &str = "\
russet — a small layered paint program (native build)

Usage: russet [ARGS]

Launch arguments:
  --primary <hex>      the primary (stroke) color well: hex RRGGBB, also
                       #RGB, RRGGBB or RRGGBBAA, e.g. FF0000 or #00FF00
  --secondary <hex>    the secondary color well, the same formats
  --tool <name>        the startup tool: pencil, brush, eraser, select,
                       eyedropper, line, shape, text, fill
  --canvas-size <WxH>  the startup canvas in pixels, e.g. 1024x768
                       (1..=4096 per side)
  --atlas-test         paint a static 1 px black-and-white speckle ring on
                       the outer edge of every icon-atlas picture (the
                       atlas diagnostic)
  -h, --help           print this help and exit

Both `--flag value` and `--flag=value` work. An invalid value is reported
to stderr and the built-in default stays. The web (WASM) build takes no
arguments.";

/// Human-readable name of the platform/windowing system the app runs on,
/// shown in the About window: Web (WASM build), Windows, macOS, or — on
/// Unix — the winit backend that will actually be used: Wayland or X11.
///
/// The check mirrors winit's own Linux backend selection so the label
/// matches reality without extra runtime API: the `WINIT_UNIX_BACKEND`
/// override wins, then winit tries Wayland FIRST (so a compositor socket
/// advertised via `WAYLAND_DISPLAY`/`WAYLAND_SOCKET` means Wayland), and
/// only falls back to X11 (`DISPLAY`). Uses `cfg!()` macros rather than
/// `#[cfg]` attributes — one code path compiles for every target.
pub(crate) fn platform_label() -> &'static str {
    if cfg!(target_arch = "wasm32") {
        "Web (WASM)"
    } else if cfg!(windows) {
        "Windows"
    } else if cfg!(target_os = "macos") {
        "macOS"
    } else {
        match std::env::var("WINIT_UNIX_BACKEND").as_deref() {
            Ok("x11") => "X11 (Linux)",
            Ok("wayland") => "Wayland (Linux)",
            _ => {
                let wayland_session = std::env::var_os("WAYLAND_DISPLAY").is_some()
                    || std::env::var_os("WAYLAND_SOCKET").is_some();
                if wayland_session {
                    "Wayland (Linux)"
                } else if std::env::var_os("DISPLAY").is_some() {
                    "X11 (Linux)"
                } else {
                    "Unknown (Linux)"
                }
            }
        }
    }
}

/// The rendering backend eframe runs with (the Cargo.toml pins the glow
/// feature): OpenGL on native builds, WebGL in the browser.
pub(crate) fn renderer_label() -> &'static str {
    if cfg!(target_arch = "wasm32") {
        "WebGL (eframe glow)"
    } else {
        "OpenGL (eframe glow)"
    }
}

/// The smartphone-viewport rule's width threshold (owner request
/// 2026-11-25): in the WEB build a content area narrower than this many
/// points counts as a smartphone, and the compact UI rules apply — the Tool
/// Log window never shows and every floating window's first-open edge gap
/// is FLUSH 0 instead of 0.5rem (SPEC §3.11). Phones sit at ~320-430 pt of
/// viewport width; tablets (768+ pt) stay exempt, and every NATIVE window
/// is exempt by construction (the 500 pt builder minimum is above the
/// threshold — the rule is web-only by `cfg!`, the same one-code-path
/// style as [`platform_label`]). A desktop browser window deliberately
/// narrowed below the threshold gets the compact rules too: a viewport
/// that small IS phone-sized. The value is a named constant so retuning it
/// is a one-line edit.
pub(crate) const SMARTPHONE_MAX_VIEWPORT_PT: f32 = 600.0;

/// True when `width` is the content-rect width of a smartphone-sized
/// viewport (see [`SMARTPHONE_MAX_VIEWPORT_PT`]). The threshold half is a
/// separate pure function so tests exercise it on native builds; the wasm
/// gate itself rides `cfg!` — one code path compiles for every target, and
/// this file is the allowed home for platform branches (AGENTS.md "Repo
/// facts").
pub(crate) fn is_smartphone_viewport(width: f32) -> bool {
    cfg!(target_arch = "wasm32") && viewport_is_phone_narrow(width)
}

/// The threshold test alone (see [`is_smartphone_viewport`]).
pub(crate) fn viewport_is_phone_narrow(width: f32) -> bool {
    width < SMARTPHONE_MAX_VIEWPORT_PT
}

/// The running window's icon bytes: the 256 px PNG that `build.rs` renders
/// from the frozen vector source `assets/made-without-ai/icon.svg` into
/// OUT_DIR (`target/<lane>/build/russet-*/out/`) — generated at build time,
/// never committed (owner request 2026-12-09, second round: no icon binaries
/// in the repository). The bytes are pinned by `src/tests.rs`, which reads
/// the very same OUT_DIR files on every lane.
#[cfg(all(windows, not(debug_assertions)))]
const APP_ICON_PNG: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/icon.png"));

/// The running app's icon for the title bar, the taskbar and Alt-Tab
/// (owner request 2026-12-09: the exe file must LOOK like the icon and the
/// running window must show it in the taskbar), decoded once at startup.
///
/// WINDOWS + RELEASE ONLY by the owner's instruction (dev builds need no
/// icons at all): every dev/gates/test lane compiles this whole helper
/// out — dev keeps the default window icon, and the gates never see this
/// code (it lives beside the release-only `windows_subsystem` attribute at
/// the top of this file, the same `not(debug_assertions)` predicate).
/// `egui::IconData` wants straight (unmultiplied) RGBA — exactly what the
/// PNG decoder yields. A decode failure returns `None` (the window keeps
/// the default icon) instead of panicking: the asset is generated by
/// `build.rs` and test-pinned (`src/tests.rs`), so the path is unreachable
/// in practice, and startup must never panic (AGENTS.md "Repo facts").
#[cfg(all(windows, not(debug_assertions)))]
fn window_icon() -> Option<egui::IconData> {
    let icon = image::load_from_memory(APP_ICON_PNG).ok()?;
    let rgba = icon.to_rgba8();
    let (width, height) = (rgba.width(), rgba.height());
    Some(egui::IconData {
        rgba: rgba.into_raw(),
        width,
        height,
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    env_logger::init();
    // Launch arguments (owner request 2026-11-17, `app/launch.rs`): parsed
    // BEFORE the window opens, so `--help` prints and exits without one;
    // parse problems go to stderr, the defaults stay.
    let launch = LaunchConfig::from_env();
    launch.report_warnings();
    if launch.help {
        print!("{USAGE}");
        return Ok(());
    }
    // The fill/wand flood benchmark (owner request 2026-11-23): compiles
    // ONLY under the `fill-bench` feature, refuses to run without the
    // owner's explicit permission env (RUSSET_BENCH_ALLOWED=1), writes the
    // benchmarks/ log and exits without a GUI. The normal gates never
    // reach this.
    #[cfg(feature = "fill-bench")]
    if app::fill_bench::maybe_run() {
        return Ok(());
    }
    let viewport = egui::ViewportBuilder::default()
        .with_inner_size([1200.0, 800.0])
        // Owner-set fixed minimum window size (not derived from the default).
        .with_min_inner_size([500.0, 400.0]);
    // The running window's icon (owner request 2026-12-09, see
    // `window_icon`): WINDOWS + RELEASE builds only — dev needs no icons.
    // The cfg-shadow keeps every other lane's builder immutable.
    #[cfg(all(windows, not(debug_assertions)))]
    let viewport = match window_icon() {
        Some(icon) => viewport.with_icon(icon),
        None => viewport,
    };
    let native_options = eframe::NativeOptions {
        viewport,
        // egui-winit's clipboard-shortcut conversion is DISABLED (owner
        // decision 2026-11-20: "I disagree with this
        // library's developers"): with it ON, egui-winit intercepts Ctrl+C/X/V,
        // turns them into dedicated `Event::Copy`/`Cut`/`Paste` events and
        // swallows the plain Key events. OFF, the combos arrive as normal
        // Key events (with egui-winit's logical-or-physical key fallback,
        // so non-Latin layouts still match). The web backend is untouched
        // — it synthesizes the same dedicated events from the browser's
        // own copy/cut/paste DOM events, which is the only correct channel
        // there; `handle_hotkeys` consumes both paths.
        clipboard_shortcuts: false,
        // eframe `persistence` is compiled in (owner request 2026-11-23), but
        // the native window's geometry must NOT be persisted: the OS window
        // would reopen at its last position/size instead of the 1200x800
        // default, and every launch would no longer be fresh (SPEC §3.11
        // placement is self-managed). `false` keeps eframe from writing the
        // "window" key of app.ron (or reading it) — the other save channel
        // (egui memory) is switched off in `app.rs` (persist_egui_memory).
        persist_window: false,
        ..Default::default()
    };
    eframe::run_native(
        "Russet",
        native_options,
        Box::new(move |cc| Ok(Box::new(App::new_with(cc, &launch)))),
    )
}

/// The WEB build's message for the ONE user-fixable start failure: eframe's
/// glow painter could not get a WebGL context. The pinned eframe 0.37 fails
/// that case as the JsValue debug-text `WebGL isn't supported`
/// (`web_painter_glow.rs::init_glow_context_from_canvas` — WebGL2, then
/// WebGL1, both null), which in practice means WebGL is disabled in the
/// browser settings or the browser/GPU driver cannot provide it. The wording
/// stays SOFT on purpose (owner request 2026-12-16): state the cause, state
/// the likely reason, give the fix — never the "crashed" wording, because
/// the user can fix this themselves (enable WebGL, reload); the app is NOT
/// broken. Compiled on native test lanes only so [`crate::tests`] can pin it.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) const WEBGL_UNAVAILABLE_MESSAGE: &str = "This app can't run without WebGL, but your browser doesn't provide it — most likely WebGL is disabled in the browser settings. Please enable WebGL (or try another browser) and reload the page.";

/// The WEB build's generic start-failure text, unchanged from before
/// 2026-12-16: shown for every eframe start failure that is NOT the
/// missing-WebGL case (see [`start_failure_is_missing_webgl`]). Those are
/// genuine bugs, so the developer console stays the right pointer and the
/// panic still fires. Compiled on native test lanes only so [`crate::tests`]
/// can pin it.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) const START_FAILURE_MESSAGE: &str =
    "The app has crashed. See the developer console for details.";

/// True when a `WebRunner::start` failure is the missing-WebGL case (see
/// [`WEBGL_UNAVAILABLE_MESSAGE`]). eframe hands the error over as a JsValue,
/// and the glow painter's `WebGL isn't supported` string rides inside it:
/// `{err:?}` renders `JsValue("WebGL isn't supported")`. The classifier is a
/// case-insensitive "webgl" substring — wide enough for eframe wording
/// variants (`WebGL2 isn't supported`, context-lost texts) yet narrow enough
/// to leave unrelated failures the crash note.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn start_failure_is_missing_webgl(err_debug: &str) -> bool {
    err_debug.to_ascii_lowercase().contains("webgl")
}

/// The page message for a `WebRunner::start` failure — the missing-WebGL
/// case gets [`WEBGL_UNAVAILABLE_MESSAGE`], everything else
/// [`START_FAILURE_MESSAGE`] (see [`start_failure_is_missing_webgl`]).
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn start_failure_message(err_debug: &str) -> &'static str {
    if start_failure_is_missing_webgl(err_debug) {
        WEBGL_UNAVAILABLE_MESSAGE
    } else {
        START_FAILURE_MESSAGE
    }
}

/// The WEB build's pre-flight WebGL probe: true when the browser can hand
/// out a WebGL context AT ALL. Runs BEFORE `WebRunner::start` (owner request
/// 2026-12-16) so a WebGL-disabled browser never reaches eframe's failing
/// painter and never sees the "crashed" text — it gets the soft explainer
/// (see [`WEBGL_UNAVAILABLE_MESSAGE`]) instead and the app simply does not
/// start. The probe asks a DETACHED canvas (`createElement("canvas")`, thrown
/// away right after) — never `#russet_canvas`, so eframe's ownership of that
/// element's context is untouched — and mirrors eframe's default
/// `WebGlContextOption::BestFirst` order: WebGL2 first, WebGL1 second.
///
/// Inconclusive outcomes (a DOM/interop call throwing) count as AVAILABLE:
/// the probe may only POSITIVELY block the app — anything it cannot verify
/// is eframe's to surface through [`start_failure_message`].
#[cfg(target_arch = "wasm32")]
fn webgl_available(document: &web_sys::Document) -> bool {
    use eframe::wasm_bindgen::JsCast as _;
    let Ok(element) = document.create_element("canvas") else {
        return true;
    };
    let Ok(canvas) = element.dyn_into::<web_sys::HtmlCanvasElement>() else {
        return true;
    };
    for context_id in ["webgl2", "webgl"] {
        match canvas.get_context(context_id) {
            // A real context object: the browser provides WebGL.
            Ok(Some(_)) => return true,
            // A null context: no WebGL of this generation — try the older name.
            Ok(None) => {}
            // The call itself threw — not a WebGL verdict; stay inconclusive.
            Err(_) => return true,
        }
    }
    false
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;
    eframe::WebLogger::init(log::LevelFilter::Debug).ok();
    let web_options = eframe::WebOptions::default();
    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window()
            .expect("No window")
            .document()
            .expect("No document");
        // Pre-flight gate (owner request 2026-12-16): without ANY WebGL
        // context the app must not start — eframe's glow painter would fail
        // and the old code reported that as a CRASH. The soft explainer goes
        // into the page's loading text instead, and the startup stops here,
        // cleanly: the failure is user-fixable, not an app bug.
        if !webgl_available(&document) {
            log::info!(
                "WebGL is unavailable — showing the WebGL explainer instead of starting eframe"
            );
            if let Some(loading_text) = document.get_element_by_id("loading_text") {
                loading_text.set_inner_html(WEBGL_UNAVAILABLE_MESSAGE);
            }
            return;
        }
        let canvas = document
            .get_element_by_id("russet_canvas")
            .expect("Failed to find russet_canvas")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("russet_canvas was not a HtmlCanvasElement");
        let start_result = eframe::WebRunner::new()
            .start(
                canvas,
                web_options,
                // The web takes no arguments: `from_env` yields nothing on
                // wasm, so the defaults stay (ONE code path with the native
                // entry, no cfg here). `--help` cannot be set on the web —
                // the native build prints the help text instead.
                Box::new(|cc| {
                    let launch = LaunchConfig::from_env();
                    launch.report_warnings();
                    if launch.help {
                        log::info!(
                            "--help has no web equivalent — the native build prints the launch-arguments help to stdout"
                        );
                    }
                    Ok(Box::new(App::new_with(cc, &launch)))
                }),
            )
            .await;
        if let Some(loading_text) = document.get_element_by_id("loading_text") {
            match start_result {
                Ok(()) => {
                    loading_text.remove();
                }
                Err(err) => {
                    // Backstop for the rare case the pre-flight probe above
                    // passed but eframe still could not create a context
                    // (GPU blocklist, immediate context loss). The classifier
                    // keeps the message honest: the user-fixable WebGL family
                    // gets the explainer and NO panic — the page already
                    // tells the user what to do; every OTHER failure keeps
                    // the crash note and the panic so the console keeps the
                    // genuine bug's details.
                    let err_text = format!("{err:?}");
                    loading_text.set_inner_html(start_failure_message(&err_text));
                    if !start_failure_is_missing_webgl(&err_text) {
                        panic!("Failed to start eframe: {err_text}");
                    }
                }
            }
        }
    });
}

// The .ico container packer, shared with `build.rs` via `include!` (the
// module's doc comment carries the full story): the APP itself never touches
// icon bytes, so this is mounted for the tests only — `src/tests.rs` pins
// the packer's byte layout next to the generated artifacts.
#[cfg(test)]
mod icon_ico;

#[cfg(test)]
mod tests;
