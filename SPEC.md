# SPEC: "Russet" raster editor (Rust, Paint.NET-style MVP)

> **Agent instructions — read BEFORE starting work and follow literally.**
> 1. Read this file in full, then implement the milestones from §4 strictly in order, one at a time.
> 2. A milestone is considered done only when `cargo check` and `cargo clippy -- -D warnings` pass without errors or warnings; then run `cargo fmt`.
> 3. Do not add ANY dependencies beyond those listed in §1. Do not depend on `winit` or `wgpu` directly — they are already inside `eframe`.
> 4. Do not implement anything from §6 (out of scope). Do not improve what was not requested.
> 5. **All user-facing strings must be English only**, hardcoded (§0). No localization files, i18n crates, or translations.
> 6. If an internet example contradicts compiler errors, trust the compiler and the official template <https://github.com/emilk/eframe_template> for the `eframe` version pinned in Cargo.toml (newer eframe versions have a different signature for the `App` trait method than older articles).
> 7. Git is not a usable progress channel in this environment (the owner keeps git locally; the `.git` folder is not shared; sandbox commits are auto-generated). Instead, after each finished and verified milestone append one `M<N>: <short summary>`-style entry to `PROGRESS.md` (repo root) — see AGENTS.md "Git & progress log".
> 8. No `unwrap()`/`expect()` on execution paths involving user data (files, pixel indices) — show errors in a popup (§3.7); application panics are unacceptable. (`expect` in the `main.rs` entry point from the §2 template is allowed.)

---

## 0. Goal

A single-window raster application **"Russet"**: a canvas with drawing via three tools (pencil, brush, eraser), a top menu, floating "Tools" and "Palette" windows, undo/redo, zoom/pan, and PNG/JPEG open and save.

- **Platforms.** Development and running — **Windows**. A **web build (WASM, via trunk)** is required — milestone M8. Do not test the Linux build now (the code is portable anyway; `std::path` is allowed only in `file_io.rs`). **macOS is permanently out of scope** (the project owner has no Mac and never will).
- **UI language — English only.** All menu, button, dialog, and title labels are hardcoded English strings (lists are in §3). There will never be translations: do not add i18n.
- Development style: simple, straightforward code. No macro magic, no premature abstractions, no multithreading in application code.
- **Build:** daily work — dev builds only (`cargo run`), tuned for minimal rebuild time and low machine load (§1). The release profile is built manually by the owner when everything is ready — the agent does NOT need to build `--release` (except for the final M9 run).

## 1. Stack & build profile

| Crate | Version | Purpose |
|---|---|---|
| `eframe` (includes `egui`) | `0.37` | window (winit inside), event loop, all UI, rendering (glow — OpenGL, mipmap-capable); the `persistence` feature is compiled in (owner request 2026-11-23) with BOTH save channels deliberately off — see the persistence policy below |
| `tiny-skia` | `0.11` | stroke rasterization into the `Pixmap` pixel buffer |
| `image` | `0.25`, `default-features = false`, `features = ["png", "jpeg", "bmp", "webp"]` | PNG, JPEG, BMP and WebP read/write ("bmp" since 2026-11-26 — the in-crate codec, no new dependencies; "webp" since 2026-12-28, F17's decision — pulls in ONE pure-Rust crate, `image-webp` 0.2: full DECODE (lossy + lossless) and LOSSLESS-ONLY encode — the lossy flavor would need the C libwebp, which is wasm-hostile for the web build) |
| `rfd` | `0.15` | open/save dialogs (native: synchronous; web: `AsyncFileDialog` only) |
| `log` + `env_logger` (native) | `0.4` / `0.11` | logging (on web — `eframe::WebLogger`) |
| `winit` (native, Unix) | `0.30.13`, feature `wayland-csd-adwaita` | the same crate eframe resolves (cargo unifies them); the feature switches the Wayland CSD frame from sctk's bare `FallbackFrame` (its `set_title` is a no-op, no double-click-to-maximize) to `AdwaitaFrame` — title text + double-click maximize on GNOME (owner-approved 2026-11-16) |
| `arboard` (native) | `3.7.0`, `default-features = false`, `features = ["image-data"]` | the OS-clipboard bridge's read half (§3.13, the F18 OS-interop half, owner request 2026-12-23): `get_image` then `get_text` on paste; the token write rides egui-winit's own arboard. The EXACT version eframe's `clipboard` feature already resolves — feature-unified, ZERO new crates in any build; no runtime libs |
| `clipboard-win` (native, Windows) | `5.5`, `default-features = false` | the copied-FILE probe (owner report 2026-12-23: a .png copied in Explorer pasted nothing — Explorer writes only the `CF_HDROP` file list, which arboard does not read): the SAFE one-call wrapper `get_clipboard(formats::FileList)` picks up the copied file's path list; the probe picks the first png/jpg/jpeg/bmp entry and decodes it from disk (§3.13). Owner-ordered 2026-12-23 through the dependency flow — the owner's same-day law banned unsafe project-wide (`#![forbid(unsafe_code)]`), and the probe's FIRST hand-declared user32/kernel32 FFI stopped being an option; the crate is Windows-target-gated so the Linux/macOS/wasm graphs stay byte-identical, and it needs no runtime libs (user32/kernel32 already link into every Windows eframe build). Adds one tiny Windows-only transitive dep (`error-code`) |
| `wasm-bindgen-futures`, `web-sys` (web) | `0.4` / `0.3` | web entry-point plumbing |
| `winresource` (build-dependency) | `0.1`, `default-features = false` | the Windows exe icon resource: `build.rs` compiles the GENERATED OUT_DIR `icon.ico` (rendered at build time from the frozen `assets/made-without-ai/icon.svg` — no icon binaries in the repository) into the exe via rc.exe — WINDOWS target + `release` profile ONLY (owner request 2026-12-09: dev builds carry no icons); build-time only, no runtime code, no runtime libs. Approved via the AGENTS.md dependency flow |
| `resvg` (build-dependency) | `0.45`, `default-features = false` | the build-time SVG rasterizer: `build.rs` renders the frozen `assets/made-without-ai/icon.svg` DIRECTLY per size (the .ico ladder + the 256 px window PNG) into OUT_DIR under `target/` — the icon binaries are NOT committed (owner request 2026-12-09: generated on release into target); pure Rust, spec-complete (the render matches a browser pixel-for-pixel — it replaced the out-of-repo cairosvg pipeline that dropped the SVG's masks and `<use>` groups), no runtime libs, wasm-safe; the `text`/`raster-images` features are off (the SVG carries no `<text>`/`<image>` — re-enabling one is a dependency ask). Approved by the owner in chat 2026-12-09 ("build-зависимость resvg пойдёт" — F25 paid) |
| `png` (build-dependency) | `0.17` | the generated icons' PNG ENCODER: `build.rs` re-encodes every resvg render through it with a small deterministic search (6 filter modes × 2 deflate strengths, smallest wins — build.rs `encode_png`). The previous encoder, tiny-skia's own `encode_png`, rides png's `Fast` lane (fdeflate — encode speed over ratio), which left the gradient-heavy icon nearly uncompressed (owner report 2026-12-15); the search measured -47.5 % on the .ico ladder (33364 → 17529 bytes) and -56 % on the window PNG (18056 → 7955) at ~50 ms per full icon build. `version = "0.17"` unifies with tiny-skia's own png requirement — ZERO new crates in the graph; build-time only, no runtime code, no runtime libs. Approved by the owner in chat 2026-12-15 (the release build-dependency ask) |
| `svgmin` helper: `usvg` + `sha2` + `base64` (scripts/svgmin — build TOOL, not a package dependency) | `0.45` / `0.10` / `0.22` | the release web build's favicon minifier: a trunk `post_build` hook (Trunk.toml) runs `cargo run --manifest-path scripts/svgmin/Cargo.toml` — RELEASE profile only (the helper exits on any other `TRUNK_PROFILE`, so dev stays byte-identical); it rewrites the staged favicon as a one-line usvg document (the SAME usvg 0.45 line `build.rs` rides through resvg; precision 9 — the first that re-renders the frozen icon PIXEL-EXACT at 512/256/128/64/32/16 px, measured −53.5 %: 21740 → 10109 bytes), renames it to its own content hash and refreshes the link's sha384 integrity in the staged index.html. `sha2`+`base64` only recompute that digest. The crate is SELF-ROOTED: its pins live in `scripts/svgmin/Cargo.lock`, the main crate's Cargo.toml/Cargo.lock never see it — no runtime code, no runtime libs, no flake change. Approved by the owner in chat 2026-12-16 (the release-build minification task: "можешь использовать какую-нибудь новую зависимость") |

**Persistence policy — ONE saved setting, everything else off (owner request
2026-11-23).** eframe's `persistence` cargo feature is on. The two AUTOMATIC save
channels stay disabled: `NativeOptions::persist_window = false` (main.rs) and
`App::persist_egui_memory() -> false` (app.rs) — the OS-window geometry and the whole
egui `Memory` (every floating-window/dialog position + pivot + z-order, collapse
states, per-widget resize/scroll state, the theme preference, the launch-time input
options — measured headlessly 2026-11-23: a 35-s session with a stroke writes a
5 115-byte `app.ron` holding the keys `"window"` and `"egui"` under eframe's defaults;
none of that may come back) are never written or read. What the app's OWN `App::save`
writes is EXACTLY ONE thing — the Mouse4/Mouse5 mode (§3.14, owner request 2026-11-23:
"only the Mouse4/Mouse5 choice should persist"): the plain string `"always"`/`"never"` under
the key `"settings/mouse_side_buttons"` (no serde — eframe does not re-export it, so a
hand-encoded string is the whole format); choosing `Ask` back REMOVES the key, and
because eframe's `FileStorage::remove_string` marks the file dirty UNCONDITIONALLY
(while `set_string` dirties only on a value change) the removal happens only when the
key is actually present — the result: a user who never decided (or reset to Ask) keeps
a byte-empty storage and NO `app.ron` is written at all; a user who picked a side gets
one ~40-byte `app.ron` holding that one key and nothing else. eframe calls `save` on
its 30-s autosave and at exit (there is no request-save API), so a change lands within
that window. On web the same key becomes one `localStorage` entry (no
`egui_memory_ron` — `persist_egui_memory` is off); `persist_window` does not exist on
web. Unknown/corrupt stored values load as `Ask` (the fresh-session default). The
feature's one unavoidable side effect stays: eframe creates the app data FOLDER at
startup (Linux `~/.local/share/russet`, Windows `%APPDATA%\Russet\data`; app_id = the
`run_native` title "Russet"). The pinned tests (`app/tests.rs`, `mouse_side/tests.rs`)
force any future addition to `App::save` to be a deliberate settings decision.

Web build tool: **trunk** (installed once, §8). It is not a Cargo dependency.

Full `Cargo.toml` — use as is:

```toml
[package]
name = "russet"
version = "0.1.0"
edition = "2024"
rust-version = "1.95"

[dependencies]
# Renderer: default eframe features MINUS wgpu PLUS glow (OpenGL).
# Rationale: no in-process Vulkan/D3D driver (~3-5x lower RAM), and glow is the
# only renderer in egui 0.37 that supports TextureOptions::mipmap_mode (§3.4).
eframe = { version = "0.37", default-features = false, features = [
  "glow",
  "clipboard",
  "default_fonts",
  "links",
  "persistence",
  "system_fonts",
  "wayland",
  "x11",
] }
tiny-skia = "0.11"
image = { version = "0.25", default-features = false, features = ["png", "jpeg", "bmp"] }
rfd = "0.15"
log = "0.4"

# native (Windows):
[target.'cfg(not(target_arch = "wasm32"))'.dependencies]
env_logger = "0.11"

# The OS-clipboard bridge's read half (owner-approved 2026-12-23 — the full
# rationale lives in Cargo.toml): the EXACT version eframe's `clipboard`
# feature already resolves; feature-unified, zero new crates.
arboard = { version = "3.7.0", default-features = false, features = ["image-data"] }

# The copied-FILE probe's safe CF_HDROP wrapper (owner-approved 2026-12-23
# with the unsafe ban — the full rationale lives in Cargo.toml):
# Windows-target-gated, zero runtime libs.
[target.'cfg(windows)'.dependencies]
clipboard-win = { version = "5.5", default-features = false }

# Linux/Wayland CSD frame (owner-approved 2026-11-16 — the full rationale
# lives in Cargo.toml): AdwaitaFrame instead of sctk's bare FallbackFrame —
# title text, Adwaita buttons, double-click maximize on GNOME.
[target.'cfg(all(unix, not(target_arch = "wasm32")))'.dependencies]
winit = { version = "0.30.13", features = ["wayland-csd-adwaita"] }

# web:
[target.'cfg(target_arch = "wasm32")'.dependencies]
wasm-bindgen-futures = "0.4"
web-sys = "0.3"

# DEV — FULLY UNOPTIMIZED (owner decision 2026-11-18; the full rationale
# lives in Cargo.toml): the crate AND every dependency compile at opt-level 0,
# no debuginfo — dev builds must be fast, UI lag in `cargo run` is accepted
# (owner: "it's dev — it's fine if it lags").
[profile.dev]
opt-level = 0
debug = false

# RELEASE: built by the owner MANUALLY when everything is ready (LTO is slow).
# Do NOT run `cargo build --release` during development.
[profile.release]
lto = "fat"
codegen-units = 1
# NOT `strip = true` (= --strip-all): it deletes the wasm `target_features`
# custom section, and wasm-bindgen can no longer detect the enabled Wasm
# features — it warns on every release build and guesses. `debuginfo` keeps
# the custom sections; the dist/ wasm is cut to size by wasm-opt AFTER
# wasm-bindgen anyway (§2.2, PERF.md §1/§4).
strip = "debuginfo"
```

About build speed:
- cargo and trunk **already build in parallel on all cores** — do not pass `-j`, do not disable parallelism, do not touch `codegen-units` in the dev profile.
- The dev profile is FULLY unoptimized (owner decision 2026-11-18), so even the first build compiles without optimizations and stays in minutes; the app itself runs unoptimized — UI lag in `cargo run` is expected and accepted (dev is for visual checks, not feel).
- Environment requirement: Rust newer than `1.95` (`rustup update`). For a Linux build, `libxcb-*-dev`, `libxkbcommon-dev`, and `libgtk-3-dev` will be needed eventually (for the `rfd` crate) — NOT required now.

## 2. Architecture

Project structure (the split is mandatory; a monolith is forbidden). The normative
requirement is the module split listed below, NOT a file tree: no file tree is kept in the
docs (owner decision 2026-11-11) — agents list the actual files with their own tools when
they need them. Test files follow the `<module>/tests.rs` rule below and are implied for
every tested module; they are not listed anywhere.

Mandatory top-level modules: `main` (TWO entry points: native `run_native` and web
`WebRunner`; template in §2.1), `app` (`struct App` — all state; the ORCHESTRATOR: frame
flow, undo/redo, the canvas widget, texture sync), `canvas` (the COMPOSITE display
buffer: visible layers blended, resize, pixel access), `tools` (enum Tool, struct
ToolState, stroke rasterization), `history` (the read-only `ActionLog` convenience
view), `layers` (REAL layers: buffers, per-layer PNG-snapshot history trees,
composite — owner request 2026-11-13), `file_io` (open/save PNG/JPEG; native/web cfg branches live
only here, in `app/document.rs` and at `app.rs` call sites — §3.10), `palette` (fixed
array of 34 preset colors, 2 rows × 17), `text` (text
rasterization through egui's font atlas). Cohesive subsystems are CHILD modules of `app`
in `app/` — they see App's private fields; new subsystems are added there, never grown
into `app.rs` (current ones: viewport/camera, dialogs, document lifecycle, input
handling, top menu, floating windows, §3.11 placement, preview gestures, text tool,
the Tool Log and Layers windows (the former `panels` module, split 2026-11-17), History Tree windows, feature-gated MCP server; see the module map at the top
of `app.rs`). Root web config: `Trunk.toml` targets
`web/index.html` → `dist/` (§2.2). `PERF.md` is the RAM / build-speed reference backlog —
a design note, not a spec.

**Tests are separate files** (owner decision, 2026-11-09): production sources contain no
`#[cfg(test)] mod tests { … }` blocks. A module with tests ends with `#[cfg(test)] mod tests;`
and the tests live in the sibling `<module>/tests.rs` (`src/canvas/tests.rs`,
`src/app/placement/tests.rs`, …). The tests file is a child module, so it reaches private items
with `use super::*;` and no visibility changes. There is no crate-root `tests/` directory (the
crate is a single binary, no lib target). Full rules: `AGENTS.md` → "Tests".

### 2.1 `main.rs` — skeleton (both platforms at once, following the eframe_template)

```rust
#![warn(clippy::all, rust_2018_idioms)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // no console in release on Windows

mod app;
mod canvas;
mod file_io;
mod history;
mod palette;
mod tools;

use app::App;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    env_logger::init();
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            // owner-set fixed minimum (not derived from the default)
            .with_min_inner_size([500.0, 400.0]),
        ..Default::default()
    };
    eframe::run_native("Russet", native_options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;
    eframe::WebLogger::init(log::LevelFilter::Debug).ok();
    let web_options = eframe::WebOptions::default();
    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window().expect("No window").document().expect("No document");
        let canvas = document
            .get_element_by_id("russet_canvas")
            .expect("Failed to find russet_canvas")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("russet_canvas was not a HtmlCanvasElement");
        let start_result = eframe::WebRunner::new()
            .start(canvas, web_options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
            .await;
        if let Some(loading_text) = document.get_element_by_id("loading_text") {
            match start_result {
                Ok(()) => { loading_text.remove(); }
                Err(err) => {
                    loading_text.set_inner_html("The app has crashed. See the developer console for details.");
                    panic!("Failed to start eframe: {err:?}");
                }
            }
        }
    });
}
```

### 2.2 `web/index.html` (trunk entry page) + `Trunk.toml`

```html
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0, user-scalable=no" />
  <title>Russet</title>
  <!-- Trunk resolves href relative to THIS file; the manifest is one level up.
       --all-features: trunk 0.22 runs wasm-opt on release builds, and its
       bundled wasm-opt 131 rejects the bulk-memory ops Rust 1.99 emits. -->
  <link data-trunk rel="rust" href="../Cargo.toml" data-wasm-opt-params="--all-features" />
  <style>
    html, body { margin: 0; padding: 0; width: 100%; height: 100%;
                 overflow: hidden; background: #1e1e1e; }
    #russet_canvas { width: 100%; height: 100%; display: block; touch-action: none; }
    #loading_text { position: fixed; top: 50%; left: 50%; transform: translate(-50%, -50%);
                    color: #cccccc; font-family: sans-serif; }
  </style>
</head>
<body>
  <canvas id="russet_canvas"></canvas>
  <div id="loading_text">Loading Russet…</div>
</body>
</html>
```

`Trunk.toml` (repo root) points trunk at the page and keeps the output out of the root:

```toml
[build]
target = "web/index.html"
dist = "dist"
```

Why the explicit `data-trunk` link: trunk defaults to looking for `Cargo.toml` next to the HTML
file, so once the page lives in `web/` the manifest must be declared (`href="../Cargo.toml"`).
The link also makes the wasm entry explicit instead of relying on trunk's auto-discovery.

`data-wasm-opt-params="--all-features"` is a **build requirement**, verified on trunk 0.22.1:
release builds run wasm-opt by default, and the bundled wasm-opt 131 rejects Rust 1.99's
bulk-memory instructions (`memory.copy operations require bulk memory operations`) without the
feature flags. This is not the wasm-size optimization from §6 — the measured effect is only
5.32 MB → 5.02 MB (`-O`; `-Oz` gives 4.94 MB) — it just makes trunk's default release pipeline
succeed.

Page requirement: nothing scrolls (`overflow: hidden`), the canvas fills the screen, otherwise Space and the mouse wheel will scroll the page instead of reaching the app.

## 3. Functional requirements

### 3.1 Top menu (all strings in English)
`egui::TopBottomPanel` + `egui::menu::bar`. Items:

- **File**: New… (Ctrl+N), Open… (Ctrl+O), Save (Ctrl+S), Save As… (Ctrl+Shift+S), separator, Exit (native build only; do not show on web).
- **Edit**: Undo (Ctrl+Z), Redo (Ctrl+Y; Ctrl+Shift+Z triggers the same redo action). Items are disabled when the corresponding stack is empty — the active layer's since 2026-11-13, the CANVAS tree's while the canvas-size pseudo-row holds the Layers window's selection (owner request 2026-12-17, §3.6). Selection ops (owner request 2026-11-20): Copy (Ctrl+C), Cut (Ctrl+X), Paste (Ctrl+V) — the same actions the Select panel's buttons run; Copy/Cut are disabled without a selection, Paste without the in-app clipboard (§3.13). Select All (Ctrl+A, owner request 2026-11-24) sits
after Paste — the same action the hotkey runs (§3.9), a plain always-enabled button (a canvas always exists
to select).
- **Canvas**: Resize Canvas…
- **View**: Zoom 100% (Ctrl+0), Fit to Window, separator, Tools, Palette, History Tree, Tool Log and Layers checkboxes (open/close the corresponding windows; the Tool Log checkbox was labeled "History" until 2026-11-13). The Tool Log checkbox is ALWAYS live and is the only lever over its window: since the owner request 2026-12-16 the Tool Log window STARTS HIDDEN on every platform (the former smartphone-only compact rule made global — §3.6's log bullet and §3.11), so the fresh session opens without it and the checkbox re-opens it; nothing appears or disappears on its own.
- **Help**: About (owner request 2026-11-13 renamed the ITEM from "About Russet"; the window it opens keeps the "About Russet" title; owner request, 2026-11-09) — opens the non-resizable, non-collapsible "About Russet" window: name, version (`CARGO_PKG_VERSION`), one-line description ("A tiny bitmap paint program written in Rust with egui/eframe." — owner request 2026-11-18: the window must say the project is written in Rust), a GitHub repository hyperlink ("GitHub: George-Noise/russet" → `https://github.com/George-Noise/russet`, owner request 2026-11-18; `ui.hyperlink_to` opens the system browser on native builds through eframe's `links` feature and `window.open` on web), `Platform:` — one of Wayland (Linux), X11 (Linux), Windows, macOS, Web (WASM) — and `Renderer:` (OpenGL on native, WebGL on web). The platform string comes from `crate::platform_label()` in `main.rs`, which mirrors winit's Linux backend choice (`WINIT_UNIX_BACKEND` override, then `WAYLAND_DISPLAY`/`WAYLAND_SOCKET` → Wayland, else `DISPLAY` → X11); the window has a Close button and no `open` flag (same pattern as the Error dialog).
- **Theme** (owner request 2026-11-18; v2 pass the same day): a menu-bar button BETWEEN View and Help, labeled just `Theme` — a menu with three radio options: Dark, Light and System (System follows the OS preference and is the STARTUP default). The plain labels are deliberate (owner v2 pass): no ": Dark" suffix on the button — the picked theme is visible by opening it — and no "(follow the OS)" explanation on the System option. The choice applies immediately through `App::apply_theme` → `Context::set_theme` (egui re-styles every widget the next pass; the icon atlas re-rasterizes through its `(pixels_per_point, theme)` key) and the Tool Log records it ("Theme: Dark" etc.). The MCP `set_theme` tool (dark/light/system) runs the SAME code path — the owner asked for the switcher in BOTH the top panel and MCP.
- **Settings** (owner request 2026-11-23): a menu-bar button AFTER Theme and BEFORE Help (Help ALWAYS stays the LAST menu item) with ONE item, `Settings…`, that opens the Settings window (§3.14) — the same one-action shape the Canvas menu has with `Resize Canvas…`.

### 3.2 "Tools" window
Floating `egui::Window` titled "Tools", open by default, movable, auto-sized (`Window::auto_sized`: the window hugs its content and the user cannot resize it). On its FIRST open it sits 0.5rem (8 pt) from the left edge and a bit ABOVE the vertical center: 40% of the FREE vertical space (the space not occupied by the window) is above the window and 60% below it (owner request 2026-11-11). `Window::pivot(Align2::LEFT_CENTER)` + `default_pos(ctx.content_rect().left_center() + vec2(0.5 * REM, 0.0))` set the left gap and a centered start (`REM = 16 pt` — egui 0.37 has no rem API; the constant is `app/placement.rs::FIRST_OPEN_GAP`); the exact 40/60 split is applied ONCE on the first frame, when the auto-sized height is first known, through the placement glue (`app/placement.rs::TOOLS_FIRST_OPEN_RATIO` + `first_open_ratio_pos`). `default_pos` is consumed only while the window has no stored area position — afterwards the user's placement (§3.11) always wins.

- Tool buttons are ICON buttons in a TWO-COLUMN grid (owner request 2026-11-18: "two columns for now — it will be reworked later, I have a better idea"; the rework is debt F15, the column count stays the configurable `app/windows.rs::TOOL_COLUMNS`). Each button is a 1.5rem (24 pt) icon centered in a small square with the selectable-label visual states — selected = the selection fill + stroke, hover = the hovered fill; the active tool is visually highlighted. Since the v4 pass (owner 2026-11-18) the REST/HOVER fills are the light-theme widget fills DIMMED A STEP (−14 per channel, `tool_button`'s `dim`) — the full gray(230) light-theme button contrasted hard against BOTH themes' window background; the selection fill keeps the bright selection blue so the active tool pops. Hovering a button shows a TOOLTIP with the tool's name and its keyboard key ("Pencil (P)", "Brush (B)", … — the single source `app/tool_icons.rs::label`). The icons are RASTERIZED ONCE per scale change by the pure `app/tool_icons.rs` (tiny-skia — a dependency the canvas raster ops already pay) into egui textures via `Context::load_texture_cached`: a button's per-frame cost is one textured quad, never a re-tessellation (owner request 2026-11-18). The icons are FULLY THEME-INDEPENDENT since the v4 pass — fixed rims (below) + the FIXED monochrome ink `TOOL_INK` (gray 64 — the light-theme text color a bit darker, owner v4: the Line/Shape/Text icons must not flip between near-white and near-black) — so the atlas key is just `pixels_per_point`; the old theme re-raster died with its reason (the v2 theme-aware rims/ink). COLORED and MONOCHROME icons share the SAME draw pipeline (closed polygons + round-cap strokes through the shared primitives, plus the arc/quadratic sampling helpers): colored are Pencil (classic yellow body with light/dark facets, wood cone, black graphite tip, metal ferrule, eraser on the end), Brush (varnished-wood handle, small metal ferrule, bristles with a loaded tip), Eraser (the classic pink two-face slab, the same dark-plum rim as the set — owner v4: its light-pink outline blended with the faces and broke the style) and Eyedropper (a pipette — a CYLINDRICAL glass tube with a blue liquid stripe, a cone ONLY at the tip (owner v3 pass: "still a bit like a needle"), a WIDE metal collar ring between tube and bulb — owner: "the wide piece between the glass and the bulb made the image stick" — and a dominant round rubber bulb); monochrome (the fixed `TOOL_INK`) are Line (an S-CURVE, not a straight segment — the tool itself has curve mode), Shape (a rectangle and a CIRCLE — the owner replaced the diamond) and Text (a serif-curved big T with a small lowercase t beside it). The colored icons' outline is 1.25 pt, the SAME dark rim in BOTH themes and one rim hue per tool (owner v3 pass 2026-11-18: the v2 theme-aware light rim was REVERTED — the tool buttons carry the LIGHT-theme look in the dark theme instead, so ONE drawing reads well everywhere; `windows.rs::tool_button` picks its resting/hover/selected fills from `egui::Visuals::light()` regardless of the active theme). The hand-held tools point down-left. The Eyedropper's icon doubles as its CANVAS CURSOR (owner request 2026-11-18): while the Eyedropper is active and the pointer is over the canvas, the pipette is pushed as the OS cursor via `Context::set_cursor_image` (egui's `CustomCursorImage` — straight alpha, hotspot at the pipette tip, `Arc` identity dedupe in egui-winit) with `CursorIcon::Crosshair` as the fallback for backends without custom cursors (web). The Tools window itself contains ONLY the tool list — the per-tool settings live in the magnetized panel below (owner request 2026-11-17). The window's TITLE BAR is kept but its LABEL is hidden (owner v5 2026-11-18 — the v4 `title_bar(false)` removed the whole bar while only the title TEXT had to go): the title is an EMPTY STRING, which renders the bar (drag strip + buttons) minus the text (`window.rs::title_ui` builds the bar from the button atoms regardless of the text), and the explicit `tools_window_id()` keeps the identity — egui derives a window's Id from its title, an empty one included (`Window::id` doc: "Required if the title changes, or is shared with another window"); the ✕ (`.open`) and View ▸ Tools both close the window. Since the v6 pass (owner 2026-11-19, "variant A2" — the owner's pick among the measured header-width options) the strip FITS the window: egui's default title frame carried the window frame's 6-pt side margin, and an auto-sized window's strip is free to PAINT wider than the window, so the both-buttons strip (2 Heading-height button atoms + 4 item-spacing gaps = 73.4 pt of content) painted ~85.4 pt against the ~74-pt window and the ✕ landed half outside it (AGENTS.md quirk). The fix is `Window::title_frame` fed with egui's default window frame whose `inner_margin.left/right` are ZEROED (`app/windows.rs::tools_title_frame`): the strip now paints exactly the window's width, both buttons sit inside it, and the VERTICAL padding stays — the strip's height, fill and rounded top corners are unchanged (variant A, `Margin::ZERO`, additionally shrank the strip vertically and shifted the window's first-open position; not picked).
- The per-tool settings that used to sit below the tool list inside the Tools window live in a SEPARATE panel magnetically attached to it (owner request 2026-11-17): a title-bar-less, immovable, content-hugging `egui::Window` (`app/windows.rs::tool_settings_window_builder`), whose position `Window::fixed_pos` re-applies EVERY frame from the Tools window's drawn rect — no stored area position (a drag, a stale state) can ever win over it, so the panel cannot be dragged or otherwise detached from the Tools window ("with no way to detach it, for now"). The position math is the pure `app/placement.rs::magnet_settings_pos` with the state `ToolSettingsPlacement` (the panel's LAST DRAWN size — egui knows the true size of an auto-sized window only after its first, invisible layout pass):
  - Vertical: the panel prefers the space BELOW the Tools window — its top edge sits a `TOOL_SETTINGS_GAP` = 0.25rem (4 pt) gap below the Tools window's bottom edge. When it would not fit between that edge and the main window's bottom edge, it flips ABOVE the Tools window — its bottom edge sits the same gap above the Tools top edge. A panel that fits nowhere (pathologically small main window) is clamped into the main window (egui's own area constrain is the backstop).
  - Horizontal: the panel aligns the edge on the side of the main-window center the Tools window sits on — Tools window left of center → the panel's LEFT edge aligns with the Tools window's left edge; right of center → the RIGHT edges align (exactly centered counts as right).
  - The panel is drawn only while the Tools window shows its BODY AND the current tool has settings: Pencil and Eyedropper have none, so for them the panel is not drawn at all. A COLLAPSED Tools window (the title-bar collapse button, or double-clicking the bar) shows no tool list, so the panel hides with it (owner request 2026-11-19) and comes back the frame the window is expanded again; the guard is `Window::show`'s `inner.is_some()`, which egui reports as `None` exactly while the collapsing body is closed (`app/windows.rs::settings_panel_shown`, headless regression test + the `scripts/gui_collapse_check.sh` probe).
- Per tool the panel shows the SIZE BLOCK first (owner request 2026-11-20, "the Size label itself needs to sit above the slider"; Brush, Eraser, Line and Shape — SHOWN and ENABLED for these; a tool without a size setting gets NO slider, not a disabled one — owner request 2026-11-17 retired the former disabled-when-unapplicable slider that lived in the Tools window): the "Size" label sits ABOVE the slider (`app/windows.rs::size_block_ui`), the slider is narrowed to the Shape panel's widest button row — `app/windows.rs::SIZE_SLIDER_W` = 3 × 28 + 2 × 6 = 96 pt (egui's `Slider` takes its width ONLY from `spacing.slider_width` — the default 100 pt; a container's max width cannot narrow it, so the block's scope pins it); right of the slider a click-to-type number box (`egui::DragValue`, range 1..=10 000) accepts sizes ABOVE 100 while the SLIDER itself stays limited to 1..=100 (owner request 2026-11-20: "let the user enter a Size above 100 manually, while the slider itself stays capped at 100") — the slider binds to a clamp COPY and writes back only when dragged, because egui's default `SliderClamping::Always` would otherwise clamp the bound value EVERY frame; with 250 typed the thumb just pins at the right end and the entered value survives. For Line and Shape a `app/windows.rs::SHAPE_GROUP_GAP` (9 pt) after the block separates it from the button rows by the SAME 12-pt step that separates the Shape panel's own button rows (owner request 2026-11-20: "the same height as between the buttons in Shape" — the 9-pt gap + egui's 3-pt item spacing; Brush/Eraser have nothing below the slider, so no gap). The Line tool adds (owner request 2026-11-20 — the pass that reshaped the Shape panel, "the same in style and spacing") ONE row of TWO icon buttons in the Tools window's button style — the same 28-pt squares, the light-theme states, the tooltips — replacing the former word "Mode" radio: Straight and Curve (`app/windows.rs::line_settings_ui`), the buttons drawing the LINE TOOL's emblem (`tool_icons::LineIcon` — the mark the Tools window's Line button strokes: the Curve choice pixel-for-pixel the tool's icon, the Straight choice the same stroke unbent), sitting EXACTLY the Tools grid gap `app/windows.rs::TOOL_GRID_GAP` (6 pt) apart, the tooltips carrying the old words (`tool_icons::line_icon_label`); in Curve mode the two hint lines stay UNDER the row. The Shape tool adds the two KIND icon buttons, the Fill / Outline / Fill+Outline MODE icon radio and the outline-PLACEMENT icon radio (below); the Text tool shows the two placement hint lines ("Click or drag on the canvas to place text;" / "font size is set in the Text window.").

The Text tool's entry window (owner request 2026-11-10, `app/text_tool.rs`): a press on the canvas anchors the small "Text" window next to the anchor point and opens a text field with the Size slider — each further press (re)places the anchor, the button choosing the frozen color (LMB → primary, RMB → secondary, like every other tool). The anchor is NOT click-only (owner request 2026-12-22): while the press that started it STAYS HELD, the anchor follows the pointer every frame — regardless of hover (the pointer may leave the canvas rect mid-drag and the window may occlude it), clamped into the canvas rect so the placement stays on-canvas — and the window follows; the release leaves the anchor where the drag dropped it; a plain click (press + release in one frame) still places at the click point. The field is a MULTILINE editor (owner request 2026-12-22): a BARE Enter or "Place" commits, Esc / "Cancel" / the window's X discard — and Enter under ANY of Ctrl/Shift/Alt inserts a line break at the field's cursor instead of committing (each key event's OWN modifier state decides — the widget's `return_key` is disabled, so the widget never touches Enter; key repeats stack breaks; the commit rasterizes the whole buffer, rows breaking at the explicit `\n` — the preview renders the same breaks).

The Line tool's modes and their commits (owner request 2026-12-05 — the line rework):
- **Modes — THREE** (`app/tools.rs::LineMode`): the Straight drag (unchanged), the CURVE polyline (click adds vertices, Backspace pops the last, Enter/double-click/right-click commits, Esc cancels) and the new **BEZIER**: a click places a corner anchor; a press–drag on empty canvas places an anchor AND pulls its symmetric handle pair out (the pen-tool gesture — the handles mirror around the anchor until the release; a pull that never leaves a half-pixel radius leaves the anchor plain). The Bezier's segment between two anchors is the CUBIC through their handles (`handle_out` steers the segment leaving an anchor, `handle_in` the segment arriving; a `None` handle = the curve runs straight into the anchor — a corner). The mode row is three icon buttons: the Straight choice draws the LINE TOOL's emblem unbent, the **Bezier choice strokes the emblem exactly as the tool button does** (the old smooth mark — the owner's swap: the polyline's icon belongs to the Bezier now) and the **Curve choice draws a NEW sharp zigzag** so the three read apart (`tool_icons::LineIcon`).
- **VERTEX EDITING before the commit** (owner request 2026-12-05: "drag the points to even the line out"): while a polyline or a Bezier is pending, a press NEAR an already-placed anchor — or near one of the Bezier's handles — GRABS that piece instead of adding a point (the pure `app/preview.rs::grab_at`: handles first, then the nearest anchor, 8 pt on SCREEN scaled into canvas units), and the drag moves it live; a moved anchor carries its handles along, a dragged handle steers its one tangent. The release ends the grab; the gesture continues (more points, or commit). While a grab of an EXISTING piece is in flight, the RUBBER anchor does not paint (owner request 2026-12-07: "нужно чтобы при перетаскивании уже созданного узла линии не рисовалось предполагаемое место нового узла, потому что он мешает видеть перетаскиваемое" — the presumed place of the next node sits on the pointer and would hide the dragged piece; the pure rule `app/preview/overlay.rs::rubber_paints` — a fresh Bezier pull keeps its own pre-existing suppression).
- **PER-END CAPS** (`app/tools.rs::LineCaps`, the panel's "Caps:" row — two CHECKBOX-buttons with icons: the left one rounds the line's START, the right one its END; checked = rounded, unchecked = the flat butt cut; both on = the default, every earlier version's look): the owner's 2026-12-06/07 reports drove the scheme through four rounds, and V103 (the owner's "нужно рисовать без Cap и с Cap в одном месте, чтобы меньше плодить разного кода") unified it to ONE kitchen: EVERY caps combination paints as ONE `FillRule::Winding` fill of the stroke's own SILHOUETTE (`shapes.rs::open_silhouette_path`) — the library-stroker lanes (the old both-on/both-off shortcuts) are GONE, and with them the whole fold-and-hole class of tiny-skia's stroker (the small-shape hole of 2026-12-06 was its work; the open lines can no longer meet it). The silhouette FOLDS the point chain into chords whose sag (the max deviation of the group's samples from the group's chord) stays under 0.15 px — the strip ⊥ the group's chord covers the group exactly as a per-sample strip would, the edge stays ON the stroker's edge — and every group contributes ONE half-width rectangle (a dash SHORTER than the half-width folds into ONE chord, so its ends carry no joint extensions at all); the smooth joints need no disks because each rectangle grows toward its joint by exactly the distance at which the neighbors' OUTER edges meet on the joint's bisector (`r·tan(θ/2)` + a quarter pixel, BOTH chords read FORWARD — a reversed chord reads as π − θ and explodes `tan` to ~1e16, stretching the rectangle across the coordinate space: the fill hammers a giant bbox, the 52 ms frame the bench caught); the RARE steep joints (a turn over 25° — a polyline vertex or a handle-driven cusp) contribute their half-width disks as the round JOIN would, every sampled disk's chord count FOLLOWS ITS RADIUS (`shapes.rs::disk_steps` — the chord sag stays under 0.1 px at ANY radius: the owner's 2026-12-07 angularity report, "ненастоящий круг... выглядит угловато" — the fixed counts went visibly polygonal once a manually-typed size passed 100; the size box accepts up to 10 000, so the radius is unbounded in practice), and every CAPPED end contributes a cap HALF-disk — a semicircle bulging OUTWARD past the end's cap plane, closed by the chord ON the plane (the plane coincides with the body's own butt cut; a FULL disk reached over the OPPOSITE uncapped plane on a dash shorter than the half-width and painted a round bulge past the flat cut — the owner's stubby-dash report 2026-12-07: "когда рисуется маленькая чёрточка то получается что-то корявое"). Winding merges the overlaps into one coverage — the cap disk and the butt plane ADD UP (a pixel straddling the plane reads c1 + c2 = 1), so the single-cap WEDGE ("когда выбран только один Cap то происходит какой-то белый зазор между Cap и линией") and the returning-segment CUT ("отключение Cap обрезает и то что не следовало бы") both stay fixed, a translucent color still blends exactly once, and the disks are wound the SAME direction as the rectangles (rect-as-is + decreasing-angle disks — the only hole-free pairing; an opposite winding ZEROES the overlap and punches holes). THE SPEED (the owner's 2026-12-07 reports: "теперь алгоритм когда один из Cap выключен очень неэффективен" and "очень медленно работает алгоритм в безье"): the V99 lane zeroed a bbox scratch, stroked it, disked it in Plus and blitted the whole box back EVERY frame — 353 ms per 100-segment line on the gates lane; the V100 silhouette dropped the buffer but kept a disk PER FLUTTER SAMPLE — ~55 ms on a 6-cubic Bezier, AND those per-sample disks REACHED OVER the uncapped end's butt plane (a disk centered a couple of pixels from the end paints a round cap where the checkbox says butt — the owner's "не работает отключение Cap в безье если хотя бы один Cap включён"); the folded silhouette carries ~200 subpaths instead of ~4-40 thousand and lands at ~15 ms on the same bench (3.7× over V100, the Bezier is no longer slower than the polylines). The extent of the dirty rect comes from the FLATTENED chain, not from the anchors and handles — a far-pulled handle must not inflate the preview scratch (the drag-lag law). The Bezier stays FLATTENED first (`shapes.rs::flatten_bezier` — the chain both the stroke and the silhouette derive from, so the planes coincide by construction). A degenerate dot draws nothing when both caps are off (the no-op gesture rule of 2026-12-05 keeps the node away). The caps snapshot into the gesture like the colors (a mid-gesture panel switch cannot change what the commit draws). Regression net: `tools/tests/caps_seam.rs` — the interior-seam detector over the polyline matrix and the curved Bezier in both single-cap orientations, the both-caps baseline, the one-blend law, the flat-cut pin, `the_caps_never_eat_the_body` (a both-caps raster minus every partial-caps variant must differ ONLY within the cap radius of the endpoints), `the_one_cap_silhouette_matches_the_all_caps_stroke` (the silhouette equals the all-caps stroke outside the ends' cap zones and the joints' AA rings), `the_bezier_uncapped_end_stays_a_butt_cut` and `the_uncapped_end_stays_butt_with_a_short_first_segment` (the coverage never paints over an uncapped plane — the owner's Bezier report, and the stub-segment kink case).
- **ROUND JOINS** (owner request 2026-12-05: "smooth at the corners" — the screenshots' miter spikes are gone): the polyline's and the Bezier's commits stroke with `LineJoin::Round`; the Shape tool's rectangle KEEPS its miter corners (a rounded rectangle is a different shape).
- **THE PREVIEW IS THE COMMIT'S OWN RASTERIZER** (owner request 2026-12-05 for the lines, extended to the shapes 2026-12-06 — every preview-then-commit gesture's divergence is gone by construction): every line gesture's preview is rasterized per frame into an off-layer scratch (`tools::polyline_scratch` / `bezier_scratch` — the SAME path builders, stroke painter, canvas crop and selection mask the commit runs) and uploaded as an overlay texture. THE SHAPE TOOL'S PREVIEW TOO (`tools::shape_scratch` — the same fill-then-outline paint body, the same canvas crop and mask; owner request 2026-12-06): egui no longer strokes the preview at all — its feathered stroke self-intersected on a tight curvature and the SIZE-100 ELLIPSE PREVIEW SPIKED (the owner's bowtie-fan screenshots: the shrunk outline inverting inside the oval); and tiny-skia's own stroker FOLDS on the same curvature when the inward offset exceeds the flatter end's radius of curvature (`shapes.rs::stroke_folds`) — rendering bogus rings and lens holes (the owner's Size-100 small-shape hole, amended the same day). On such ellipses the band paints through the FOLD-SAFE SILHOUETTE ROUTE (`shapes.rs::paint_silhouette_band`): [bounds + reach] minus [bounds − reach] — exact for circles, exact on the axes, smooth everywhere, and SOLID whenever the band swallows the shape (the owner's "no hole at small sizes"); rectangles and fold-free ellipses keep the exact stroked rendering at every width. The canvas→screen mapping is the canvas texture's own, so the preview lands pixel-exact where the commit will (up to the 8-bit AA rounding steps the scratch's intermediate quantization costs — pinned by test). The vertex/handle markers (white dots; the Bezier's thin handle guides with smaller dots) and the diameter guides stay egui — UI affordances, not paint. The pending paint's DISPLAY is the WET-DISPLAY INTEGRATION (owner bug report 2026-12-21 — the F27 payment; the 2026-12-18 tinted-texture overlay is RETIRED: it drew the pending paint as an alpha texture OVER the canvas display, where the active layer's own dimmed content beneath the pending footprint showed through and stacked with it — the owner's report: an OPAQUE second square's overlap with the first read MORE opaque than either square, correct again only at the release; the algebra `ink·o ⊕ (layer·o ⊕ backdrop)` vs `(ink ⊕ layer)·o ⊕ backdrop` kills every overlay fix, src-over scaling does not distribute over over). The frame's rasters (the scratch, and the multi-calque layers' cached rasters) stamp into the wet view of the ACTIVE layer's plane content (`app/preview/wet.rs` — the layer's pixmap blitted at its plane offset, plus the ink composited over), and the display buffer recomposites over the ink's region with the active layer's pixels substituted (`layers::composite_with_wet` — same visibility, same opacity): the ink merges INTO the layer (src-over inside the layer) BEFORE the layer's opacity scales it, so the in-flight ink shows EXACTLY the bytes the release produces at any layer opacity, over any backdrop (the checker included), under the layers above the active one, and read live (a mid-session slider, visibility or active-layer change shapes the next frame; a switch restarts the wet). The pending ink never touches the LAYERS' pixmaps or the history — the commit stays the single writer of layer pixels; a cancelled preview (Esc, a tool switch, any reset) restores the plain composite over the touched rect and leaves no trace, and Save mid-gesture never bakes the pending ink (the display buffer returns to the committed state before the encode). The affordances stay full-color.
- **THE MULTI-CALQUE LINE PREVIEW** (owner request 2026-12-07: "делаем несколько калек... перерисовывать только ту часть, которая изменяется, а остальное держать в отдельной кальке" — and "быстро, даже в самом неоптимизированном билде"): the multi-point line's preview paints through SPLIT layers instead of one whole-line scratch rebuilt and re-uploaded on every pointer move (`app/preview/layers.rs`). The stable pieces live in CACHED canvas-clipped rasters: the PREFIX (the line's head up to the split anchor — rebuilt once per click) and, while a vertex/handle grab moves a MIDDLE anchor, the SUFFIX (the line's tail past the moved piece — rebuilt once per grab start); the live TAIL (the split anchor .. the moving end) re-renders per frame into a scratch whose box stays a fraction of the whole line's — the per-frame RENDER AND the per-frame display recomposite both shrink from the whole line to the tail's boxes (the wet display erases the previous tail's rect ∪ the current one; the stable rasters stamp over the region only). The split RULES: a junction anchor never sits next to a MOVING piece (its two adjacent segments must both be stable — the plan `layers::plan_layers` puts the junction one anchor beyond the unstable range, so the tail window covers the grabbed piece with a spare stable segment on each side); junction ends butt-cut and carry no caps, the STATIC side draws ONE full junction disk (`tools::Junction::disk_mine`) and both sides extend across the smooth turns from the SAME fixed step pair (`layers::junction_steps` — both sides derive the pair without reading each other's renders, so their extensions meet on the same bisector exactly as the fold's own group-boundary extensions do); a static side that rendered nothing (a fully collapsed sub-chain) flips its junction disk to the tail — the side's body is disks on the shared anchor and one disk covers them all. Translucent ink blends exactly ONCE in the whole-chain fill — the split would double-blend at the junctions, so translucent colors fall back to the whole-line scratch; a collapsed tail likewise. The commit is UNTOUCHED (one fill straight on the layer), so the preview keeps being the commit's own output — the parity net `app/preview/layers/tests.rs` pins it: the split may miss no more of the library stroker's own round-join ground truth than the whole-chain render does (both are the silhouette's approved approximation; a split-only hole would stand out), and beyond the AA overlap of the junction's fills and the tail window's own fold regrouping the rasters must agree structurally (a missing piece or a shifted layer lights up hundreds of pixels).
- Shape (U) — since owner request 2026-11-20 the word radio and the checkboxes are ICON BUTTONS in the Tools-window button style (the same 1.5rem icon squares, light-theme states, tooltips): the KIND row is two buttons — the square and the circle drawn as neutral previews (a mid-gray fill `app/tool_icons/draw.rs::SHAPE_PREVIEW_FILL` + the fixed ink rim) selecting Rectangle / Ellipse — and, after a group gap (`app/windows.rs::SHAPE_GROUP_GAP`, the distance-separates-meaning principle; the owner's 2026-11-20 spacing pass: WITHIN a row the buttons sit EXACTLY the Tools window's element gap `app/windows.rs::TOOL_GRID_GAP` (6 pt) apart horizontally, and the rows separate VERTICALLY by 12 pt — egui's 3-pt item spacing plus the gap — a step FURTHER apart than that horizontal gap, so the three groups read as groups), the MODE row is a THREE-WAY RADIO over `app/tools.rs::ShapePaint` (the follow-up the same day: "not 2 choices but 3, and that is already a radio"; the former two TOGGLES' "both on" state was reachable only by a hidden second click — the explicit third choice replaces it, and EXACTLY one paint is ever active): Fill (the Shape TOOL's emblem — the rectangle + circle of the Tools window's Shape button — drawn SOLID in the fixed ink), Outline (the SAME emblem HOLLOW, rim only — pixel-for-pixel the tool's icon) and Fill + Outline (the emblem with the gray fill UNDER the ink rim — both ingredients visible, the vocabulary the kind previews speak). The MODE icons do NOT repeat the selected kind (the V51 toggles previewed it; the follow-up: "not a repetition of the selected shape but the Shape tool's icon"), so they are kind-INDEPENDENT and the atlas key is pixels-per-point ALONE again (a kind switch re-rasterizes nothing). Hovering a button shows the old words — "Fill" / "Outline" — and the third radio names both: "Fill + Outline" (`tool_icons::shape_icon_label`). The PRIMARY well paints the outline, the SECONDARY the fill — in Fill + Outline BOTH wells paint (the fill goes first, the stroke covers it, `tools.rs::rasterize_shape`); drawing with the RIGHT mouse button uses the two wells INVERTED (owner request 2026-11-15: the colors are used the other way around and NO swap happens) — the former secondary paints the outline and the former primary the fill for that one gesture, while the Palette wells stay exactly as they are. Left-button drawing and the Line/Text right-button behavior (which merely USES the other well) are unchanged. Holding `Shift` during a Shape drag constrains it to a PROPORTIONAL shape — a square for the Rectangle, a circle for the Ellipse (Paint.NET-style, owner request 2026-11-16): the drag's start point is the anchor corner and the free corner is pulled, LIVE (evaluated every frame, so pressing/releasing Shift mid-drag snaps/releases instantly), onto the square whose side is the dominant axis delta — the larger of |dx|, |dy| — with each axis keeping its drag direction, so the shape always grows toward the pointer; a strictly one-sided drag (one delta zero) still yields a square — the zero axis extends by the full side in the fixed down/right direction (the constraint lives in the pure `app/preview.rs::proportional_current`). The Line tool is NOT affected: Shift during a Line drag does nothing (its only Shift use is the §3.9 horizontal pan). The Shape panel's THIRD row (owner request 2026-11-20, after another group gap) is a second THREE-WAY RADIO — the outline PLACEMENT over `app/tools.rs::ShapeOutline`: OUTSIDE (the outline lies fully beyond the two mouse points — its inner edge is the shape's boundary, the footprint grows by the stroke width), CENTERED (the outline straddles the boundary half in half out — exactly how every earlier version drew, the default) and INSIDE (the outline lies fully within the two points — its outer edge is the boundary, the footprint stays exactly the drag; a shape thinner than the stroke keeps a clamped non-degenerate path and the stroke simply covers it). The placement rides the gesture like the colors do (a mid-drag switch cannot change what the release commits), the on-canvas preview matches the commit for every mode (the rectangle strokes with egui's Outside/Middle/Inside stroke kind; the ellipse samples radii shifted by the same half stroke width), the Fill-only paint keeps the radio clickable (the choice is remembered for the next outlined shape), and the radio's three icons always draw a SQUARE's corner — whatever kind is selected — as the gray fill quadrant (where the shape is), the click dot (a white core with the ink ring at the corner) and two ink segments — horizontal and vertical — along the outline's lines in the mode's position (`app/tool_icons/draw.rs::draw_outline_mode`; the owner's 2026-11-21 pass: the segments are ~2.5× heavier — 6.5 pt — and each segment's FAR end runs past the icon's edge, cropped by the bitmap, so the segment reads as the outline line continuing beyond the corner window; the click dot is untouched). While the diameter-circle feature is under test (owner request 2026-11-21), the panel shows a FOURTH group — the plain `Diameter circle (Shift)` checkbox — for the ELLIPSE kind only (with the Rectangle kind selected the row does not exist at all — the no-dead-controls rule the Size slider follows): when it is on (the startup state), a Shift drag of the Ellipse kind does NOT pull the free corner onto the proportional circle — the press and release points lie ON the circle, the segment between them is its DIAMETER, and the center is that segment's midpoint (the pure `app/preview.rs::diameter_rect` computes the bounding square both the overlay preview and the commit rasterize; the flag rides the gesture refreshed live, so a mid-drag Shift or checkbox flip changes the geometry on the next frame). While the gesture is live the overlay also draws WHAT IS MEASURED on top of the shape — a thin dashed chord between the two drag points and a small white dot with a dark ring at the segment's midpoint (the circle's center; the pure `app/preview.rs::diameter_guides`) — and the guides die with the gesture (the commit rasterizes just the ellipse). The rectangle's Shift rule and the plain Shift-less ellipse drag are untouched; the checkbox exists for the testing period and goes away with the feature's verdict.
- The Tools window must NOT show the currently selected Primary/Secondary colors. Color previews and color selection live only in the Palette window.

### 3.3 "Palette" window
Floating `egui::Window` titled "Palette", open by default, auto-sized (`Window::auto_sized`: the window hugs its content and the user cannot resize it). On its FIRST open its bottom-left corner sits 0.5rem (8 pt) from the main window's left and bottom edges: `Window::pivot(Align2::LEFT_BOTTOM)` + `default_pos(ctx.content_rect().left_bottom() + vec2(0.5 * REM, -0.5 * REM))`, `REM = 16 pt` (see §3.2). `default_pos` is consumed only while the window has no stored area position — afterwards the user's placement (§3.11) always wins. No width-filling widgets are allowed inside: a plain `ui.separator()` fills all available width, and in an auto-sized window that width feeds back into the window size until the window spans the whole screen. The divider is pinned to the swatch-grid width: `ui.add_sized([GRID_WIDTH, 6.0], egui::Separator::default())`, where `GRID_WIDTH = COLS as f32 * TILE` comes from `palette.rs`.

Layout, top to bottom:

1. **Primary/Secondary color wells** (32×32) with the "Swap" button to their right. No text captions — the wells are visually self-explanatory. The button has NO hotkey and its label names none (owner request 2026-11-15: the former "Swap (X)" implied a key §3.9 deliberately does not list — §3.9 stays exhaustive). Clicking a well opens the built-in egui color picker for THAT well's color (the former "Custom…" button, now one per color). The well is drawn manually (filled rect, corner radius 2, 1 px `from_gray(40)` inside stroke) and wired like egui's own color button: `Popup::menu(&response)` + `color_picker::color_picker_hsva_2d(…, Alpha::OnlyBlend)`, writing the value back only when a change is reported. The picker edits the ALPHA too (owner request 2026-11-19: `Alpha::OnlyBlend` instead of the former `Alpha::Opaque` — egui's alpha slider and the A DragValue appear, and egui stops forcing the stored alpha to 1.0, which used to silently erase an Eyedropper-picked translucent pixel on the first popup open); the drawing pipeline composites alpha end-to-end, so a translucent well paints translucently. Under the picker sits a hex field (owner request 2026-11-19: "hex is needed too often") parsing the SAME junk-tolerant syntax as the `--primary`/`--secondary` launch flags (§3.12): every non-hex-digit character is STRIPPED before parsing (an optional `0x` prefix dropped first), so `##FF7F00`, `ff 7f 00` and `0xFF7F00` all parse (owner request 2026-11-19: keep only what means color, delete the rest brazenly), and the remaining DIGIT COUNT picks the form: 3 = `RGB` (each digit doubled), 4 = `RGBA` (each doubled), 5 = `RGBAA` (the shorthand RGB + a full alpha byte), 6 = `RRGGBB`, 7 = `RRGGBBA` (the full RGB + a doubled alpha digit), 8 = `RRGGBBAA` — the 5- and 7-digit forms carry different RGB digit counts (3 vs 6) BY DESIGN, the owner calls the asymmetry deliberate. An alpha-carrying entry (4/5/7/8 digits) SETS the alpha; a short entry (3/6) KEEPS the alpha the well had when this edit session started (a per-well seed alpha re-snapshotted together with the text on popup open / outside changes — a live-typed longer entry passes through alpha-carrying prefixes, and the seed keeps such a prefix from leaking its alpha into the final color); the field always displays `#RRGGBBAA` and re-formats to it when the edit ends (Enter/click-elsewhere) or when the color changed outside the field (fresh popup, sliders). Do not write a custom HSV picker — the hex field is an input row under egui's picker, not a picker.
2. **The divider** (pinned width, see above).
3. **The preset grid** — a seamless 17×2 grid of 34 colors: tile gap 0 (both axes), tiles 20×20, painted with `rect_filled` only, **no outline stroke**. The grid is NOT an `egui::Grid`: `Grid` enforces a minimum column width (`interact_size.x`, 40 pt by default) and therefore leaves gaps between the 20 pt tiles. Instead, one exact-size block is allocated (`ui.allocate_exact_size(vec2(GRID_WIDTH, ROWS as f32 * TILE), Sense::click())`); tiles are painted at exact `(col * TILE, row * TILE)` offsets so neighboring tiles share edges (no seams), and clicks are resolved manually from `interact_pointer_pos()` — LMB sets Primary, RMB sets Secondary. Only the set of colors and their order are taken from the original Russet web palette (russetpaint.github.io) — nothing else is borrowed from it. The grid is fixed in `palette.rs`:

  | | | | | | | | | | | | | | | | | |
  |---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
  | `#000000` | `#404040` | `#6B6B6B` | `#FF0000` | `#FF6A00` | `#FFD800` | `#B6FF00` | `#4CFF00` | `#00FF21` | `#00FF90` | `#00FFFF` | `#0094FF` | `#0026FF` | `#4800FF` | `#B200FF` | `#FF00DC` | `#FF006E` |
  | `#FFFFFF` | `#C2C2C2` | `#949494` | `#7F0000` | `#7F3300` | `#7F6A00` | `#5B7F00` | `#267F00` | `#007F0E` | `#007F46` | `#007F7F` | `#004A7F` | `#00137F` | `#21007F` | `#57007F` | `#7F006E` | `#7F0037` |

- LMB click on a swatch — set Primary; RMB click — set Secondary.

### 3.4 Canvas: display, zoom, pan, coordinates

- The canvas is drawn in `egui::CentralPanel::no_frame()` (zero panel margin), so the dark gray `#404040` background reaches the window edges with no border.
- Under the image — a "checkerboard" (transparency): generate one 2×2 pixel texture once (colors `#EEEEEE` and `#CCCCCC` — the LIGHT cells slightly darker than the former `#FFFFFF` to soften the checker's contrast, owner request 2026-12-23; the DARK cells untouched) with `TextureOptions` and Repeat wrap mode, draw it with `painter().image(...)` using uv values proportional to the on-screen canvas size (tile ~16 screen pixels). If Repeat causes problems — the acceptable fallback is a solid `#999999` fill.
- On top of the checkerboard — the canvas texture: `painter().image(canvas_tex.id(), screen_rect, uv(0..1), Color32::WHITE)`, where the screen rect comes from the physical pixel grid: zoom is defined in PHYSICAL screen pixels (100% = 1 texel per physical pixel — "honest" Actual Size at any Windows display scaling); physical size = `canvas_size * zoom`, `min_physical = ((panel_center + pan) * pixels_per_point - physical_size / 2).round()`, and the logical rect fed to egui is `min_physical / pixels_per_point` with size `physical_size / pixels_per_point`.
- **Canvas texture sampling (mandatory).** Define TWO shared options consts and pick per current zoom for the creation and EVERY update of the canvas texture. At integer zoom ≥ 100% (100%, 200%, …, 800%) — `TextureOptions { magnification: TextureFilter::Nearest, minification: TextureFilter::Linear, wrap_mode: TextureWrapMode::ClampToEdge, mipmap_mode: Some(TextureFilter::Linear) }`: the rect is snapped to the physical pixel grid, so each texel covers an exact whole number of physical pixels and NEAREST is perfectly crisp (Paint.NET-style pixel grid for pencil work). At any other zoom (non-integer 112–281%, and everything < 100%) — `TextureOptions { magnification: TextureFilter::Linear, minification: TextureFilter::Linear, wrap_mode: TextureWrapMode::ClampToEdge, mipmap_mode: Some(TextureFilter::Linear) }`: smooth bilinear/trilinear sampling, no dropped rows/columns. When zoom crosses between a crisp and a smooth level, re-upload the texture once (a full `set` inside the zoom-change handler) so the new filter takes effect immediately. `mipmap_mode` is supported only by the `glow` renderer (§1); glow re-applies the sampler params on every upload, including `set_partial`, so switching options per zoom works. This does not apply to the checkerboard texture — keep its existing options.
- **Zoom percentage indicator.** In the **bottom-right corner** of the `CentralPanel`, draw a small, **low-contrast** label showing the current zoom percentage, e.g. `"100%"`. Use a muted gray (e.g. `Color32::from_gray(140)`) so it does not stand out against the `#404040` panel background. Use `painter().text(...)` (or a small overlay `Area` with a `Label`) — do **not** add a status-bar panel (out of scope, §6). Always visible.
- **Zoom is abrupt, not smooth.** Every zoom change (Ctrl+wheel, Ctrl+0, Fit to Window, menu) must jump instantly to the next discrete level, in the same frame. Do **not** use `ctx.animate_value_with_time`, `lerp`, or any other time-based interpolation for the zoom value. The canvas rect is recomputed with the new `zoom` in the same frame.
- **Zoom — `Ctrl` + mouse wheel**, always toward the cursor position, through discrete Paint.NET-style zoom levels. Plain wheel (no modifiers) does **not** zoom; `Shift` + wheel does **not** zoom. Zoom must be implemented as a dedicated step method (for example `next_zoom(current, direction)`) instead of an inline continuous multiplier:
  - zoom in: `candidate = round(current * 1.12)`;
  - zoom out: `candidate = round(current / 1.12)`;
  - if the nearest multiple of 100% is within 6% of the candidate, snap to that multiple;
  - clamp to 10%..=800%.
  Zooming in from 100% must produce exactly: 112, 125, 140, 157, 176, 200, 224, 251, 281, 300, ... (same behavior as Paint.NET). The anchor formula is mandatory:
  `p = ((cursor - rect.min) * pixels_per_point) / zoom;` (canvas texels under the cursor); after changing `zoom`: `rect.min' = cursor - p * zoom_new / pixels_per_point` (logical), then the drawn rect is snapped to whole physical pixels (anchor error ≤ 0.5 physical px).
- **Scroll without modifiers — vertical pan.** Plain mouse wheel adjusts `pan.y` by a FIXED 15 pt per wheel notch on EVERY platform (`WHEEL_NOTCH_PAN`; F12 variant B, owner pick 2026-11-16, INTERIM — not the final design). The raw `Event::MouseWheel` delta is first converted to NOTCHES per its `unit` (`app/camera.rs::wheel_notches`): native `Line` (Windows/X11 and Wayland discrete events — winit sends ±1 per notch) passes through; on the WEB backend `Line` counts LINES and is divided by the interim 3 lines/notch (Firefox emits `DOM_DELTA_LINE` with 3 lines per click and eframe passes the DOM delta as-is — the owner's overshoot report 2026-11-16: one Firefox click panned ~3× the Windows/Chrome notch); `Point` (eframe-web passes the DOM wheel pixels as-is — Chrome ≈ 100 px per notch — and winit-Wayland sends pixel deltas the same way) is divided by the interim 100 pt, `Page` is capped at 3 notches; fractional line/pixel deltas (touchpads, high-resolution wheels) stay proportional. The 15 pt folds in F11 (owner: "another 5× faster", calibrated on Windows where the pre-fix notch was ±3 pt = ±1 line × the old `SCROLL_PAN_SPEED` 3.0). The interim Line(web)/Point/Page constants are retuned from `--features diagnostics` wheel logs (one `[diagnostics]` line per event: unit, source, raw delta → notches → the applied pan step). History: the raw delta used to pan per EVENT UNIT (Windows ±3 pt vs Web ≈ ±300 pt per notch) — F12 born 2026-11-16, fixed the same day; the web-Line divisor added the same day after the owner's Firefox report. No horizontal change.
- **`Shift` + scroll — horizontal pan.** `Shift` + mouse wheel adjusts `pan.x` the same way: the same unit → notch conversion (both delta axes summed), the same fixed 15 pt per notch. No vertical change.
- **Console log on zoom change.** Centralize zoom updates in a single function and, on every change, emit:
  `log::info!("Zoom: {}%", (zoom * 100.0).round() as i32);`
  Native dev builds: run with `RUST_LOG=info` to see it (the default `env_logger` filter is `error`). Web: `WebLogger` is initialized at `Debug`, so it goes to the browser console without further config. Do not duplicate the log call.
- **Pan — mouse**: middle-button drag OR LMB drag while Space is held. Space-pan has priority: while Space is held, a stroke must not start. Space state — via `ctx.input(...).key_down(Key::Space)`. (The drag-delta application itself was restored 2026-11-25 — it was lost in the 2026-11-13 app.rs split; the detection had survived.)
- **Pan — multi-touch (owner request 2026-11-25, the F20 web slice)**: two or more fingers on the canvas pan the view — the content follows the fingers — by the average movement of ALL touch points (egui's `InputState::multi_touch().translation_delta`, `app/camera.rs::TouchGesture`): one finger keeps painting (the web backend's primary touch drives the pointer), and the moment a SECOND finger lands the gesture takes over: the touch session's tool marks are REVERTED right then (`input.rs::touch_takeover`, owner bug reports 2026-11-26, three passes — eframe-web emulates a primary pointer press on every touchstart, so the first finger of every zoom/pan attempt paints through the ordinary tool path before the gesture can engage; an attempt must leave no tool marks AND no history node; the trigger is the RAW Touch stream's 1→2 id transition — `camera.rs::TouchGestureFrame::second_finger`, `fold_touch_ids` of `i.raw.events` — never the gesture report, which may seed late or never; the third pass found the web pipeline's own shape: the browser's real `pointerdown` runs an app pass in its own handler BEFORE any touch exists, then the touchstart's emulated press follows — see `docs/agents/egui-quirks.md` for the full pipeline): the in-flight freehand stroke is DISCARDED (never committed — the second pass's commit-then-revert left an ordinary tree fork, the owner's "a new node is still created" report); every node the session created — including a Fill that fired on the first press pass — is REMOVED back to the ROLLING pre-tap baseline (`remove_last`, not undo: the tree returns to its exact pre-tap shape, no fork for a redo to resurface) — the head latched at every QUIET pass and every FRESH primary press with no touches down, always BEFORE the press's own dispatch (`App::touch_baseline`: layer + head + Tool Log length); the active layer's pixels restore from the baseline snapshot; the pending Line/Shape preview, the Text entry and the Select gesture are cancelled; the Tool Log rows the session pushed are truncated back. The removal only runs while the head still descends from the baseline (`LayerTree::head_descends_from` — a user undo mid-session moves the head to the baseline's parent, and the revert must not eat older nodes). The web tap's SECOND press (the touchstart's emulated one — and a second finger's own `pointerdown`) never re-fires a stateless click tool: a press observed while a touch is already down, after a BARE press was seen since the last quiet pass, is the tap's duplicate — its whole tool dispatch is suppressed (`TouchGestureFrame::press_duplicate`, `TouchGesture::bare_press_seen`; native winit's single-pass shape never trips it). FOURTH PASS (owner report 2026-11-26): the duplicate suppresses only the DISPATCH of a new action on its own pass — the freehand stroke the bare press pass started SURVIVES the duplicate pass (the duplicate used to fold into `panning`, whose gate resets an in-flight stroke: every tap's second pass killed the pencil/brush stroke one pass after it began, orphaning the already-painted press dot as a phantom mark no node ever recorded — the line never followed, the release committed nothing, and the dot only turned "real" when a LATER tool's node baked it in or vanished on undo+redo). The non-freehand tools keep the suppression unchanged (a stateless click tool would fire twice per tap otherwise); the takeover still discards the surviving stroke when a second finger lands. FIFTH PASS (owner report 2026-12-02: rect/lasso selection and the move drag never started on a phone): the SELECT tool now receives BOTH halves of the split — `panning` (the real Space/middle pan and the touch session: a pending region/move gesture is cancelled, exactly as before) and `dispatch_suppressed` (which only gates this pass's own NEW dispatch at the press routing — the Wand's instant flood, the Fill rule — and never cancels the in-flight gesture the bare press pass started one pass earlier; the handler used to receive `dispatch_suppressed` as its `panning` and answered the duplicate press with `cancel_select_gesture`, killing the region/move drag before it could track a single move). Nothing paints for the REST of the touch session — the session stays "panning" (poisoned from the second finger, gesture or no gesture) until the frame NO finger is down, so the leftover finger after the gesture cannot resume painting. Finger add/remove frames pan nothing by construction (egui zeroes the delta there). The egui path is platform-neutral, so the gesture works wherever the backend reports touches — web phones/tablets and native touchscreens alike. PINCH ZOOM (owner request 2026-11-26, amending the 2026-11-25 slice): the same two-plus-finger gesture also zooms — egui's `zoom_delta` (the ratio of the touches' average pairwise distance to the previous frame's) scales the zoom CONTINUOUSLY (not the discrete wheel steps), anchored at the gesture's center via the PREVIOUS frame's `center_pos` (`camera.rs::TouchGesture`: the anchor keeps the canvas point that was under the old midpoint fixed while scaling, then the translation delta carries it to the new one — the content follows the fingers exactly; the pan applies AFTER the anchored zoom for that math to hold). Rotation stays unhandled. On a phone this is the ONLY zoom lever (no Ctrl+wheel there); the fingers' add/remove frames carry zeroed deltas by egui's own re-baselining, so no debounce is needed. The zoom change re-uploads the canvas texture only when the crisp/smooth sampling family actually flips (crossing a whole-100% zoom) — a continuous pinch re-uploads once per crossing instead of once per frame. `TouchPan` was renamed `TouchGesture` with the zoom slice (the pan machine became the pan+zoom machine).
- **Pan — `W`/`A`/`S`/`D` (hold)**: a held key pans the viewport continuously at `KEY_PAN_SPEED` (= 600 pt/s, screen-space, owner-tuned), scaled by the frame time (`stable_dt.min(0.1)`, so a stalled frame cannot jump the canvas). The letter `egui::Key`s are PHYSICAL keys (egui-winit maps them from winit's `PhysicalKey`), so the bindings work on ANY keyboard layout — the Russian typewriter layout's W/A/S/D keys included — without per-layout handling. "Camera" convention, consistent with the wheel: W/S/A/D move the VIEWPORT up/down/left/right, i.e. the canvas content moves the opposite way on screen. W+A / S+D diagonals are normalized (no speed boost). Gated by `!ctx.egui_wants_keyboard_input()` like the other hotkeys; while a pan key is held, a stroke must not start (same priority rule as Space). A letter whose PRESS arrives under an accelerator (the Ctrl/⌘/Alt suppression rule of the file row above, owner bug report 2026-11-20) never pans for that physical press — the camera's combo latch (`app/camera.rs::PanKeyLatch`) keeps it pan-dead until the letter's own RELEASE, so Ctrl+S / Ctrl+Shift+S / Ctrl+A with Ctrl released FIRST leave no panning tail (owner bug report 2026-11-24: the owner asked for a ≥100 ms debounce; the whole-remaining-hold latch is strictly stronger — no point where the pan "escapes" after a fixed delay — and a fresh bare press pans instantly, so nothing is lost for deliberate panning). The latch scans the frame's RAW key events (`i.raw.events`), which nothing consumes — the hotkeys' `consume_key` clears the combo from `i.events` only (egui 0.37 `count_and_consume_key`) — and every `Event::Key` carries the modifier state of its own moment, so no cross-frame modifier tracking exists; the update runs before the keyboard gate so release events are never missed while a text field holds the focus.
- Zoom reset to 100%: Ctrl+0 and the "Zoom 100%" menu item; "Fit to Window" — `zoom = min(panel_w/canvas_w, panel_h/canvas_h)`, clamped to the same range.
- **Coordinate conversion (critical):** screen point → canvas point: `p_canvas = ((screen_pos - rect.min) * pixels_per_point) / zoom`; pixel: `(floor(p_canvas.x), floor(p_canvas.y))`; cast numbers explicitly to `i32`/`u32`; before indexing check `0 <= x < width` and `0 <= y < height`. Drawing outside canvas bounds is clipped, never panics.

### 3.5 Tools: pencil, brush, eraser

Common stroke lifecycle (for all tools):

1. `pointer press` (primary or secondary button) on the canvas → `history.push_snapshot()`; for pencil/brush choose color: LMB → `primary`, RMB → `secondary`; eraser erases with both buttons. Draw a touch point and start the stroke's smoothing window at that point (brush/eraser: the touch point marks its coverage in the gesture's wet layer — see the rasterization paragraph below; pencil: drawn directly, its pixel seeds the trail's dedupe).
2. `pointer drag` → collect EVERY coalesced `Event::PointerMoved` of the frame (egui carries the whole OS pointer stream of the frame; `latest_pos` alone keeps only the last one and turns fast strokes into long straight runs), convert each to canvas coordinates and feed the smoothing window (`tools::smooth::SmoothStroke`): the first fed point emits the straight filler `start → mid(start, p)`, every following point emits the quadratic piece `mid(prev2, prev1) → (control prev1) → mid(prev1, p)` — tangent-continuous (C1) at every joint, never overshooting (a quadratic stays inside its control triangle). A duplicate of the previous point emits nothing.
3. `pointer release` → the window's closing piece (`mid(prev1, p) → p`) rasterizes FIRST, then `is_stroking = false` and the gesture records its node (§3.6) — ONLY when the gesture WROTE at least one pixel of the active layer (the no-op gesture rule, owner request 2026-12-05: a stray press outside the canvas, or a stroke entirely outside the canvas or the selection, records no node and no Tool Log row).
4. The frame's pieces rasterize in ONE batch and return their UNION dirty rectangle (per piece the bbox of its `from`/`control`/`to` — the curve stays inside its control hull — expanded by `ceil(size/2) + 2` px, clipped to the canvas) — the texture is updated once per frame using it (§3.4/§5).
5. During a stroke the texture is updated per dirty region via `set_partial`; afterwards — `ctx.request_repaint()`.

Smoothed-piece rasterization — in `tools/smooth.rs` (`rasterize_smooth_pieces`). Brush and eraser: the frame's pieces form ONE continuous tiny-skia path (`PathBuilder::quad_to`, `Stroke` with width and round caps, AA) — the pieces join at their shared midpoints, so there are no per-segment cap seams; a perfectly horizontal or vertical piece chain has zero-height/width path bounds, which tiny-skia rejects — the final point is nudged by a subpixel epsilon (the same trick `rasterize_polyline` uses) — and the path paints into the GESTURE'S WET LAYER (`tools/wet.rs::StrokeWet`, owner bug fix 2026-11-23), not onto the layer directly: each frame's start cap overlapped the previous frame's end cap (and the press dot), and premultiplied source-over is not idempotent, so a translucent color stacked its alpha twice at every joint ("at the segment joints the circle becomes less transparent"). The wet layer accumulates the whole stroke's coverage in a canvas-sized full-alpha SCRATCH — source-over of an OPAQUE paint is a coverage union, the same mask one long single-path stroke would produce, frame batching included; the scratch is COVERAGE ONLY (its color channels are never read, so the eraser marks its footprint with the brush geometry instead of a destination-out paint — which would carve the stroke's own overlaps out of the scratch) — and recomposites each changed region from the gesture-start BASE snapshot, applying the stroke's alpha ONCE per pixel (paint: src-over at `alpha · coverage`; erase: the base fades by `1 − coverage`). The active layer therefore always shows the exact one-shot result — a joint pixel is indistinguishable from the stroke body whatever the frame batching — the recomposite is idempotent (it always restarts from the base), history/undo need no new machinery (the press snapshot and the release node see the same pixels as before), and the wet buffers live only for the gesture. The tool and the color FREEZE at stroke start (one gesture = one node = one tool: a hotkey switch mid-drag re-rasterizes nothing, and the release records the frozen tool). A selection confines the composite (`StrokeWet::composite_region` — the mask filters per pixel, masked-out pixels keep the base, the returned region is dirty ∩ mask tight bounds). The pencil keeps the direct path (below). Pencil: the same smoothed centerline rasterized as the classic hard 1-pixel trail by a **drifting pen** (`PencilTrail`, owner request 2026-11-20) — a gesture-level state carried across pieces AND frames. Quads are flattened into ~1 px steps (the step count is the ceil of the control-polygon length, a 4096 sanity cap); the pen walks toward each flattened sample in UNIT steps of the chord-dominant axis, its minor coordinate advancing proportionally and carried as an EXACT float — never rounded into the state — which is the same error accumulation one long Bresenham run performs, with NO per-run restarts. Each step plots the pen's rounded position (one pixel per integer grid crossing, 8-connected by construction). The carried fractional phase makes the drawn staircase IDENTICAL no matter how the pointer stream is batched into frames — the old code re-ran Bresenham between independently rounded ~1 px endpoints, which stacked double-covered columns and punched holes into every diagonal, with the pattern varying from computer to computer (the coalesced frame batching differs); the pixel trail now depends only on the smoothed geometry. The smoothed path of integer-rounded pointer events still wobbles locally past 45 degrees, so an isolated stacked pixel can appear — part of the path's honest staircase, kept rare (roughly ≤ 1 per 10 px of span; regression-tested). The release pins the trail on the raw release point (`pin` argument, wired by `app/input.rs::flush_stroke_close`), so the stroke ends exactly on its pixel like the classic run. Consecutive duplicate pixels are skipped (the dedupe lives in the trail) because premultiplied source-over is not idempotent — a translucent color must not double-blend at the subdivision/frame joints. A single click sets exactly one pixel. Do NOT rasterize the pencil through tiny-skia path stroking: its non-AA scanline filler crosses the 50% coverage threshold depending on the subpixel position, so some diagonal pixels come out 2 px thick (ragged 1px/2px lines).

| Tool | Width | LineCap | Antialias | Color | Note |
|---|---|---|---|---|---|
| Pencil | 1 | — | — (the drifting pen's 1 px trail along the flattened smoothed centerline, not a tiny-skia stroke) | primary/secondary | hard 1-pixel trail, like in Paint, following the SMOOTHED path: one pixel per dominant step at every angle, frame-batch independent, 8-connected |
| Brush | `size` | Round | on | primary/secondary | hard round brush, like "Brush" in Paint.NET; the gesture paints through the wet layer (`tools/wet.rs::StrokeWet`) — a translucent color never darkens at the joints |
| Eraser | `size` | Round | on | color ignored | erases to transparency; the wet composite applies the destination-out ONCE by the scratch's coverage (`StrokeWet::composite_region`) — a self-overlapping stroke does not over-erase at the AA-edge overlaps |

Coordinate limits: smoothed-piece points — `f32` in canvas space; clip to `0..width`, `0..height` on the rasterization side (clip the piece chain or rely on `tiny-skia` bounds checks — at the agent's discretion, but without panics and without going outside the `Pixmap`).

**Selection clipping (owner request 2026-11-21):** when a selection is active it confines EVERY canvas-changing tool to its region — the freehand tools of this section AND the Line/Curve drags, the Shape drags and the Text commit (the "changes on canvas" list; the Eyedropper only READS and Select only edits the selection itself). The gesture snapshots the selection's pixel mask ONCE at start (`app/selection.rs::App::selection_clip`; a freehand stroke keeps it in `App::stroke_clip`, a Line/Shape drag carries it in `PreviewState`, the Text builds it at commit time since the selection may change while the entry window stays open — and it cannot change mid-gesture anywhere else: the OPS buttons need the Select tool). The commit then transfers ONLY masked pixels: the pencil filters every plot against the mask (`mask.get`), the other thick strokes rasterize onto a transparent bbox SCRATCH with an integer translation (`tools.rs::paint_clipped` — `Transform::from_translate` keeps the AA coverage identical) and `selection.rs::stamp_masked` blends it src-over / `erase_masked_by` destination-outs by the scratch's alpha (the eraser MARKS its footprint on the scratch in normal blend — the scratch's alpha IS the erase strength, so AA edges fade like the direct path within one rounding step) — this is the Line/Shape commit path and the pencil's fallback; the BRUSH/ERASER gestures confine through the wet layer instead (`StrokeWet::composite_region` — the mask filters per pixel at composite time, masked-out pixels keep the base, so the one-shot joint result survives the clip), and the text rasterizer skips masked glyph pixels per pixel. Outside the selection the canvas stays byte-identical; the dirty rect shrinks to region ∩ mask tight bounds; with NO selection every path is the unchanged direct one. The clipped result equals the direct paint inside the selection (src-over associativity + the integer translation; the AA-edge rounding may differ by ±1 — pinned by `tools/tests/clip.rs`). The live VECTOR previews clip to the selection's CACHED tight bounds (`Painter::with_clip_rect` in `draw_preview_overlay`/`draw_text_preview` — pixel-exact for rect selections, the bounding rect for a lasso superset; the commit still clips to the mask exactly).

### 3.6 Undo / Redo — per-layer history trees (owner request 2026-11-13)

The history lives PER LAYER as a git-style tree of nodes (`layers.rs` owns the stack
and the canvas's own resize-only tree; `history_tree.rs` the DAG); the prototype's 20-snapshot stack is gone.

- Every completed drawing gesture that WROTE at least one pixel of the active layer is ONE
  node on the ACTIVE layer's tree: pencil/brush/eraser strokes and the Line/Curve/Shape/Text
  commits. A gesture that changes NOTHING records no node and no Tool Log row (owner
  request 2026-12-05, the no-op gesture rule — the Fill tool's zero-written-bbox guard of
  2026-11-23 generalized to every gesture): a stray press outside the canvas, a stroke or
  drag entirely outside the canvas, a stroke/drag/text entirely masked out by the
  selection, and a zero-offset Select move release (a plain click inside the selection —
  the lift stamps right back). The paint primitives report their writes honestly
  (`None` on a no-write rasterization: `draw_segment`'s pencil, `rasterize_smooth_pieces`'s
  pencil, `StrokeWet::composite_region`, `rasterize_text`'s out-of-bounds pixels) and the
  commits gate the node on them. A node carries the action kind,
  the stroke colors and a full PNG snapshot of the layer's canvas AFTER the action
  (lossless fast-compressed PNG in RAM, `layers::encode_snapshot`, image crate
  `CompressionType::Fast`; the roundtrip is bit-exact, so no rebuild exists yet —
  actions arrive later). Single-color gestures (the freehand tools, Line, Text, and a
  Shape with only one of the two checkboxes on) carry ONE color; a Shape commit that
  used BOTH the outline and the fill carries BOTH — outline in `color`, fill in
  `color2` (owner request 2026-11-16: the History Tree row's color chip shows both —
  split into outline|fill halves — for the tools that used two colors; the
  2026-11-13 one-color-per-node rule narrowed to the single-color tools).
- Each tree has a permanent **Start root** whose snapshot is the layer's initial canvas:
  undo past the first stroke lands on it, and clicking it restores the initial canvas.
- Undo (Ctrl+Z) / redo (Ctrl+Shift+Z, Ctrl+Y) / the Edit menu / the Mouse4-Mouse5
  buttons move the head one node on the ACTIVE layer's tree and restore the pixels from
  the target node's PNG (full texture update, `set`, not `set_partial`). Redo follows
  the "last left branch" rule: the child the last undo left, else the first-created
  child. No-ops (Start root, no children) never panic. **Since owner request
  2026-12-17 the subject follows the Layers window's selection: while the canvas-size
  pseudo-row holds it (the bullet below), the SAME undo/redo actions (hotkeys, Edit
  menu, side buttons — the MCP `undo`/`redo` tools stay layer-bound: they never click
  the row) step the CANVAS tree one resize node at a time instead** — the canvas size
  AND placement follow the head (the same follow-up a history jump applies: pending
  gestures drop, the selection clears, the display re-rasterizes) and NO layer's
  pixels or tree are ever touched; the Tool Log rows read "Undo"/"Redo" as before.
- LEFT-clicking a node's DOT in a History Tree window (the label is never a click
  target) jumps the head there and shows that node's canvas; drawing right after forks
  the tree git-style — the abandoned tail stays and stays reachable.
- **Row format (owner request 2026-11-21): every row prints ONLY the kind word — the
  node id is gone from every row** ("pencil 7" became "pencil"; the reading order is
  the id's context and the dot's hover carries the node). The PENCIL row draws the
  tool's ICON instead of the word — the same emblem the Tools button shows, from a
  SECOND, row-sized atlas (`app/tool_icons.rs::TREE_ICON_PT` = 16 pt, sized up from
  the first 12 pt the same day 2026-11-21 after the `--atlas-test` rings showed how
  much room the rows had left: the ROW grows to fit and the rows sit BACK-TO-BACK —
  `row_height = max(text line, TREE_ICON_PT + TREE_ICON_GAP)` in `tree_window.rs`
  (one height for every row so the rails' pitch stays uniform, ~17 pt at ppp 1),
  `paint.rs` cancels egui's inter-row spacing, and the vertical gap between two
  consecutive icons is EXACTLY 0.0625rem — the owner's follow-up the same day:
  "between two icons … 0.0625rem"; `tree_window.rs::TREE_ICON_GAP` = 1 pt),
  rasterized in the same `ensure` pass and key as the button icons — a native small
  raster, NOT a downscaled 24 pt texture. New tools join the icon rows one at a
  time — the set is PENCIL, BRUSH, ERASER (owner request 2026-11-21: "like pencil, let's have brush and eraser in the history tree too") plus, owner request
  2026-12-03, the FILL, LINE and TEXT rows drawing their TOOLS' emblems and the
  SHAPE rows drawing the DRAWN KIND's preview: a shape commit records its kind
  (`ActionKind::Shape(ShapeKind)` — the payload, like the Tool Log's
  "Rectangle"/"Ellipse" distinction), and the row draws the square or the circle
  preview the Shape panel's kind buttons show, rasterized at the row size into
  the tree atlas's two extra entries (`tool_icons.rs::TREE_SHAPE_ICONS`,
  `tree_shape_texture_id`); the word stays the fallback (`paint.rs::row_icon`,
  `RowIcon`). The 2026-12-06 pass does the same for the LINE rows (owner
  request: "добавить разные иконки на разные линии … чтобы в дереве истории
  было точно понятно какая именно линия использовалась"): a line commit
  records its drawn mode (`ActionKind::Line(LineMode)` — the payload, like
  the Tool Log's "Line"/"Curve"/"Bezier" distinction), and the row draws the
  Line panel's MODE-BUTTON mark — the unbent segment for Straight, the sharp
  zigzag for Curve, the smooth emblem for Bezier — rasterized at the row
  size into the tree atlas's three line entries (`tool_icons.rs::TREE_LINE_ICONS`,
  `tree_line_texture_id`, the SAME pictures the panel's mode buttons draw via
  `tree_line_preview`).
  The chip: icon rows pull it in to 6 pt after the emblem ("so there is a bit less space between the icon and the color" — `paint.rs::ICON_CHIP_GAP`, word rows keep
  the 10 pt label gap), and the ERASER row paints none at all — it erases, it does
  not paint ("for some reason the eraser has a color in the history tree — that must not be");
  the Start root and the resize rows stay chipless too (`paint.rs::row_swatch`).
  The crop row's summary (which already opens with its own kind word — "crop
  800×600→300×200 @(100,50)" — so no second one is prepended) is unchanged.
- No node-count limit at this stage (owner decision 2026-11-13): the PNG compression
  keeps memory small; eviction-by-memory arrives together with the action model.
- **Sizes (owner request 2026-12-16, the 2026-11-17 bottom-layer law REPEALED): the canvas size is STANDALONE document state — the size pseudo-layer's own life**; no layer owns it. Every layer (the bottom one included) keeps its own pixmap size AND its own PLANE POSITION (`Layer::pos` — the content-plane point its buffer's (0,0) sits at, normally (0,0)), and the composite draws each layer against the canvas rect at the layer's plane position (mixed sizes and placements are legal AND NORMAL). New layers are canvas-sized at (0,0); New/Open rebuild the stack with one layer at the document's initial size. The canvas's size AND placement live in its OWN history (the bullet below) — the current size is the head node's state, never a layer's.
- **The canvas's PERSONAL HISTORY (owner request 2026-12-16): the size pseudo-layer has its own tree in the history-DAG world, carrying ONLY resizes** — the canvas cannot be drawn on, so no other action kind ever lands there (a crop's canvas-side size change records as a resize too: the canvas IS its size). The tree reuses the layer DAG wholesale (same nodes, same windows, same jump machinery); its node snapshots are a constant 1×1 placeholder (the canvas's state IS its size and PLACEMENT, carried in each node's `ResizeInfo` `to` sizes, the node's `pos` — the canvas rect's plane top-left, the ANCHOR's resolved state — and in the Start root's initial size). **A node click in a canvas-subject History Tree window jumps the CANVAS SIZE AND PLACEMENT to that node and recalculates NO layer** (the size pseudo-layer lives its own life) — a mismatched layer fits lazily (the bullet below) when it is next drawn on. The jump drops pending gestures and clears the selection like a dialog resize; zoom and pan do not change. **Since owner request 2026-12-17 the canvas-size row is SELECTABLE (the bullet below), and the selection carries this personal history into the shared machinery: the MAIN History Tree window's subject flips to the canvas while the row holds it (back to the active layer's graph on any layer-row click; clones keep their own subject), and undo/redo step this tree while the row holds it (the undo bullet above). A closed main window is retargeted, not auto-opened — the same way a layer click retargets a closed window.**
- **The LAZY FIT — the draw gate of the size model (owner request 2026-12-16)**: when a layer that does not already cover the canvas rect (a different size OR an older placement — the canvas moved per the anchor since the last fit) is about to receive a drawing gesture (a freehand stroke's press, the Fill click, the Line/Shape/Text commits, Cut, Paste, a Select move's lift — every active-layer write path), it is fitted FIRST: the buffer is re-anchored ONTO the canvas rect (a crop/pad that keeps every destination pixel's color — the composite already clipped/padded it at the layer's plane position) — "so that visually nothing changes on the canvas" — but the fit IS a real change of the layer's buffer, so it records ONE `resize` node in THAT LAYER's tree (the node's `pos` carries the new placement), and the gesture's own node lands on top of it. Undoing the gesture then the fit brings the layer's native size and placement back. A Canvas-mode dialog resize touches no layer — the lazy fit is the layers' whole adaptation path.
- **Resize commits (owner request 2026-12-16, reworking the 2026-11-17 per-layer records; the 3×3 anchor RESTORED the same day by owner request — "сетка 3×3-якорей очень даже нужна при resize, это базовый функционал любого уважающего себя paint")**: the dialog's commit records ONE `resize` node in the CANVAS's own tree carrying the full choices (`ResizeInfo` — the mode (canvas/image), the before/after sizes, the Canvas mode's 3×3 anchor and the Image mode's resampling filter). **The Canvas mode's ANCHOR decides where the canvas rect sits over the content plane**: the content's point AT the anchor keeps its canvas position — the resolved placement rides the node's `pos` (the plane top-left the new rect covers), the LAYERS' PIXELS NEVER MOVE (the composite re-reads them against the moved rect; a Canvas-mode resize still touches no layer), and the same-day-restored grid's default is CENTER (the Paint.NET convention and the pre-rework default; the delta halves truncate toward zero). **Image mode additionally rescales every layer proportionally by the canvas factor** with the chosen filter (premultiplied-correct, the pinned `image` crate's `imageops`), ONE `resize` node per layer carrying the layer's own before/after sizes and the filter — the plane scales with the picture, so the origin and every layer's placement scale too (a fitted layer stays glued to the canvas rect). The History Tree row prints the summary ("canvas 800×600→1000×800 (BR)" / "image 800×600→1000×800 (bicubic)" — no node id since owner request 2026-11-21), the dot hover explains it, the MCP `get_history_tree` dumps the whole struct — jumping a layer back beyond the resize tells the user what that resize did to THIS layer. **Restoring an old node restores its NATIVE size AND placement — the canvas size is NEVER touched by a layer restore** (a layer just becomes smaller/larger and the composite clips/pads it at the layer's plane position; the former bottom-layer-owns-the-canvas rule died with the repeal).
- The owner's manual walkthrough scenarios of the resize × history coupling (chat,
  2026-11-17) have an automated counterpart: the OWNER-LOCKED whole-app scenario suite
  `app/scenarios` (headless real-`App` tests, one scenario = one continuous run). New
  scenarios land there on the owner's request only; the file is exempt from the size
  guards and must not be edited without the owner's explicit permission (AGENTS.md
  "Tests" rule 7). Every scenario carries an OWNER-CONFIRMATION marker (owner request
  2026-11-17, the ledger in the suite's header): the automated expectations stay the
  agent's coding of the chat walkthrough until the owner approves each scenario one by
  one — then the marker flips to CONFIRMED <date>; the live approvals queue is V30
  (DEBTS-verification.md).
- Open and New rebuild the layer stack (history restarts). A NEW document starts with
  TWO layers (owner request 2026-12-22): the bottom "Background" is filled WHITE — the
  §3.8 white New canvas, restored by the owner request 2026-11-13 after the layers
  rewrite had made everything transparent — and the top "Layer 1" is fully TRANSPARENT
  and ACTIVE, so the first stroke lands on its own layer while the canvas still reads
  white; every layer added later starts fully transparent; Open's initial layer IS the
  loaded picture. Save writes the COMPOSITE of all visible layers as one PNG/JPEG.
- The debug "-" button of the History Tree windows removes the head node (refused on
  the Start root); its children reattach to the grandparent and keep their snapshots.
- The read-only log window is a convenience view, unchanged in spirit; owner request 2026-11-13 renamed it from "History" to "Tool Log" (the View-menu checkbox too) and restyled it: the entry list is capped at 140 pt (half of the former 280 pt), entries render at 0.5rem = 8 pt with zero row spacing (each row is the 8 pt font's own line height — the closest egui gets to a 0.5rem line height), and the first-open position is bottom-center with the bottom edge FLUSH to the main window's bottom edge (gap 0; §3.11 keeps the dropped gap afterwards). The window STARTS HIDDEN on every platform since the owner request 2026-12-16 (the former smartphone-only compact rule of §3.11 made global): the fresh session opens without it, View ▸ Tool Log is the only lever that shows or hides it (the window's own ✕ button closes it the same way), and the ActionLog keeps recording every row underneath while the window is closed.
- **The Layers window (reworked 2026-12-11, owner request):** rows in display order (top layer
  first), ONE uniform row height for every layer regardless of the canvas aspect — each row
  shows a visibility eye, the layer's THUMBNAIL and the name, and the rows sit back-to-back.
  Each row's NAME column stacks TWO bands (owner request 2026-12-18): the name on top (the row's
  top half — the inline rename editor sits there too), and the layer's TRANSPARENCY SLIDER
  directly below the name — the slider is exactly the NAME FIELD's width, carries NO labels of
  its own (no value shown — `show_value(false)`, the Tolerance slider's convention; no caption,
  no min/max text) and a hover tooltip names it ("Layer opacity"). The slider edits the layer's
  OPACITY, 0..=100 inclusive — display state like visibility, NOT history: undo/redo restore
  pixels and never touch it, and no Tool Log row is pushed (a live slider would flood the log).
  The composite multiplies every premultiplied byte of the layer by opacity/100 (one integer
  rounding factor for all four channels — the premultiplied invariant survives) before
  src-over: 100 is the bit-exact identity, 0 contributes nothing, a change re-blends the whole
  composite (`refresh_composite`) and marks the document dirty — so the canvas view, Save and
  the MCP export all see it. The row's THUMBNAIL stays UNDIMMED (the miniature shows the
  layer's own pixels, not its composite contribution), and a slider click/drag never selects,
  renames or reorders the row (the eye's own-click rule — the slider wins the hit test).
  The thumbnail LETTERBOXES the layer's own pixmap into a fixed 4rem × 3rem box (64 × 48 pt,
  the §3.11 rem convention): it scales to touch one axis exactly and letterboxes along the
  other, so a wide picture gets empty space vertically and a tall one horizontally; a
  transparency CHECKER (the theme's extreme background ± one gray step, 4 pt squares)
  sits under the fitted CANVAS MINIATURE ONLY, and the letterbox margins keep the plain row
  background (owner request 2026-12-14: a box-wide checker read as canvas pixels on strongly
  non-square canvases — 200×600 / 600×200 showed squares where the canvas miniature isn't) —
  a fully transparent layer's miniature stays readable (the checker shows through it); the
  resample is a box-average in PREMULTIPLIED space (shrink) / center-nearest (grow), and the
  texture rebuilds only when the layer's (size, head node id) pair changes — node ids are
  document-wide unique and every pixel change goes through a tree node, so an equal key IS
  equal pixels (a reorder swaps the keys and rebuilds both rows' thumbnails). Left-click
  selects (every History Tree window follows), double-click renames in place (the editor
  takes focus when it appears). The per-row ×/▲/▼ are GONE: the toolbar sits at the window's
  BOTTOM — `+` (add a layer), `×` (delete the ACTIVE layer, the same confirm dialog), ▲/▼
  (move the ACTIVE layer one position; "up" = toward the top of the list = later in the
  composite). A LEFT-button drag on a row REORDERS the stack live (the rows follow the
  pointer; one "Layer moved" Tool Log row per drag, pushed at the drag's end; the dragged
  layer stays active). A right-click on a row opens a context menu at the pointer — the
  first cut of the actions over THAT row's layer: Rename, Show/Hide, Move to Top, Move to
  Bottom, Delete layer (the owner will grow the set later). The 2026-12-14 polish pass
  (owner request, amended 2026-12-15): the canvas miniature carries a THIN (1 pt) border
  with 0.25rem (4 pt) rounded corners in the theme's non-interactive stroke color, painted
  over the picture so the miniature reads as a bounded picture against the letterbox
  margins — and the content's square corner tips (the checker/picture pixels between the
  border's outer arc and the square corner) are CUT back to the arc by per-corner polygons
  painted in the ROW's own background color (`miniature_corner_cutters`; owner bug report:
  on the SELECTED row the checker's theme-contrasting tips read as stray specks — light
  squares in the light theme, near-black in the dark one), so the miniature reads as
  rounded in both themes; the border stroke covers the cutters' chord-vs-arc seam. The
  list SCROLLS: until the user resizes the window's height, the viewport shows FIVE AND A
  HALF rows by design (the cut-off sixth row hints the scroll) and never exceeds half the
  screen height; the viewport height is
  min(content, 5.5 rows, ½ screen) (`layers_list_max_height` + the ScrollArea's y
  auto-shrink), so a list that fits keeps its natural height — the window hugs its content
  every frame (no stretched-to-max empty space, no stuck-at-max after deletions). The
  window's HEIGHT is user-resizable (owner request 2026-12-15; egui 0.37's per-axis
  `resizable([false, true])` — the width stays fixed, see the width's history at
  `LAYERS_DEFAULT_WIDTH`): the builder brackets the drag with a min height and the same
  half-screen ceiling, and the user's FIRST height drag flips the list to FILL the window
  (`layers_scroll_max_height` lifts the cap, the y auto-shrink turns off) — from then on
  the user's size wins over the auto-hug (egui's window resize only persists while the
  content fills the offered rect; the flag is session-lifetime — a restart returns the
  auto-hug). A drag near the viewport's edges AUTOSCROLLS the list (owner request
  2026-12-15): the pointer within 24 pt of the viewport's top/bottom edge scrolls toward
  that edge at 240 pt/s (dt-scaled; the step is decided in the post-pass drag update and
  applied by the next frame's scroll — pushed through `Ui::scroll_with_delta` INSIDE the
  scroll's own closure, so the delta is consumed at that scroll's end and never leaks into
  another window's scroll area). While
  hovering a row (no drag) the cursor stays the DEFAULT arrow, while a drag session is
  live the POINTER hand (set after the pass so it wins the frame; owner request
  2026-12-15 — the grab/grabbing hands and the four-way move arrows are both out). During
  a drag a PAIR of INSERTION INDICATORS marks the boundaries — the hovered row's top edge
  (the boundary the dragged layer lands at) and the DRAGGED row's bottom edge, so the
  dragged layer sits visually clamped between its own two lines (owner request
  2026-12-15) — as 2 pt lines with
  end caps in the theme's SELECTION-STROKE color (the selection fill's contrast partner —
  a selection-colored line would merge into the selected row right above it), painted
  AFTER the layout pass through the viewport-clipped painter: they have NO height of their own and the rows never shift for them (no layout jitter). F2 (§3.9) starts the inline
  rename of the ACTIVE layer. The
  visibility eye stays the dot/ring pair (the open/closed-eye icon rework is F26 in
  DEBTS-functional.md). The canvas-size PSEUDO-ROW (owner request 2026-12-16, reworked
  the same day per the follow-up): the list's PINNED footer — one dedicated row for the
  canvas itself, placed AFTER THE SCROLL (not inside it: the row is always on screen,
  so a resize is one click away however long the list gets; it sits between the list's
  viewport and the bottom toolbar) — the canvas size has its own row and is not read
  through the bottom layer's row. The row is
  text-only: NO thumbnail, NO eye — one label "Canvas size: <width> × <height>" stating
  the LIVE canvas size (it reads the size model, so it follows every resize AND every
  canvas-history jump). It starts at the row's CONTENT column
  (`THUMB_LEFT_INSET` — the same x the rows' thumbnails start at, so the column reads
  aligned) and is CENTERED vertically; the row is about TWO THIRDS of a layer row tall
  (36 pt, `CANVAS_ROW_HEIGHT` — no thumbnail to house, but never cramped). The row is
  PINNED and inert toward the layer stack: it never moves (unmovable — its strip lies
  outside the drag's row mapping, so no reorder, no insertion line ever lands inside it),
  it never becomes the ACTIVE layer, and it CANNOT BE RENAMED
  (no Rename item in its menu, the double-click opens the resize dialog, F2 can never
  reach it because it is never the active layer — while the row holds the selection F2
  is a silent no-op). **Since owner request 2026-12-17 a single left-click SELECTS the
  row — it highlights like a layer row (the same selection fill; the selection is
  EXCLUSIVE: the active layer's row loses the PRIMARY fill while the row holds the
  selection, and any layer-row click hands the selection back), the MAIN History Tree window
  turns to the canvas's resize-only tree, and undo/redo step the CANVAS tree (the
  bullets above). The PAINT-ACTIVE layer is deliberately untouched: the row can never
  become one, so a drawing gesture keeps writing the layer that was active before the
  click, the toolbar keeps acting on it, and the MCP tools never see the selection.
  Same-day follow-up (owner request: the still-drawable state must stay visible): the
  paint-active layer's row does NOT go plain while the pseudo-row holds the selection —
  it reads a SECONDARY still-drawable fill, the theme's selection fill at HALF its
  alpha (`row_paint::drawable_row_fill`): a different color, secondary to the primary
  one, visible in both themes (the selection fills are opaque, so the halved one reads
  as a tinted strip against the plain window fill); the pseudo-row keeps the primary
  fill, so the two highlights never read as the same state.**
  A double-click and the context menu's
  "Resize Canvas…" item open the SAME "Resize Canvas" dialog the Canvas menu
  opens (§3.8 — the same prefill, the same defaults), and the menu's second item,
  "History Tree", spawns the canvas's PERSONAL History Tree window (the resize-only
  tree — see the canvas history bullet above): its dot clicks jump the canvas size and
  recalculate no layer. The size model lives entirely in `layers.rs` (`CanvasState`) —
  the pseudo-row is the list's display of it plus the resize and history entry points.
- **Layer duplication (owner request 2026-12-18):** the bottom toolbar's "Dup" button
  (right after `+`; a short WORD for now, no icon yet — the "Duplicate layer" tooltip
  names it) duplicates the ACTIVE layer: the copy lands directly ABOVE its original
  (one step later in the composite), takes the active slot, and carries the original's
  CURRENT state — the pixels, the plane position, the visibility and the opacity it had
  at the clone moment. The name is "<name> copy" (the sequential "Layer N" numbering
  stays for added layers) and ONE "Layer duplicated" Tool Log row is pushed; the
  composite re-blends and the document goes dirty. **The history is NOT cloned (the
  owner's rule): the copy's tree is ONE fresh Start root that BEGINS at the clone point
  — a deep copy of the original's HEAD-node snapshot (its own bytes, its own
  document-wide node id, the head's placement as the root's `pos`; the head's snapshot
  IS the buffer outside an in-flight gesture, so this is exactly the state the user
  sees). Clone and original keep PERSONAL nodes from then on — no `TreeNode` or
  snapshot is shared — so a future node-edit feature can change either side without
  the other ever moving: editing the duplicate's history leaves the original's tree
  untouched, and a later change to the original's clone-point node cannot reach the
  duplicate's Start root. Undo / redo / node jumps on one layer never touch the
  other's tree (`layers.rs::LayerStack::duplicate_layer`; `LayerTree::new_at` supplies
  the root's placement).**
- **Layer MERGE DOWN + the archive (owner request 2026-12-28, the first iterative
  cut of a big feature — "do what I described now, we will check it live and grow
  it step by step"):** the bottom toolbar's "Merge" button (a
  short word, no icon yet — the "Merge with the layer below" tooltip names it;
  disabled for the bottom layer) merges the ACTIVE layer into the layer BELOW it. The
  surviving LOWER layer: its buffer becomes the PAIR'S JOINT premultiplied contribution
  exactly as the composite renders the two (`layers/composite.rs::merged_pair` — the
  lower layer's pixels scaled by ITS opacity, then the upper layer's scaled by ITS
  opacity blended over with the composite's own region math; a HIDDEN layer contributes
  nothing, exactly like the composite skips it) over the UNION of the two buffers' PLANE
  rects (mixed sizes/placements are legal — nothing a layer held is lost; the merged
  layer's own size/placement, never the canvas's); its OPACITY resets to 100 (both
  opacities are baked into the pixels — displaying the merged layer at 100 reproduces
  the pair's joint contribution bit-exactly, src-over is associative so every layer
  above blends over the same bytes) and its VISIBILITY is `lower.visible ||
  upper.visible` (the merged slot shows exactly what the pair showed). The survivor's
  tree records ONE `merge` node (the `ActionKind::Merge` row prints the word "merge",
  NO color chip — the eraser/resize convention) carrying the post-merge snapshot AND
  placement — undo/redo walk it back pixel-wise through the ordinary snapshot restore.
  The upper layer is NOT deleted: it moves WHOLE (pixels, its own history tree, its
  name/display state) onto the LayerStack's ARCHIVE, and the survivor takes the active
  slot. ONE "Layers merged" Tool Log row; the composite re-blends, the document goes
  dirty. **The ARCHIVE lives in the SAME Layers window (owner requirement):** the
  second toolbar row's "Archive (N)" button flips the window to the archived-layers
  view (the archive view's "Back" flips it back — the same toggle) — the archived
  rows, NEWEST first, reuse the layer rows' geometry (the shared thumbnail painter over
  the archive's own cache, the same content column), a single left-click TOGGLES a
  row's membership in the MULTI-selection (no eye, no slider, no rename, no drag — the
  archive is a restorable storage, not a working list), and the archive toolbar
  carries the TWO action buttons the owner named: "Restore" (every SELECTED layer
  returns to the stack's TOP whole — pixels, plane position, name, visibility, opacity,
  its own tree; chronological order, so the newest archived ends topmost and takes the
  active slot; ONE "Layer restored" Tool Log row) and "Delete" (every SELECTED layer is
  deleted FOR GOOD, pixels and history, no confirm dialog at this cut; ONE "Archived
  layer deleted" row, the composite untouched). The selection clears on every flip,
  restore and delete; New/Open reset the archive view (the fresh document's archive is
  empty). The archive does not participate in the composite, undo/redo or the node-id
  stream while its entries sit there; it is session state (there is no project format —
  the entries die with the document). Restoring does not undo the merge: the survivor's
  `merge` node stays in its tree and its pixels keep the merged bytes, so a restored
  layer re-appears ON TOP of the merged result (the owner will grow the semantics in
  the next iterative round).

### 3.7 Files: New / Open / Save / Save As

- **New…** — dialog with Width/Height fields (default 800×600; min 1, max 4096; non-numeric input is impossible — `DragValue` or filtered `TextEdit`), OK/Cancel buttons. If `dirty` — confirmation first: "You have unsaved changes. Discard them and continue?" (OK/Cancel). The new canvas is the §3.6 two-layer startup document — the white "Background" below, the transparent ACTIVE "Layer 1" above — history is reset, `display_name = "Untitled"`, `current_path = None`. Every dialog button row — New, the unsaved-changes confirmation, Resize Canvas (§3.8), the Delete-layer confirmation, the Error popup, About's Close and the Text tool's Place/Cancel — follows the IBM Carbon / Apple HIG / Google Material convention (owner request 2026-11-13: "like every other app"; the Resize Canvas dialog was the owner's example): the row is right-aligned, the AFFIRMATIVE button is the RIGHTMOST one, the dismissive button sits to its left; Microsoft Windows's opposite order (primary leftmost) is deliberately not followed. Implemented as the shared `app/dialogs.rs::dialog_button_row`. Every MODAL dialog (New, unsaved-changes, Resize Canvas, Delete Layer, the Delete-bottom
Error, About) is built by the same module's `dialog_window` builder and arises CENTERED on the main window on EVERY open (owner request 2026-11-15: dialogs "appear centered on the main window", not at egui's cascade position slightly right/below of the floating windows): `pivot(CENTER_CENTER)` + `default_pos(content_rect().center())` place the dialog's center exactly, and every close path calls `forget_dialog_position`, which wipes the stored area state so the next open consumes `default_pos` again — a dialog the user dragged aside re-centers when reopened (the "dialog epoch" rule). While open the dialog stays draggable like any other window. Dialogs are NOT §3.11 windows: no edge anchoring, no resize repositioning. The dialog's height hugs its content — never egui's default 340×420 outer size (the bounded `dialog_button_row` keeps the measured content from inheriting the whole available rect).
- **Open…** — if `dirty`, confirmation as above. Native: `rfd::FileDialog::new().add_filter("Images", ["png", "jpg", "jpeg", "bmp", "webp"])` + `image::open`, BOTH on the file task's worker thread (the no-freeze rule below). Web: `rfd::AsyncFileDialog` (§3.10, milestone M8) + `image::load_from_memory`. Then: `to_rgba8` → `Pixmap::from_vec`; canvas size = file size; zoom 100%, pan (0,0), history reset, `display_name` = file name, on native `current_path = Some(path)`, `dirty = false`. WebP: both flavors open (the `webp` feature's decoder covers lossy and lossless; owner request 2026-12-28, F17's decision).
- **Closing the app (native — owner request 2026-12-28)** — the title bar's ✕, Alt+F4 and File ▸ Exit all ride the SAME unsaved-changes gate (one mechanism for every close path): eframe gives the app the ONE pass that saw the platform Close event to answer, and a `dirty` document answers with `ViewportCommand::CancelClose` (the close is cancelled — eframe quits only when that pass sent none) and parks `PendingAction::Close` in the same `pending_action` slot, so the "Unsaved Changes" dialog above asks, its question reading "You have unsaved changes. Discard them and close?" (New/Open keep theirs). OK (rightmost per this §'s convention) confirms: the dirty flag DROPS (the protection is consumed) and the dialog sends `ViewportCommand::Close` — the platform Close event it becomes reaches the gate the pass after, the now-clean document sends no `CancelClose`, and eframe quits (the loop stays closed; pinned by tests). Cancel keeps the app open exactly as it was. A clean document closes as before: no ask, no cancel. The gate is `App::gate_close_request`, run from `App::logic` — the eframe lane that runs BOTH on the visible pass and on the minimized/occluded logic-only pass — so a close requested while the window is hidden is cancelled too, and the ask renders when the window is visible again. A close click while ANOTHER gate dialog is open (New/Open pending) only cancels the close — the visible dialog keeps asking its own action (no swap behind the user's back). File ▸ Exit needs no special casing: its `ViewportCommand::Close` turns into the platform Close event a pass later (egui-winit pushes the event into the viewport info the next raw input carries), which the gate sees like any other close. Web never sees close requests (the browser owns the tab) — the code path compiles there but never fires.
- **Save (Ctrl+S) / Save As (Ctrl+Shift+S)** — BOTH open the in-app "Save Image" dialog (owner request 2026-11-19 — the OS save dialog is gone; the format choice lives IN the dialog, not in a filter list). The rows, top to bottom (the order and the grouping are owner request 2026-11-20): the composed-name preview "Saving as: name.ext" sits ABOVE the file name field (the result reads first); the file name field (prefilled from `display_name` without its image extension); — native only — the "Folder" row DIRECTLY under the file name (prefilled from the current path's folder; "Browse…" opens the native folder picker; the row is hidden on web — the browser owns the download location), so "what is it called" and "where does it go" read as one cluster; the format dropdown "PNG image" / "JPEG image" / "BMP image" / "WebP image" (a two-radio row until 2026-11-20; "BMP image" joined 2026-11-26, F17's decision — the `bmp` feature flag on the pinned crate, no new dependencies; "WebP image" joined 2026-12-28, F17's decision — the `webp` feature flag on the pinned crate, ONE pure-Rust crate in the graph; prefilled from the current path's extension, else the display name's, else PNG — and kept across opens); and after a visible vertical gap the per-format encoding GROUP — one semantic unit, separated from the rows above (and closed before the buttons) by distance: the "Lossless" checkbox row (owner request 2026-11-20 — THE guarantee, and deliberately a per-format DISPLAY, not a toggle: neither format can do otherwise, so a toggle would be a placebo. PNG locks it ON — "(always — PNG is lossless)"; JPEG locks it OFF — "(never — JPEG is always lossy)": the JPEG standard has a rarely-implemented lossless mode, but the pinned `image` encoder cannot write it and mainstream browsers cannot decode it, so JPEG carries no lossless promise; a format with a real lossless/lossy choice would make the row interactive) sits ABOVE the format's encoding knob — for PNG a "Compression" slider 0..=9 (owner request 2026-11-20; default 6, the encoder's balanced deflate level. The stops are the encoder's REAL, DISTINCT settings — `CompressionType::Level`: 0 stores the rows uncompressed, 1..=9 are the exact deflate effort levels — higher = a smaller file, a slower encode. The decoded pixels NEVER change: PNG is lossless at every level; the pinned encoder's pre-slider default, the fdeflate "Fast" effort, has no stop on this scale and lives on only in the MCP/path export), for JPEG the "Quality" slider 1..=100 (default 90 — the value the old hardcoded encoder used); BMP has NO knob — the format stores its rows uncompressed (F17's no-options note) — and WebP has NO knob either — the pinned encoder writes the LOSSLESS flavor only (a lossy save would need the C libwebp, wasm-hostile for the web build) — but owner request 2026-12-28: the knob ROW never hides. For these two formats the slot where the PNG/JPEG sliders sit renders a DISABLED, NUMBERLESS "Compression / Quality" row (the generic English label; the value display is hidden — no number applies, a fake one would lie), so each of their branches is the locked-ON Lossless row ("(always — BMP is lossless)" / "(always — the WebP save is lossless)"), the grayed knob row, and the one-line reason ("The file stores every pixel uncompressed — nothing to tune." / "The encoder writes the lossless flavor — a lossy save would need the C libwebp.") — and under EACH real knob a live meaning caption plus a fixed trade-off line (owner request 2026-11-20: the numbers must explain themselves — they were not obvious even to the owner): the PNG caption reads "<level> — stored raw / light packing / balanced packing / tight packing: …" (what THIS level does to the file — the size-vs-save-speed bucket) with the tail "The picture is identical at every level — the slider only trades file size against save speed."; the JPEG caption reads "<quality> — near-perfect picture / high quality / medium quality / low quality: …" (the size-vs-quality bucket of the current number) with the tail "Lower = a smaller file, but the picture loses more detail.". The composed name = the cleaned typed name + the CHOSEN format's extension (`save_dialog.rs::compose_file_name`): path separators and the Windows-forbidden characters are stripped, a typed extension matching the format survives (canonicalized — `.jpeg` → `.jpg`), a conflicting image extension is replaced, a non-image one stays part of the base; an empty name falls back to "Untitled". Save (the rightmost button per this §'s convention) writes `.png` — PNG RGBA, lossless at every Compression level — or `.jpg` — JPEG flattened onto white (§5.1) — or `.bmp` — BMP 32-bit RGBA (the BITMAPV4HEADER flavor, the ONE BMP form that carries alpha; lossless, uncompressed; viewers that predate the V4 header may render the alpha channel as fully opaque — the format's own quirk, recorded in F17) — or `.webp` — WebP RGBA LOSSLESS (the pinned encoder's lossless-only flavor; lossy WebP files still OPEN — the decoder covers both flavors). Native: the folder is the dialog's pick, else the document's own folder, else the folder picker opens right from the Save click — ASYNC per the no-freeze rule below: the dialog stays open and the save CONTINUES BY ITSELF once the pick answers with a folder (a cancelled pick keeps the dialog open, as before); on success `dirty = false`, `display_name` = the saved file name, `current_path` = the full path; a write error is the "Error" popup and the dialog STAYS OPEN. Web: Save encodes the bytes and hands them STRAIGHT to the browser (owner request 2026-11-20 — rfd's save-fallback window, the "click here to download your file" Ok/Cancel dialog, is gone from the flow): a Blob of the format's MIME type (`SaveFormat::mime_type`) over an object URL, one synthetic click on a detached `<a download>` anchor carrying the composed name, the URL revoked on a grace timer; there is nothing to cancel — the task resolves to the saved image or the "Error" popup, and the browser owns where the file lands (§3.10). The MCP `export_png` tool keeps the extension-decides path export (`file_io::save_image_to`, feature `mcp`).
- Any error — NOT a panic and NOT `unwrap`: popup titled "Error" with text (`error_popup`), work continues.
- **Window title**: format `{"*" if dirty}{display_name} - Russet` (example: `*Untitled - Russet`). Update when `dirty`/`display_name` change via `ctx.send_viewport_cmd(egui::ViewportCommand::Title(...))`; on web this changes the browser tab title.
- File dialogs NEVER run on the UI thread (owner request 2026-11-21, the F21 fix): the native Open pick (with its decode), the Save dialog's folder pick and the web Save download are ONE `file_io::FileTask` each — native spawns the blocking rfd call on a worker thread and the per-frame poll (`app/document.rs::poll_file_task`) consumes the result; the web task does the same over `spawn_local` + `AsyncFileDialog` (§3.10). The ONE slot doubles as the SINGLE-DIALOG GUARD: a chooser may spawn only while no task is in flight — a second request while one is open is rejected (the File ▸ Open item and the Save dialog's Browse… gray while it lasts). No task in flight = no machinery (one option check per frame).

### 3.8 "Resize Canvas" dialog

`egui::Window` "Resize Canvas" (centered, content-hugging — §3.7): the MODE SWITCH is
a pair of PADDED BUTTONS at the very top of the dialog (owner request 2026-12-23 — it
replaced the 2026-11-17 "Mode" radio row; the padding is wider than a plain button's,
`button_padding` 14×8 against the default 8×2), and each button rides egui's
`selected` semantics: the chosen mode paints the selection fill, so it reads at a
glance. "Canvas size" is the working mode; "Stretch image" — the Image-size
(stretching) mode — renders DISABLED: the owner never verified that mode works
(owner request 2026-12-23: he has not even checked whether it functions;
DEBTS-functional F30 — the debt pays by a hand verification pass, then dropping the
`enabled(false)`), so the Image mode's parameters below are unreachable from the UI
for now. Then the Width/Height fields (prefilled with the current canvas values,
min 1, max 4096), under them the CANVAS-RATIO row "Canvas: /4 /3 /2 x1 x2 x3 x4"
(owner request 2026-12-23): each button sets BOTH fields relative to the CURRENT
canvas size in plain Rust integer math — division truncates, by the owner's own
call ("round the way Rust's math wants"), no rounding policy on top — and the
result clamps into the canvas bounds (a division truncating to 0 lands on the 1-px
minimum, a multiplication past 4096 lands on the limit; each side scales
independently). The buttons only drive the fields: a same-frame two-field write
also keeps the Image-mode aspect lock out of the way (both fields count as
"changed", so they win as-is). The Image mode's parameters:

- **Canvas size** — since the 2026-12-16 size model this mode changes ONLY the canvas
  size and placement: the layers keep their own sizes and pixels, and the Paint.NET
  3×3 ANCHOR grid — restored the same day by owner request ("сетка 3×3-якорей очень
  даже нужна при resize, это базовый функционал любого уважающего себя paint") after
  the rework had dropped it — decides where the canvas rect sits over the content
  plane ("Anchor — the part that stays in place"; nine painted cells, the selected
  one a filled selection-color dot with a ring, default CENTER; a one-line note
  states it: "Layers keep their pixels; a mismatched layer fits lazily when drawn
  on."). The mismatched layers adapt through the §3.6 lazy fit — the visually
  neutral, node-carrying re-anchor onto the canvas rect fired by the next drawing
  gesture on each of them.
- **Image size** — the "scale the whole picture" mode (UI-disabled until F30
  verifies it): a "Maintain aspect ratio" checkbox (on by default; the ratio is the
  canvas's at dialog open and the field the user changed drives the other) and a
  resampling radio: "Nearest neighbor" (hard pixels), "Bilinear", "Bicubic" (the
  default, the Paint.NET default quality), "Lanczos3". Backed by the already-pinned
  `image` crate's `imageops` filters applied
  to the PREMULTIPLIED bytes (linear filtering commutes with premultiplication — the
  alpha stays correct). EVERY layer rescales proportionally by the canvas factor (one
  `resize` node per layer), the canvas resizes with them (its own node).

OK/Cancel per §3.7 (OK rightmost). OK with nothing to change is a silent no-op (no
nodes, not dirty): Canvas mode — the size already matches; Image mode — the size
matches AND every layer already sits at its scaled target. On OK
(`App::apply_resize`): ONE `resize` node in the CANVAS's own tree records the choices
(§3.6), Image mode rescales the layers, the display buffer rebuilds at the new size
with a full texture upload; zoom and pan do not change; pending gestures are dropped
and the selection clears (its bounds may have shifted off-canvas). The canvas size is
the size pseudo-layer's own state (the §3.6 model) — no layer defines it.

There is NO "Canvas Size Source" dialog anymore (the former base-choice after deleting
a bottom layer whose successor had a different size — owner request 2026-11-17): the
canvas size depends on no layer since the 2026-12-16 repeal, so deleting the bottom
layer is an ordinary removal — the successor keeps its own size, the canvas keeps its
own. (The dialog list in §3.7 lost the member accordingly.)

### 3.9 Hotkeys — ONLY this list

| Keys | Action |
|---|---|
| `P` / `B` / `E` | Pencil / Brush / Eraser |
| `I` / `L` / `U` / `T` | Eyedropper / Line / Shape / Text (owner request 2026-11-10, see §6 exception) |
| `V` | Select (owner request 2026-11-20, §3.13) |
| `F` | Fill — the flood fill (owner request 2026-11-23, §3.13) |
| `F2` | Rename the ACTIVE layer in place (owner request 2026-12-14, §3.6): the inline editor opens in the Layers window's row — the same editor the row's double-click starts, seeded from the layer's name — so the key means anything only while the Layers window is open; a live drag session or an editor already open keeps it out, and the `egui_wants_keyboard_input` gate holds (a focused text field keeps its own keyboard). While the canvas-size pseudo-row holds the Layers window's selection the key is a silent no-op (owner request 2026-12-17: the row cannot be renamed, and the still-active layer is not the highlighted one — an editor opening there would rename a row the user does not see selected). The key is consumed unconditionally (no other meaning anywhere — the redo-keys convention), so a closed window is a silent no-op |
| `Esc` | Deselect — drops the active selection from ANY tool (owner request 2026-11-23): the global guard skips the key while a pending gesture owns it (a Select region/move drag cancels via its own handler, a Line/Shape/Text preview cancels via the preview's, the Text entry window closes itself — and typing holds the keyboard behind the `egui_wants_keyboard_input` gate), so each local consumer still sees its Esc; a no-op with nothing selected. The Select tool's own Esc branch keeps its meaning — the global consume runs first, so no second "Deselected" lands in the Tool Log |
| `Ctrl+Z` | Undo — on the ACTIVE layer's tree, or on the CANVAS tree while the canvas-size pseudo-row holds the Layers window's selection (owner request 2026-12-17, §3.6) |
| `Ctrl+Y`, `Ctrl+Shift+Z` | Redo (both keys) — the same subject rule as Ctrl+Z |
| `Mouse4` / `Mouse5` | Undo / Redo — the mouse's SIDE buttons (winit `Back`/`Forward` → egui `PointerButton::Extra1`/`Extra2`; the browser back/forward mapping — Mouse4 "back" = Undo, Mouse5 "forward" = Redo). OPT-IN (owner request 2026-11-23; the choice PERSISTS since the same day's settings round — §3.14): the FIRST side press does NOT undo/redo — it opens the "Mouse Side Buttons" modal (the shared dialog helpers, centered); **Yes** settles the choice as "Use for Undo / Redo" and **No** as "Don't use" — BOTH persist through `App::save` (the §1 persistence policy) — and closing the modal with the ✕ button decides NOTHING — the next press asks again (only the two explicit buttons settle it). The dropdown in the Settings window (§3.14) can re-open the question at any time. The presses are consumed unconditionally and swallowed while the modal is open, while the answer is "Don't use", and during an active canvas gesture (a freehand stroke, a Line/Shape preview drag, a Select region/move drag, an open Text entry) — an undo/redo mid-gesture would corrupt the pending history node. An exhausted stack is a no-op (the redo-keys convention), the buttons work anywhere in the window (nothing in egui consumes the extra buttons), the dialog answer lands in the Tool Log ("Mouse side buttons: Undo/Redo on" / "off"; the Settings dropdown adds "ask every session"), and on web the browser may keep the side buttons for its own back/forward history navigation — not fought (the same stance as the web Ctrl combos) |
| `Ctrl+C`, `Ctrl+X`, `Ctrl+V` | Copy / Cut / Paste (the selection ops §3.13, owner request 2026-11-20) — the combos arrive as plain Key events: egui-winit's `clipboard_shortcuts` conversion is DISABLED (`NativeOptions::clipboard_shortcuts = false`, owner decision 2026-11-20 "I disagree with this library's developers" — with it ON, egui-winit intercepts the combos, turns them into dedicated `Event::Copy`/`Cut`/`Paste` and swallows the Key events). The Key event's `key` field is logical-or-physical (issue #3653), so the combos also match on non-Latin layouts. The DEDICATED events are consumed too as the WEB fallback (the browser synthesizes them from its own copy/cut/paste DOM events — the only channel there, not flag-controlled); a frame that already fired an op from a Key event does NOT repeat it for the dedicated twin (a web keydown AND a copy event can carry the same gesture — at most one op per frame). The `egui_wants_keyboard_input` guard keeps a focused text field (the Text tool window) its own OS-text copy/cut/paste semantics. A no-op when the selection or the clipboard is empty (never a fall-through; the redo-keys convention). Paste does NOT stamp (owner request 2026-12-22): the combo SEEDS the floating pending paste (§3.13) — the piece floats until the user places it. THE OS-CLIPBOARD BRIDGE (owner request 2026-12-23, the F18 OS-interop half): Copy/Cut write a random 16-character alphanumeric TOKEN into the system clipboard (through egui's `copy_text` — the app's pixels NEVER leave it) and remember it; Paste consults the system clipboard first — the remembered token → the in-app piece floats, a platform-decodable IMAGE → the image floats (an oversized one opens the "Paste Image" question, §3.13), anything else (foreign text, unreadable formats, empty) → "unclear": the in-app piece, and with the in-app clipboard empty too the combo stays a silent no-op. On web the OS bridge is a stub (the browser paste text still rides the dedicated events) — every web paste is the "unclear" fallback, the pre-bridge in-app behavior unchanged |
| `Delete` | Delete the selection (owner request 2026-12-21, §3.13) — the GLOBAL clipboard-less selection op: the selected pixels of the ACTIVE layer are erased exactly like a Cut (§3.13 — the same mask, the lazy-fit draw gate, the bounds-only texture sync) but NOTHING is saved anywhere — no extract runs, the in-app clipboard keeps whatever it held (an empty one stays empty). ONE `delete` history node records (the tree row prints "delete"); the selection STAYS after the delete (Paint.NET-style, the cut's rule); a no-op with an empty selection. A focused text field keeps its own delete-a-character semantics (the `egui_wants_keyboard_input` gate) |
| `Ctrl+A` | Select All (owner request 2026-11-24: "Ctrl+A needs to select everything on the current layer", §3.13) — the GLOBAL Select All: one Rect region covering the WHOLE canvas replaces the selection (every layer in russet is canvas-sized — a resize re-fits all of them — so the full rect IS "everything on the current layer": the copy/cut/move ops read the ACTIVE layer through the mask). The combo is consumed only when it runs (the undo-key convention — nothing else reads plain `A`, so an unconsumed press falls through to nothing) and STANDS DOWN while a canvas gesture is pending (the side-button guard `canvas_gesture_active`: replacing the selection a MoveDrag is carrying would corrupt its commit — the commit translates the selection it finds at release). The `egui_wants_keyboard_input` gate keeps a focused text field its own Ctrl+A select-all-text. The Edit menu carries the same action ("Select All (Ctrl+A)", always enabled — a canvas always exists to select). A fresh Select All REPLACES: an old subtract hole heals (§3.13). On web the browser may keep Ctrl+A for itself — not fought (the same stance as the other Ctrl combos) |
| `Ctrl+N`, `Ctrl+O`, `Ctrl+S`, `Ctrl+Shift+S` | New / Open / Save / Save As. An accelerator modifier (Ctrl/⌘/Alt) SUPPRESSES the W/A/S/D pan (owner bug report 2026-11-20: Ctrl+S also panned on S — the pan reads the pressed state and the save's consume_key does not lift the key back up); Shift alone stays allowed. The suppression carries a LATCH since owner bug report 2026-11-24 (the owner asked for a ≥100 ms debounce so the combo's tail cannot move the view): a letter PRESSED while the accelerator was held stays pan-dead until the letter's own release, even if the modifier lifts FIRST — Ctrl+S with Ctrl released first used to pan down on the tail of the still-held S; the whole-remaining-hold latch covers it strictly (§3.4, `app/camera.rs::PanKeyLatch`), a fresh bare press pans instantly. The same latch covers Ctrl+A on the pan-left A |
| `Ctrl+0` | Zoom 100% |
| `[` / `]` | Brush/Eraser size −1 / +1 (clamped 1..=100) |
| `Space` (hold) + LMB drag | pan |
| `W`/`A`/`S`/`D` (hold) | continuous pan (PHYSICAL keys — layout-independent, §3.4). A letter whose press arrives under an accelerator (Ctrl/⌘/Alt) does not pan for that physical press — the combo latch keeps it pan-dead until its release, even when the modifier lifts first (owner bug report 2026-11-24, §3.4); a bare re-press pans |
| `Ctrl` + mouse wheel | zoom toward cursor through the §3.4 zoom-step method (abrupt, no smoothing) |
| mouse wheel (no modifiers) | vertical pan |
| `Shift` + mouse wheel | horizontal pan |
| `Shift` (hold) during a Shape (U) drag | proportional shape — square/circle, Paint.NET-style (§3.2; owner request 2026-11-16). Not a consumed hotkey: read live as `i.modifiers.shift` in the preview gesture, so it also works mid-drag. Under test (owner request 2026-11-21): with the Ellipse kind and the panel's `Diameter circle (Shift)` checkbox ON, the Shift drag instead draws the circle THROUGH the two drag points — the segment between them is its diameter, its center the segment's midpoint (§3.2); the rectangle keeps the proportional rule |

Implementation: via `ctx.input_mut(|i| i.consume_key(...))` and modifiers; **must** be gated by `!ctx.wants_keyboard_input()` — hotkeys must not fire while focus is in dialog input fields. Do not add other hotkeys. egui matches modifiers logically (extra Shift/Alt are ignored), so test the most specific shortcut first: `Ctrl+Shift+Z` (redo) before `Ctrl+Z` (undo); the redo keys are consumed even when the redo stack is empty, so an exhausted stack is a no-op and never falls through to undo. On web the browser may keep some Ctrl combinations for itself — do not fight it; menu items must always work.

### 3.10 Web build (WASM) — specifics

- Built via **trunk** (§8), page — `web/index.html` (§2.2, config in `Trunk.toml`), canvas `#russet_canvas`.
- **WebGL pre-flight gate (owner request 2026-12-16)**: the wasm entry (`main.rs`) probes WebGL on a
  DETACHED canvas (`createElement("canvas")` + `get_context("webgl2")`/`get_context("webgl")`,
  eframe's default `BestFirst` order) BEFORE `WebRunner::start`. Without ANY WebGL context the app
  does not start at all: the page's `loading_text` gets the soft explainer
  (`WEBGL_UNAVAILABLE_MESSAGE` — the app can't run without WebGL, most likely it is disabled in the
  browser settings, enable + reload) and startup stops cleanly — no "crashed" wording, no panic,
  because the failure is user-fixable, not an app bug. A `WebRunner::start` error that still
  mentions WebGL (rare: GPU blocklist, immediate context loss — the probe passed) gets the SAME
  explainer with no panic; every OTHER start failure keeps the pre-2026-12-16 crash note
  (`START_FAILURE_MESSAGE`) plus the panic, so genuine bugs keep their console details. The
  classifier (`start_failure_is_missing_webgl`) is a case-insensitive "webgl" substring of the
  error's Debug text; the pure helpers are pinned by `src/tests.rs`. The `#loading_text` CSS
  (`web/index.html`) wraps long messages (`max-width`, centered) — the explainer is multi-line.
- **File dialogs — `rfd::AsyncFileDialog` only**: synchronous `rfd::FileDialog` panics under wasm and is forbidden on web.
  - Open: `AsyncFileDialog::new().add_filter("Images", ["png","jpg","jpeg","bmp"]).pick_file().await` → `file.read().await` (bytes) → `image::load_from_memory`.
  - Save: the "Save Image" dialog (§3.7 — the folder row is hidden) collects name/format/quality; `AsyncFileDialog::new().set_file_name(&composed_name).save_file().await` → encode by the chosen format → `handle.write(bytes).await` — the browser downloads the file. `current_path` is not used on web.
- The async result lands in the shared `file_io::FileTask` slot (§3.7's no-freeze rule — the SAME slot the native worker-thread tasks resolve through), `ctx.request_repaint()` is called after completion; the App retrieves the result on the next frame. Use `spawn_local` from `wasm_bindgen_futures`.
- Platform cfg branches are allowed only in `file_io.rs`, at call sites in `app.rs`, and in
  `app/document.rs` (the New/Open/Save glue, split off `app.rs` 2026-11-13); the rest of the code
  knows nothing about the platform.
- Exit is not shown in the menu on web; do NOT add beforeunload protection against closing the tab (§6).

### 3.11 Floating-window placement: drop-time edge anchoring and resize repositioning

Applies to all FOUR floating windows — "Tools", "Palette", "Tool Log" and "Layers" (owner request 2026-11-11 extended it from Tools/Palette to the Tool Log/Layers pair; their content is unchanged). The Tool Log window is user-resizable — §3.11 governs only its position, never its size. No collapsing and no resize-handle changes: plain egui windows as before. Window drop shadows are DISABLED app-wide (every `egui::Window`, both themes; `visuals.window_shadow = Shadow::NONE` in `App::new`) by the owner request 2026-11-11 — this was a §6 item before; menu/popup shadows are deliberately untouched. All distances are in logical points; **2rem = 32 pt** (egui 0.37 has no rem API; 2 × the 16 pt default body text size).

**Edge magnetism — the window is fixed where the user drops it.** While a window is dragged by its title bar it follows the pointer freely: the magnet **never moves a window during the drag** and never pulls it flush to an edge — a gap of 0 happens only when the user drops the window flush. When the drag ends, each axis whose edge was dropped **closer than 2rem** to the corresponding edge of `ctx.content_rect()` becomes **anchored** to that edge at the dropped gap — the window stays exactly where the user placed it, and only this anchor state is remembered. **Tie rule:** if BOTH edges of one axis are simultaneously within 2rem of their respective edges (the window is nearly as wide/tall as the main window), the axis anchors to the **left** edge on x and the **bottom** edge on y. Dropping the window outside all 2rem zones clears every anchor.

**Repositioning on main-window resize — never snaps.** When the main window is resized (`ctx.content_rect()` changed between frames) — and never while a drag is in progress — each floating window is repositioned per axis: an **anchored** axis slides with its edge, **keeping the dropped gap** (clamped into the new range so the window never overflows it); a **free** axis keeps its relative placement via the **gap-ratio formula**. Per axis, with `old`/`new` = previous/new content-rect span and `win` = window span:

```text
min_gap  = max(0, win.min - old.min);  max_gap = max(0, old.max - win.max)
ratio    = min_gap / (min_gap + max_gap)        // 0 = flush left/top, 1 = flush right/bottom, 0.5 = centered
free_new = max(0, (new.max - new.min) - (win.max - win.min))
pos      = clamp(new.min + ratio * free_new, new.min, new.min + free_new)
```

so a top-left window stays top-left, a centered one stays centered, a bottom-right one stays bottom-right. Resizes never set, clear or change anchors and never pull a free window flush: shrinking the main window must not snap windows at 2rem — anchoring is a decision the user makes only by dropping the window.

**First-open positions.** The windows open at fixed first-open gaps (all DROPPED gaps — anchored from the very first frame, owner bug fix 2026-11-17): Tools 0.5rem from the left edge (§3.2's 40/60 vertical ratio stays a free axis), Palette 0.5rem from the left and bottom edges (§3.3), Tool Log bottom edge FLUSH (§3.6), History Tree 0.5rem right and below the menu bar, and Layers 0.5rem from the RIGHT edge with a zoom-label-derived LIFT above the bottom edge (owner request 2026-12-16, amending the static 0.5rem + 1.75rem lift of 2026-11-10): the gap between the window's bottom edge and the zoom % label's TOP edge equals the label's own inset from the panel's bottom edge (`ZOOM_LABEL_INSET_BOTTOM`, 6 pt) — the label keeps the same breathing room above (to the window) as below (to the screen edge). The lift is measured from the label's ACTUAL painted galley rect (`App::zoom_label_rect`; the canvas paints before the windows, so the same-frame rect is in — `placement::layers_first_open_lift`), which keeps the relation true through any font change; the former static 1.75rem survives only as the fallback for a frame without a painted label. With the default fonts the first-open bottom gap lands at 28 pt (the former static value was 36 pt).

**Implementation notes.** Per-window `WindowPlacement` (fields in `App`) stores the last shown rect, whether the window is being dragged, and the `WindowAnchor` fixed when the last drag ended (`window_anchor`); `place_floating_window` (in `app/placement.rs`, together with all §3.11 math and its unit tests) runs right after each `Window::show`; the title-bar drag response is read as `area_id.with("__title_click")` (the id `window.rs` uses internally); a reposition is persisted into the next frame by rewriting the window's `AreaState` (`set_left_top_pos` + `areas_mut().set_state`, layer `Order::Middle`) — `Window::current_pos` is discarded every frame in title-bar mode and cannot be used. Repositioning compares the previous frame's window rect and `content_rect`.

**Smartphone viewports (owner request 2026-11-25).** In the WEB build a content area narrower than `main.rs::SMARTPHONE_MAX_VIEWPORT_PT` (600 pt — phones ~320-430 pt, tablets 768+ pt, native never) counts as a smartphone and gets the compact rules — latched at STARTUP and frozen for the whole session (owner request 2026-11-26, amending the 2026-11-25 per-frame rules): the FIRST frame's verdict is stored once (`App::latch_smartphone_session`) and never re-evaluated, so a phone ROTATION (or a desktop browser window resized across the threshold mid-session) changes nothing — no window ever appears or disappears on its own. The rule: EVERY floating window's first-open edge gap is FLUSH 0 instead of 0.5rem — Tools/Palette hug their edges, Layers hugs the right AND bottom edge (the zoom-label lift folds to 0 too), the History Tree hugs the right edge and the menu bar. (The compact rules USED to also start the Tool Log window hidden on a phone — since the owner request 2026-12-16 that behavior is the GLOBAL default, §3.6's log bullet: the window starts hidden on every platform and the View ▸ Tool Log checkbox stays the user's lever; the latch no longer touches it.) A desktop browser window deliberately narrowed below 600 pt BEFORE the app loads gets the compact rules too. §3.11's own mechanics (drop-time anchoring, resize repositioning) are unchanged — the 0-gap first-open positions simply become the anchored "dropped gaps".

### 3.12 Launch arguments (native — owner request 2026-11-17)

The native binary parses argv BEFORE the window opens (`app/launch.rs`; both `--flag value` and `--flag=value` forms). `main.rs` owns the `--help` TEXT (printing is entry-point logic; the platform cfg lives there per AGENTS.md "Repo facts"): `--help` / `-h` prints the list to stdout and exits WITHOUT opening a window. Flags:

- `--primary <hex>` / `--secondary <hex>` — the color wells of the Palette window. The SAME junk-tolerant hex syntax as the Palette's hex field (§3.3): every non-hex-digit character is stripped (an optional `0x` prefix dropped first) and the remaining digit count picks the form — `RGB` (3, each digit doubled), `RGBA` (4, doubled), `RGBAA` (5: the shorthand RGB + a full alpha byte), `RRGGBB` (6), `RRGGBBA` (7: the full RGB + a doubled alpha digit), `RRGGBBAA` (8); a missing alpha defaults to 255. Fewer than 3 or more than 8 digits after the strip warns and keeps the default.
- `--tool <name>` — the tool active on the first frame: pencil, brush, eraser, select, eyedropper, line, shape, text (case-insensitive; `last_tool` is set to match, so the first frame never sees a phantom tool switch; `select` owner request 2026-11-20).
- `--canvas-size <WxH>` — the STARTUP canvas (e.g. `1024x768`; `X` and `×` separators work): the composite buffer, the two-layer startup document (the white Background + the active transparent "Layer 1", §3.6) AND the Resize-dialog prefill all follow it. Clamped to the same 1..=4096 per-side limits the dialogs enforce, clamps reported. The New dialog keeps its NEW_WIDTH/NEW_HEIGHT constants — the arguments set the STARTUP document, not the New-dialog defaults.
- `--atlas-test` (owner request 2026-11-21) — the icon-atlas DIAGNOSTIC: every atlas picture's outermost pixel ring is repainted with a STATIC black-and-white speckle before the textures upload (`tool_icons::paint_debug_border`, applied to all five icon sets AND the pipette cursor's source raster). Exactly ONE PHYSICAL pixel thick at any scale — the ring lives in the raster, so neither `pixels_per_point` nor the icon size can stretch it (a 16 pt History-Tree icon and a 24 pt button carry the same 1 px ring) — and animation-free (a per-pixel coordinate hash replays byte-identically on every rebuild). It paints OVER the emblem on purpose, so the empty margin between the picture's edge and the drawn emblem becomes measurable on screen (the owner's instrument for deciding what to do about the icons' inset: without the flag the pencil, for example, leaves a 4 px empty edge at the 24 pt button size and 2/1/1/2 px at the 16 pt tree size). No value; `--atlas-test=…` warns about the ignored value and still turns the flag on.
- `--mcp` is skipped silently here (the `mcp` feature scans argv itself in `app/mcp.rs`).

NOTHING panics and nothing aborts: an invalid value or an unrecognized argument prints a `russet: ...` warning to stderr and the built-in default stays (a release build on Windows has no console by `windows_subsystem` — the warnings live in the `cargo run` dev lane). The web build takes no arguments: `std::env::args_os` yields nothing on wasm — ONE code path for both targets. Tests: `app/launch/tests.rs` (pure parsing + the real headless `App` build path through `new_headless_with`).

### 3.13 Selection: regions, copy/cut/paste/move, crop (owner request 2026-11-20)

One "Select" tool (`V`, the hotkey row added to §3.9's list by the same request) in the Tools window's grid — it sat right after the paint trio from 2026-11-20; the owner's 2026-11-21 order pass swapped two pairs (the Eyedropper up beside the paint trio, the Text up beside the Select), so the Select now sits in row 3's left cell, between the Eyedropper and the Text (`tool_icons.rs::TOOLS`, the canonical array the grid fills row-major from, pinned by the `tool_icons/tests/order.rs` test). The selection ALSO confines every painting tool (owner request 2026-11-21): with a selection active, the freehand strokes, the Line/Curve drags, the Shape drags and the Text commit transfer only the mask's pixels — the mask snapshots at each gesture's start, the live previews clip to the selection's bounds; the full rule and the pixel mechanics live in §3.5 ("Selection clipping"). Its magnetized panel carries the MODE row — Rectangle / Lasso as icon buttons (the same marks the tool button draws: the DASHED outline says "this is a selection", the shape says WHICH kind) — and, after the Shape panels' 12-pt group step, the OPS row — Copy / Cut / Paste / Crop as icon buttons, grayed while their precondition is missing (no selection / no clipboard). While the Select tool is ALREADY active, the Tools button's LEFT click cycles the sub-mode FORWARD and the RIGHT click cycles it BACKWARD ("there will be more than 2 selection kinds later" — every consumer iterates `SelectMode::ALL`, a new kind lands in the array and every cycle and panel row picks it up); an inactive button's click just activates the tool. The mode row gained its THIRD kind (owner request 2026-11-23: "a magic-wand selection like Paint.NET's … the algorithm must stay simple") — the MAGIC WAND: a click on the canvas runs a flood fill from the clicked pixel over the ACTIVE LAYER's pixels and selects the reached set EXACTLY as a `Region::Wand` (the sorted, deduplicated pixel list — no polygon, the pixel semantics are exact integers); the algorithm is the shared `selection.rs::flood_pixels` — a 4-neighborhood breadth-first walk matching every pixel against the SEED's color within the per-channel tolerance converted from the panel's **Tolerance** slider (`tolerance_from_percent`: percent × 255 / 100 — owner request 2026-11-23: "in the glued panel … add a slider like Size that serves as the trigger threshold in % — I would pick not %, but % is far easier for people to understand" — the unit is % FOR PEOPLE, the startup value 13 % maps to 33 ≈ the former fixed const 32; ONE setting `ToolState::flood_tolerance_pct` drives BOTH flood tools), the reference being the seed, NOT the running neighbor (a gradient stops at the seed's band); the wand applies AT PRESS (no drag), and the Shift/Alt modifiers still choose add/subtract, while a press inside the selection re-wands (the move gesture stays a Rect/Lasso affordance). The wand region rides the whole selection machinery for free — the ants derive from its mask, translate/clip/ops work on the pixel set, an empty flood (an off-canvas click) deselects like a plain lasso click. `--tool select` parses (§3.12).

One "Fill" tool (`F`, owner request 2026-11-23: "the fill can be made with the same method as the magic wand's selection — the methods are very similar") — the Tools window's LAST button on purpose ("make the fill icon the very last one so the tool order in the Tools window is not disturbed"; the grid iterates `tool_icons.rs::TOOLS`, pinned by `tool_icons/tests/order.rs`): a click floods the clicked color band on the ACTIVE LAYER through the SAME `flood_pixels` core the wand uses and paints the reached pixels with the frozen color — the primary well (LMB) or the secondary (RMB), the strokes' well policy — src-over per pixel (an opaque fill replaces, a translucent one composites); an active selection confines the fill: with at least one pixel selected a click OUTSIDE the selection floods nothing (no pixels, no node — the click is gated before the flood starts), and inside it the masked-out pixels are skipped (the stroke-clip snapshot convention, §3.5's "Selection clipping"); one click = one `ActionKind::Fill` history node with the post-fill snapshot — unless NOT A SINGLE flooded pixel was written (a flood entirely outside the selection — easy to hit after a cut, because the transparent hole displays white like the background): then nothing changes and NO node is recorded (owner bug report 2026-11-23: the all-masked click used to overflow the written-bbox arithmetic and kill the app in debug builds) ("fill" tree row with the fill's color chip). The icon is a metal pail with a dark rim, a liquid band and a falling drop — the blue is the pipette's liquid, so the two color-moving tools rhyme. The panel carries ONE knob: the same **Tolerance** slider (the Size block's look — a label row, then a 0..=100 slider plus a number box with a `%` suffix), shown in the Select panel while the WAND mode is active and in the Fill panel always; 0 % floods only the exact clicked color, 100 % pours over every pixel on the layer (paid debt F22). `--tool fill` parses (§3.12).

- **Select All** (owner request 2026-11-24: "Ctrl+A needs to select everything on the current layer"; the
Ctrl+A hotkey, §3.9): one Rect region covering the WHOLE canvas replaces the selection. Every layer in
russet is canvas-sized (a resize re-fits all of them), so the full rect IS everything on the current layer
— the copy/cut/move ops read the ACTIVE layer through the mask. A REPLACE, not an add: a fresh Select All
heals any subtract holes (the op list resets). The Edit menu carries the same always-enabled item.
- **Regions**: a plain drag REPLACES the selection, a Shift-drag ADDS a region, an Alt-drag SUBTRACTS (the modifiers freeze at press, the Shape colors' rule). The rectangle selects WHOLE pixels between the drag corners (columns/rows in `[floor(min), ceil(max))`); the lasso auto-closes on release and selects pixels whose CENTER lies inside the polygon; a plain lasso click (fewer than 3 distinct points) deselects; a rect click selects its one pixel. The pixel truth is always derivable from the op list (add/subtract pairs), so a subtract cuts true holes no matter how the regions overlap.
- **The visual**: the TRUE selection contour — the crack-boundary loops of the pixel mask, collinear unit runs merged (a rectangle's ants are 4 corners, not 400; a hole traces its own loop; a diagonal-touch corner keeps two loops). Dashed: a white underlay line + black dashes, the rhythm in SCREEN points so it reads at every zoom. Drawn under EVERY tool — the selection is DOCUMENT state, not history: it survives tool switches, clears on New/Open/resize/crop, and Esc cancels a pending gesture or (with no gesture) deselects. Not undoable (v1: the bounds are tool state; the PIXEL ops are).
- **Move**: pressing INSIDE the selection without modifiers lifts the selected pixels — the layer is written exactly TWICE total: the ERASE at the lift, and the STAMP at the release (ONE `move` node records the post-move layer, the selection translates with the pixels; a ZERO-OFFSET release — a plain click inside the selection that never dragged — stamps the lift right back and records NO node and no Tool Log row, the no-op gesture rule of §3.6). During the drag the pixels ride a SEPARATE overlay element ABOVE everything (`Order::Foreground`, the whole-viewport clip — owner redesign 2026-11-20: the dragged part must be visible PAST the canvas bounds until release, and the drag must paint nothing onto the canvas; the old per-frame restore/erase/stamp printed unclear artifacts). The dashed loops ride the overlay with the pixels; Esc, a tool switch or a pan restores the pre-drag pixels (the full-layer backup). A release that lands the region PARTIALLY off-canvas CLIPS the selection to the canvas (owner bug report 2026-11-20: the stamp destroys the off-canvas pixels, so the region list must shrink with them — rects intersect, lassos run a Sutherland–Hodgman polygon clip; a fully-off release deselects; the derived views were always canvas-clamped, only the op list needed the clip — otherwise the NEXT move healed the full shape over pixels that no longer exist). The cursor: a crosshair over empty canvas, the MOVE arrow over the selection.
- **Copy/Cut/Paste**: the clipboard is IN-APP FIRST (the pixels of the extract; survives document switches) — Copy records no history node; Cut erases the selected pixels and records ONE `cut` node (the selection stays, Paint.NET-style). Both ALSO announce a random 16-character alphanumeric TOKEN to the OS clipboard (the owner's protocol, 2026-12-23, the F18 OS-interop half — see the OS-clipboard bullet below): the system clipboard carries ONLY the string, never the pixels.
- **The OS-clipboard bridge** (owner request 2026-12-23, the DEBTS-functional F18 OS-interop half — `file_io/clipboard.rs` + `app/clipboard.rs`): Copy/Cut mint the token and hand it to egui's `copy_text` (egui-winit's clipboard writes the string into the system clipboard on Windows/macOS/X11; the write is skipped when no OS clipboard is reachable), remembering it in `App::clipboard_token`. Paste — ALL THREE surfaces (the Ctrl+V hotkey, the Edit menu, the Select panel — one decision entry, `app/clipboard.rs::paste_clipboard`) — reads the system clipboard through the arboard bridge (image first, then text; `clipboard_shortcuts` stays DISABLED so the combos keep arriving as Key events) and decides: 1) the text IS the remembered token → the in-app piece floats; 2) a decodable IMAGE → the image floats through the SAME pending-paste machinery (a mixed text+image clipboard is the image's — our token never coexists with an image); 3) anything else (foreign text, formats the backend cannot read, empty) → "unclear": the in-app piece; 4) "unclear" and the in-app clipboard EMPTY → a silent no-op. The arboard dependency is the ALREADY-COMPILED eframe `clipboard` crate pinned at its exact resolved version 3.7.0 (`default-features = false`, `image-data` — egui-winit's own request), so the graph gains ZERO crates and no runtime libs; web carries a quiet stub (every web paste is rule 3). A failed bridge construction is persistent and quiet — internal-clipboard-only mode, never a panic. **The copied-FILE extension (owner report 2026-12-23, same day):** when a .png is copied in WINDOWS EXPLORER (Ctrl+C on the FILE), the clipboard carries NO pixels and NO text — only the file list (`CF_HDROP`) plus shell formats arboard does not understand — so both reads failed and the paste fell to the rules 3/4 (a silent no-op). After arboard's two reads fail, the bridge probes that file list through the pinned `clipboard-win` crate's SAFE one-call wrapper (`get_clipboard(formats::FileList)`: open with retries, read, close on drop — the clipboard is never held across the slow disk read/decode), picks the FIRST entry whose extension the pinned `image` codecs decode (png/jpg/jpeg/bmp, case-insensitive; a renamed .png→.txt does not paste) and decodes it from disk — the SAME `Image` answer a screenshot gives, so rule 2 runs unchanged (the float, the oversized "Paste Image" question). Every failure is a quiet fallback to the rules 3/4, never a panic; non-Windows native and web keep their old behavior (a copied file stays "unclear"). The wrapper is owner-approved 2026-12-23 through the dependency flow: the owner's same-day law banned unsafe project-wide (`#![forbid(unsafe_code)]`, AGENTS.md), and the probe's FIRST hand-declared user32/kernel32 FFI is retired.
- **The "Paste Image" question** (owner request 2026-12-23: an OS image larger than the canvas asks instead of guessing): an image pasted from the OS clipboard that EXCEEDS the canvas in either axis parks in `App::pending_paste_image` and opens the modal (`dialogs.rs::paste_image_dialog`, the shared helpers, centered; the §3.9 ladder stands down while it is open) — **Scale to fit** resamples the piece down to the largest canvas-fitting size (the aspect kept, Lanczos3 through the Resize machinery's `layers::rescale`) and floats it; **Full size** floats it at native size (the commit clips the overflow to the canvas — dragging the piece doubles as crop-by-placement); **Cancel**/✕ drops the piece (the in-app clipboard untouched). A fitting image floats immediately, no question; a document reset (New/Open/resize/crop/a canvas-tree move) cancels the question — the canvas it was sized against is gone.
- **Paste floats first** (owner request 2026-12-22, the DEBTS-functional F18 half — the drag-after-paste machinery the 2026-11-20 round deferred): Ctrl+V, the Edit menu's Paste and the Select panel's Paste button do NOT stamp. They SEED the pending paste (`app/selection/paste_drag.rs`, state `App::paste_drag`): the clipboard's piece floats ABOVE the canvas as a foreground overlay + a dashed rect loop (the move overlay's contract — visible past the canvas bounds, the canvas texture untouched), seeded at the old stamp position (centered in the VIEWPORT, clamped inside the canvas), nothing stamped, no node, no Tool Log row. While the piece waits the canvas input belongs to the paste (the per-tool dispatch stands down — the modal contract: the click that resolves the piece never also starts a stroke/region/text gesture) and the hotkey ladder's GLOBAL Esc stands down (the piece's own Esc consumes its key first). The pointer protocol: a press INSIDE the piece starts the drag (a same-frame press+release accepts in place) — the piece follows the pointer with the move's integer-offset overlay rule (the layer is never written during the drag); the release COMMITS. A press OUTSIDE the piece accepts the piece where it floats (the Paint.NET commit-on-outside-click; the deliberate discard has its own key). The commit: the lazy-fit draw gate, the stamp at the final rect (the layer's ONLY write), the bounds-only composite/texture sync, the selection = the pasted rect clipped to the canvas (the move's off-canvas clip rule), ONE `paste` node, the Tool Log row "Paste"; a piece dropped FULLY off-canvas places nothing and falls back to the cancel's semantics. **Esc cancels**: a pure state drop — the layer, the selection and the clipboard untouched, no node, no row (the next Esc deselects as usual). **Enter commits in place** (the keyboard path; the wants-keyboard gate and the §3.15 startup prompt own their keys). A re-paste while pending RESTARTS the piece at the seed position (the Paint.NET re-paste rule); the clipboard SURVIVES everything (repeated pastes work — commit between the seeds). A paste under a live canvas gesture (a stroke, a move drag, a text entry) is a silent no-op (the Select All hotkey's rule — the pending would freeze the gesture's per-frame dispatch). A pan, a tool switch, a document reset, a resize, a crop, a canvas-tree move and a touch takeover drop the pending; undo/redo and Save see nothing (the piece is an overlay only — the composite is never touched until the commit).
- **Delete** (owner request 2026-12-21; the §3.9 hotkey): the Cut's erase WITHOUT the clipboard — the selected pixels erased from the ACTIVE layer through the SAME machinery (the canvas-space mask, the lazy-fit draw gate, the bounds-only texture sync), ONE `delete` node, the selection stays. NOTHING is saved anywhere: no extract runs, the in-app clipboard keeps whatever it held (an empty one stays empty — a later Ctrl+V still pastes what was there before the delete). GLOBAL like the clipboard combos: the selection is document state, any tool's Delete runs it.
- **Crop**: the panel's Crop button makes the canvas (and EVERY layer) the selection's pixel bounds — the Resize machinery's per-layer top-left crop reused (`fit_copy_at`, owner request: "so there is no code duplication — tie it somehow to the code that does the resize"), ONE `crop` node per layer carrying the rect (the same per-layer shape a resize commit records), the display buffer rebuilds, the pending gestures drop and the selection clears; zoom and pan do not change (§3.8's rule). The History Tree row prints "crop 800×600→300×200 @(x,y)" and the hover explains it for THAT layer.

### 3.14 Settings window (owner request 2026-11-23)

The top menu bar's **Settings** button (§3.1: after Theme, before Help — Help stays LAST) carries ONE item, `Settings…`, opening the floating "Settings" window: the app's settings list WITH their descriptions. The window is built through the shared dialog helpers (`app/dialogs.rs::dialog_window`): non-collapsible, non-resizable, ARISES centered on the main window at every open (the About-window pattern — the same `forget_dialog_position` reset runs on every close path), draggable while open; the ✕ and the Close button both close it. It is opened on DEMAND (unlike the four §3.2/§3.3 windows it is NOT open by default and carries NO §3.11 placement state — the centered-on-open rule replaces placement).

The window currently holds exactly ONE setting:

- **Mouse side buttons (Undo / Redo)** — a dropdown (`egui::ComboBox`, the Save dialog's format-dropdown pattern, `app/settings_window.rs`; state machine in `app/mouse_side.rs`) with the THREE choices in the owner-approved meaning ask / use / don't use (the wording is the agent's):
  - **Ask every session** — the STARTUP default: each launch starts undecided, the first Mouse4/Mouse5 press opens the §3.9 modal, answering it settles the choice (Yes → Use for Undo / Redo, No → Don't use) and the ✕ decides nothing.
  - **Use for Undo / Redo** — Mouse4 (back) = Undo, Mouse5 (forward) = Redo (the browser back/forward convention), no modal ever.
  - **Don't use** — the side buttons are inert, no modal ever.
  Under the dropdown the CURRENT choice's description explains itself live (the owner asked for a window of settings WITH their descriptions), followed by the line "The choice is saved between sessions." A settled choice lands in the Tool Log ("Mouse side buttons: ask every session" / "Undo/Redo on" / "off"); picking the SAME mode again changes nothing and logs nothing; leaving `Ask` while the ask modal is on screen closes it (its question is settled by the pick).

The choice is the app's ONE persisted setting: the §1 persistence policy carries the full storage rules (the key `"settings/mouse_side_buttons"`, the plain-string encoding, the `Ask`-removes-the-key zero-write default, the 30-s autosave + exit save timing, the corrupt-value-loads-as-Ask rule). `persist_window` (main.rs) and `persist_egui_memory` (app.rs) stay OFF.

### 3.15 The startup prompt: "Edit last screenshot?" (owner request 2026-12-21)

If the user made a screenshot within the LAST MINUTE before the app opened, the app
ASKS at startup — one modal dialog, built through the shared §3.7 helpers
(`dialog_window`, centered on the main window, content-hugging). The question is the
whole text: **"Edit last screenshot?"** — deliberately the shortest readable form, so
answering costs none of the user's reading time (the owner's wording). The button row
is the §3.7 convention (the affirmative RIGHTMOST): **Yes / No**, and the YES button
holds the keyboard focus from the prompt's first rendered frame (a ONE-TIME request —
a permanent re-request would pin the focus and make Tab-to-No unreachable), so
**ENTER answers Yes and ESC answers No**; clicking the buttons answers the same way,
and the ✕ close counts as No (the prompt is one-shot — it never re-asks within the
session, so there is no "answered nothing" state). The modal CONSUMES Enter and Esc
while open (nothing else in the frame sees them), and the §3.9 hotkey ladder STANDS
DOWN completely while the prompt is open — even if the modal's button lost the focus
(the wants-keyboard gate alone covers only the focused case).

**Yes** opens the screenshot through the SAME machinery as Open (§3.7): the decode on
the file task's worker thread (the no-freeze rule, F21), then one layer whose canvas
is the picture, the history restarts, `display_name` = the file name, `current_path`
= the file, `dirty = false`, zoom 100%, pan (0,0). A decode failure (the file
vanished between the prompt and the answer) is the §3.7 "Error" popup. **No** just
closes the prompt — the session continues exactly as a launch without the prompt.

The PROBE runs ONCE at app start (the app's opening moment): it scans the known
Windows screenshot folders — `%USERPROFILE%\Pictures\Screenshots` (where
Win+PrintScreen and the Snipping Tool's auto-save write) plus the common OneDrive
known-folder redirect `%USERPROFILE%\OneDrive\Pictures\Screenshots` — and takes the
NEWEST image file (the §3.7 Open extensions: png / jpg / jpeg / bmp) whose
modification time falls within the one-minute window (the boundary is inclusive; an
mtime in the FUTURE of the probe moment saturates to zero elapsed and counts as
fresh — a lagging clock still means "just now"). A missing or unreadable folder
contributes nothing; a failed metadata read skips just that file. Windows ONLY for
now — Linux and macOS are the recorded debt F29 (the non-Windows probe answers
"nothing", the prompt never fires, and the shared call sites carry no `cfg`); the
web build (§3.10) has no filesystem probe and NO wall-clock read — same "nothing"
(std::time is unimplemented on wasm32 and its `now()` calls PANIC there; the clock
read lives INSIDE the Windows probe's body — the 2026-12-22 web launch crash was a
call-site `SystemTime::now()` argument evaluated before the non-Windows stub ran).
The scan reads the
filesystem ONCE at startup and nothing else; clipboard-only shots (a Snipping Tool
without auto-save never writes a file) are NOT seen — seeing them would need the
Windows clipboard API (a new dependency — the approval flow applies before that can
change).

## 4. Milestones — do them in order

### M0. Scaffold
Package `russet` (edition 2024), Cargo.toml from §1, `main.rs` with both entry points per §2.1, `App::new` + a "Hello, Russet!" placeholder in CentralPanel.
**Done:** `cargo run` on Windows opens a 1200×800 window titled "Russet"; check/clippy/fmt are clean.

### M1. Canvas on screen + zoom/pan
`Canvas` 800×600, filled white; egui texture (`ColorImage::from_rgba_premultiplied`); checkerboard; drawing in CentralPanel using the §3.4 formulas; **`Ctrl`+wheel** zoom toward cursor through the §3.4 discrete zoom-step method (abrupt, no smoothing); **plain wheel = vertical pan, `Shift`+wheel = horizontal pan**; middle-button pan and Space+LMB; Ctrl+0 and "Fit to Window"; **low-contrast zoom-percentage label in the bottom-right of the CentralPanel**; **`log::info!` of the new zoom % on every zoom change**.
**Done:** `Ctrl`+wheel zoom steps toward the cursor through the Paint.NET-style levels across the whole 10–800% range (abrupt, no smoothing); plain wheel pans vertically, `Shift`+wheel horizontally; pan works via middle-button and Space+LMB; when the window is resized, the canvas stays in place relative to `pan`; the zoom % label is visible in the bottom-right corner and the console shows each zoom change (with `RUST_LOG=info` on native / automatically on web).

### M2. Dirty-region texture updates
Method `App::sync_texture(rect)`: the region is read from the `Pixmap` and the texture is updated via `set_partial` (the region position is in texture pixels!). `App::repaint_full()` stub — a full `set`.
Unit test: `region_bytes` returns `w*h*4` bytes and correct corner pixels.
**Done:** temporary filling of an arbitrary canvas rectangle via a test button updates only that rectangle on screen.

### M3. Tools + history
`Tool`/`ToolState`, segment rasterization per the table in §3.5 (pencil without AA, AA brush, eraser `DestinationOut`), press/drag/release stroke lifecycle, history snapshot at stroke start, `History` with the limits from §3.6. Drawing with LMB/RMB (secondary color). Coordinate bounds checking.
Unit tests: `History` — 20-snapshot limit and eviction; push clears redo.
**Done:** all three tools draw according to the table; the eraser makes pixels transparent (checkerboard visible); no gaps when the mouse moves fast; no panics when drawing outside the canvas.

### M4. UI: menu and windows
Menu from §3.1 (file and undo items are no-op stubs for now), "Tools" window from §3.2, "Palette" window from §3.3, window checkboxes in View, floating-window placement per §3.11 (drop-time edge anchoring — the window keeps the gap the user dropped it at, never pulled flush; left/bottom on ties — and per-axis repositioning on main-window resize: anchored axis keeps the dropped gap, free axis keeps the gap ratio). Ensure that clicks on windows do not paint on the canvas underneath them (egui does this itself — verify).
**Done:** the tool can be selected from the window too, size changes with the slider; palette LMB/RMB changes colors, "Swap" works, clicking a color well opens the egui picker for that color; windows can be reopened from View; dropping a window within 2rem of a main-window edge anchors that axis at the dropped gap without pulling it flush, and re-dropping it farther away releases it; resizing the main window keeps an anchored window's dropped gap and a free window's relative placement.

### M5. Files (native, Windows)
`file_io.rs`: New (dialog + confirmation), Open, Save, Save As per §3.7 — synchronous rfd dialogs; `dirty`, `display_name`, `current_path`, window title via `ViewportCommand::Title`; "Error" popup. Do NOT implement web branches — they will appear in M8.
**Done:** a PNG with transparency saves and opens correctly; JPEG opens and saves on a white background; Ctrl+S on a new file opens the save dialog; the unsaved-changes confirmation works; the title shows `*`.

### M6. Undo/Redo + hotkeys
Bind undo/redo to the menu and the §3.9 keys; full texture update on undo/redo; disable menu items when history is empty; all hotkeys from the §3.9 table including `[`/`]`; gate with `wants_keyboard_input`. The scroll controls (`Ctrl`+wheel, plain wheel, `Shift`+wheel) must match the §3.9 table.
**Done:** 20 undo steps with a large number of strokes; redo works until a new stroke; hotkeys do not fire while focus is in dialog input fields.

### M7. Resize Canvas + New
Dialog from §3.8: history snapshot, resize with content preserved (top-left anchor), full texture recreation. The "New" dialog from M5 (if it was a stub — finish it: min 1, max 4096, white background).
**Done:** enlarging and shrinking the canvas does not lose the drawing, the added area is transparent; undo after resize restores the previous size and content.

### M8. Web build (WASM)
Set up web per §8 (`rustup target add wasm32-unknown-unknown`, `cargo install trunk --locked`), add `web/index.html` + `Trunk.toml` from §2.2, run `trunk serve` and get the app working in the browser. Then add web branches to `file_io.rs` per §3.10 (`AsyncFileDialog`: open via `read()`, save via `save_file().write()`, result via `Arc<Mutex<Option<...>>>` + `ctx.request_repaint()`); cfg forks at `app.rs` call sites. Verify in the browser: drawing, `Ctrl`+wheel zoom, wheel / `Shift`+wheel pan, undo, Open/Save.
**Done:** in the browser at `http://localhost:8080` all three tools draw, the eraser makes pixels transparent, PNG opens and downloads, the tab title updates, `Ctrl`+wheel zoom and wheel / `Shift`+wheel pan work, zoom % label and zoom-change console log are visible; `trunk build --release` succeeds.

### M9. Acceptance and polish
Run the §7 checklist in full (Windows + web), fix what is found. Optional (only if everything else is ready): round brush/eraser cursor preview (a circle outline with radius `size/2 * zoom` at the current cursor position).
**Done:** the entire §7 checklist passes manually without errors; `cargo build --release` succeeds.

## 5. Known pitfalls — read before coding

1. **Premultiplied alpha.** tiny-skia's `Pixmap` is premultiplied RGBA8. In egui use `ColorImage::from_rgba_premultiplied`, otherwise semi-transparent colors will look wrong. When writing files, account for premultiplication when compositing onto white (or demultiply before creating `image::RgbaImage`).
2. **`set_partial`**: the first argument is the region position/rectangle IN TEXTURE COORDINATES, and the data must be exactly `w*h*4` bytes for the region. A size mismatch panics egui.
3. **Zoom toward cursor** must use the anchor formula and the discrete zoom-step method from §3.4, otherwise the canvas "drifts" or the wheel produces the wrong percentage sequence. Zoom is bound to **`Ctrl`+wheel only**; plain wheel must pan vertically, `Shift`+wheel must pan horizontally. Zoom is applied **abruptly** — no smoothing or animation; do not use `ctx.animate_value_with_time`.
4. **Coordinates**: all screen→canvas→pixel conversions are explicit (`f32` → `floor` → `i32`/`u32` + clamp/bounds check). Unchecked `as` casts are a source of panics at boundaries.
5. **`eframe::App` signature** in 0.37 differs from old tutorials (the method may not be named `update`). Do not copy old code — look at the template for the same version and at compiler messages.
6. **Eraser** is `BlendMode::DestinationOut` on the `Pixmap`, not drawing with the background color.
7. **Right click**: CentralPanel has no context menu by default, but do not call `context_menu`: RMB with pencil/brush = secondary color, with eraser = erase.
8. **Space-pan**: while Space is held — do not start a stroke; if a stroke is already in progress, Space does not interrupt it (pan activates only on the next press).
9. **rfd: platforms differ.** Native (Windows) — synchronous `rfd::FileDialog`. Web — ONLY `rfd::AsyncFileDialog` (the synchronous one panics under wasm) + `spawn_local` + `ctx.request_repaint()`.
10. **Browser shortcuts**: on web, Ctrl+S/Ctrl+O/Ctrl+N (and `Ctrl`+wheel page zoom) may be captured by the browser — this is acceptable and not a "bug"; do not try to block browser behavior.
11. **UI strings** — hardcoded English only (§0). No `rust-i18n`/`fluent`/translation files.
12. **Build**: the dev profile from §1 is already tuned for speed and cargo parallelizes automatically — do not change or disable anything. Do not run `cargo build --release` (slow fat-LTO) during development, except for the final M9 check.
13. **Zoom is in PHYSICAL pixels.** Do not compute the canvas rect in logical points: physical size = `canvas_size * zoom`, top-left snapped to whole physical pixels, logical = physical / `pixels_per_point`; every screen→canvas conversion multiplies by `pixels_per_point`. Otherwise "100%" is uneven under Windows display scaling and strokes land offset from the cursor.
14. **Floating-window anchoring (§3.11)** is decided only when a title-bar drag ENDS: the magnet never moves a window during the drag and never pulls it flush; the anchor keeps the dropped gap on later resizes. Resize repositioning must never anchor, unanchor or snap anything. `Window::current_pos` is discarded every frame in title-bar mode — persist a new position via the window's `AreaState`, not via `Window` builder calls.

## 6. Out of scope — do NOT do in this version

Layers; selection and moving fragments; text; shapes (line/rectangle/ellipse); fill (flood fill); eyedropper; transforms (rotate/flip/image scale); action history list; saving application settings; recent files; custom window decorations (`set_decorations(false)`); multithreading in application code (rayon/std::thread/tokio); any new dependencies; status bar; custom project format; internationalization and localization (in any form); macOS and Linux builds/CI; beforeunload tab protection on web; PWA/offline mode/service worker; wasm size optimization (wasm-opt, etc.). (THEME/Appearance customization was REMOVED from this list 2026-11-18: the owner ordered the minimal theme switcher — §3.1; deeper appearance customization remains owner-gated work.)

Exception (owner decision, 2026-11-09): `flake.nix` for building and running the app on **Linux** (Wayland/X11, `nix build` / `nix run` / `nix develop`) is part of the repo and must be kept in sync with `Cargo.toml` (deps, binary name, runtime dlopen libs). This does not re-enable anything else from this list.

Exception (owner request, 2026-11-10): the owner explicitly ordered deliberately simple first iterations of the following §6 items, to be reworked later — **Eyedropper** (canvas picking only), **Line/Curve tool**, **Shapes** (rectangle + ellipse), **Text** (font size only), and a **non-clickable action-history log** window. The **Layers placeholder** left this list on 2026-11-13: REAL layers + the per-layer PNG-snapshot history trees are specified in §3.6 and implemented (`layers.rs`); the History Tree windows switch canvases by node-dot click. New hotkeys `I`/`L`/`U`/`T` (§3.9); no new dependencies; no new `#[cfg]` platform branches. Implemented behavior of the remaining provisional features is described in `PROGRESS.md` (the 2026-11-10 entry), which is the source of truth for them until they are formally specified. This does not re-enable anything else from the list.

Exception (owner decision, 2026-11-12): the flat "any new dependencies" item moves from a hard ban to the approval flow in AGENTS.md ("Dependencies — approval flow"): the agent stops and proposes the need, the candidate crates with trade-offs, the no-dependency alternative and a recommendation; the owner decides. Nothing is pre-approved by this exception, and every other §6 item stays out of scope.

Exception (owner request, 2026-11-12): the MCP development feature (owner chat order) ships behind the opt-in `mcp` cargo feature: a JSON-RPC 2.0 stdio server (`src/app/mcp.rs` + children) lets an AI agent drive the running app during development. Inside that feature build ONLY, `serde_json` is an approved optional dependency (the first case of the approval flow above) and one `std::thread` pair pumps stdin/stdout — the main thread stays event-driven and never blocks. The default build compiles none of it: no server code, no threads, no new dependencies.

Exception (owner request, 2026-11-17): the Resize dialog's IMAGE mode — image rescale
with a resampling filter — is ordered by the owner in chat (the message that requested
the whole resize feature); it narrows the "transforms (rotate/flip/image scale)" item to
exactly this dialog and reuses the pinned `image` crate (`imageops` — no new
dependencies). Nothing else on this list is re-enabled.

Exception (owner request, 2026-12-11): **macOS release builds** are IN scope as a
CI-ONLY lane: `.github/workflows/macos.yml` (manual dispatch, arm64 macOS runner)
runs the unit tests natively on arm64, builds `aarch64-apple-darwin` (native) and
`x86_64-apple-darwin` (cross-compiled — the Apple SDK ships both slices), merges a
`lipo` universal, packages unsigned `.app` bundles (Info.plist + an icns packed from
build.rs's OUT_DIR `icon.png`) and attaches the three zips to a prerelease. NO Rust
code is macOS-gated and NO new dependencies: the app compiles for macOS unchanged
(the platform branches are `cfg!()` macros in main.rs, `platform_label` already
reports "macOS", rfd dispatches its native dialogs to the main thread itself, winit's
wayland/x11 crates are target-gated away on macOS). The builds are unsigned — the
Gatekeeper first-launch fixes are documented in README (macOS section) and ride in
each zip as INSTALL.txt; code signing/notarization stays out of scope until the
owner decides otherwise. The "macOS and Linux builds/CI" item above narrows to
**Linux only** by this exception; nothing else is re-enabled.

Exception (owner request, 2026-12-21): the §3.15 STARTUP PROMPT ("edit the last
screenshot?") is ordered by the owner in chat. It narrows nothing it re-enables —
its machinery is already in-repo: the probe is plain `std::fs` (no new dependency),
the decode rides the existing file-task worker thread (the F21 pattern — no new
multithreading beyond it), and the modal reuses the shared §3.7 dialog helpers.
Windows-only by the same order (the Linux/macOS reach is debt F29). Nothing else
on this list is re-enabled.

## 7. Acceptance checklist — run manually at the end of M9

**Windows (native):**
1. A 1200×800 "Russet" window opens; the File/Edit/Canvas/View/Help menus, Tools and Palette windows, and a white 800×600 canvas on a checkerboard are visible. The Tools window sits 0.5rem (8 pt) from the left edge with 40% of the free vertical space above it and 60% below (a bit above center), and the Palette window sits 0.5rem from the left and bottom edges; none of the floating windows has a drop shadow; the main window cannot be resized below 500×400. Tools are stacked in one column and the Tools window does not show Primary/Secondary colors. The gray canvas background reaches the window edges (no margin); the Tools and Palette windows hug their content and have no resize handles; the Palette window is as wide as its swatch grid (not the full screen); in the Palette window the Primary/Secondary wells (no captions) and "Swap" are on top, the seamless gap-0 swatch grid is below, and clicking a well opens the color picker for that well.
2. Pencil: hard 1px line (no antialiasing), LMB — Primary, RMB — Secondary; a diagonal at any angle is a 1 px staircase (the drifting pen's trail — an even staircase, never broken or hole-ridden; a locally wobbled stretch may stack an isolated pixel), never 2 px thick in runs; a single click sets exactly one pixel.
3. Brush: smooth line; sizes 1 and 100 produce correct thickness; `]`/`[` change the size.
4. Eraser: erases to transparency (checkerboard visible), with both buttons.
5. Fast mouse zigzags leave no stroke gaps; drawing beyond the canvas edge does not panic and is clipped.
6. `Ctrl`+wheel zoom toward cursor 10–800% with Paint.NET-style levels (from 100%: 112, 125, 140, 157, 176, 200, 224, 251, 281, 300), applied abruptly (no smoothing); plain wheel pans vertically and `Shift`+wheel pans horizontally a FIXED 15 pt per wheel notch on every platform (F12 variant B interim + F11's ×5, owner 2026-11-16 — check V23); pan with middle button and Space+LMB; Ctrl+0 returns to 100%; Fit to Window fits the canvas; zoom % label visible in the bottom-right of the panel; console logs each zoom change (with `RUST_LOG=info`); at 100%/200%/…/800% on any Windows display scaling the canvas is pixel-exact (each texel an exact whole number of physical pixels), non-integer zoom and < 100% are smoothly interpolated.
7. Undo/redo: a sequence of >20 strokes can be undone at most 20 steps and does not panic on empty history; redo is reset by a new stroke; Ctrl+Y and Ctrl+Shift+Z both redo, and Ctrl+Shift+Z never performs undo (including when there is nothing to redo).
8. New: 300×200 gives a white canvas; values 0 and 5000 are rejected; when dirty, a confirmation is shown.
9. Open: a PNG with alpha is displayed correctly on the checkerboard (colors are not distorted — premultiplied check).
10. Save PNG → the file opens in an external viewer, transparency is intact; Save JPEG → background is white.
11. Resize Canvas (the 2026-12-16 size model): Canvas mode — content is not lost, the
new area shows the transparency checker, the layers' pictures stay exactly where they
were (no anchor — the dialog says so); the Layers window's pinned canvas row states the
new size, its "History Tree" item opens the resize-only canvas tree, and a dot click on
an older node returns the canvas to that size WITHOUT touching any layer (a layer then
drawn on gains ONE "resize" row first, the stroke row on top of it, and the picture
does not move); Image mode — Nearest/Bilinear/Bicubic/Lanczos3 differ visibly (nearest
stays pixel-hard), the aspect lock links W/H, the canvas tree gains ONE `resize` row
and every layer's History Tree gains ONE `resize` row printing its own rescale;
deleting the bottom layer of a mixed-size stack never asks anything — the canvas keeps
its size (there is no base-choice dialog anymore).
12. Hotkeys do not fire while focus is in a dialog input field.
13. Title looks like `*Untitled - Russet` when there are unsaved changes; Save removes the `*`.
14. Floating-window placement (§3.11, all four floating windows Tools/Palette/Tool Log/Layers): dropping any of them within 2rem of a main-window edge anchors that axis at the dropped gap — the window is NOT pulled flush to the edge (gap 0 only if it was dropped flush); when both edges of one axis are within 2rem, it anchors left (x) / bottom (y); re-dropping the window farther than 2rem from all edges clears the anchors; after resizing the main window an anchored window keeps its dropped gap to that edge (both when growing and shrinking), a free window keeps its relative placement (top-left stays top-left, centered stays centered, bottom-right stays bottom-right), and resizing never anchors, unanchors or pulls anything flush.

**Web (browser):**
15. `trunk serve`: the page opens, "Loading Russet…" disappears, the app fills the screen with no page scrolling.
16. Drawing, eraser, `Ctrl`+wheel zoom, plain-wheel vertical pan, `Shift`+wheel horizontal pan, middle/Space pan, undo/redo work in the browser; zoom % label is visible in the bottom-right; console logs each zoom change.
17. Open opens a PNG; Save downloads a file with the correct name; JPEG downloads with a white background.
18. The browser tab title shows `*Untitled - Russet` when dirty.
19. There is no synchronous `rfd::FileDialog` call on web (AsyncFileDialog only) — the app does not panic during file operations.
20. About: Help → "About" opens a small non-resizable window with the name, version, the one-line description ("…written in Rust with egui/eframe." — owner request 2026-11-18), a GitHub repository hyperlink ("GitHub: George-Noise/russet" → `https://github.com/George-Noise/russet`; clicking opens the system browser on native, a new tab on web), and a `Platform:` line — `Windows` on Windows; `Wayland (Linux)` under a Wayland session (or `WINIT_UNIX_BACKEND=wayland`), `X11 (Linux)` under X11 (or `WINIT_UNIX_BACKEND=x11`); `Web (WASM)` in the browser — plus a `Renderer:` line (OpenGL native / WebGL web). Close hides it.
21. Theme: the menu-bar switcher (§3.1) offers Dark / Light / System with System (follow the OS) as the startup default; picking one re-styles the WHOLE UI immediately — the icon atlas re-rasterizes for the new theme — the Tool Log records "Theme: …", and the MCP `set_theme` tool (dark/light/system) drives the same `App::apply_theme` path.

**Build:**
21. `cargo check`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `cargo test` — all pass; `cargo build --release` succeeds (M9); `trunk build --release` succeeds; `nix build` on Linux succeeds and the wrapped binary runs in a Wayland and an X11 session.

## 8. Build & run

```bash
rustup update                                   # keep rustup current; the repo pins Rust 1.99.1 (rust-toolchain.toml), installed on first use

# --- Daily development (Windows) ---
cargo run                                       # dev build; first run is long (deps once), then seconds
cargo test --profile gates                      # unit tests, one file per module (src/<module>/tests.rs)
cargo clippy --profile gates --all-targets -- -D warnings   # same lints, unoptimized fast lane — AGENTS.md "Repo facts"
cargo test --profile gates-strict               # OWNER-only no-incremental final-check lane (the agent gate stays on `gates`)

# --- Release: MANUALLY, when everything is ready (fat LTO, slow) ---
cargo build --release

# --- Linux via Nix (flake.nix) ---
nix build                # release (fat LTO) -> ./result/bin/russet
nix run                  # build and start the release app (owner decision
                         # 2026-11-19: the default keeps its old meaning —
                         # the web apps are always explicit)
nix build .#russet-dev   # FAST dev build (owner request 2026-11-16): the repo's
                         # `gates` profile (opt-level 0, no LTO) + the unit
                         # tests; the UI is unoptimized — functional checks,
                         # not feel. Plain `nix build` stays release.
nix run .#russet-dev     # run the dev binary
nix develop              # dev shell: cargo/clippy/fmt + the pinned trunk 0.22.1,
                         # GUI libs on LD_LIBRARY_PATH (`cargo run` works here)

# --- Web via Nix (owner request 2026-11-19): the trunk lanes as apps ---
# All three run the repo-pinned trunk 0.22.1 that the flake builds from the
# crates.io source (nixpkgs' trunk is older). They execute OUTSIDE the nix
# sandbox, so trunk self-manages its tools on first use (the wasm-bindgen
# 0.2.130 matching Cargo.lock + its pinned wasm-opt, cached in ~/.cache/trunk).
nix run .#web-serve           # trunk serve — http://127.0.0.1:8080
nix run .#web-build           # trunk build -> ./dist (dev)
nix run .#web-build-release   # trunk build --release -> ./dist

# --- Web (milestone M8), installed once (Windows / Linux without Nix) ---
# Run from the repo root: Trunk.toml points at web/index.html and dist/.
rustup target add wasm32-unknown-unknown
cargo install trunk --locked --version 0.22.1      # trunk is PINNED — see AGENTS.md "Repo facts"
trunk serve                                     # http://127.0.0.1:8080
trunk build --release                           # static files in dist/
# The release web build MINIFIES the favicon on the way (owner request
# 2026-12-16): the Trunk.toml post_build hook runs scripts/svgmin — release
# profile only, pixel-exact look, ~half the bytes, integrity refreshed. Dev
# builds are untouched. The helper's own tests:
cargo test --manifest-path scripts/svgmin/Cargo.toml   # incl. the pixel-exactness proof

# --- macOS (owner request 2026-12-11) ---
# Building from source (Apple silicon or Intel): Xcode Command Line Tools + rustup.
xcode-select --install      # once — the Apple SDK / clang
rustup update               # keep rustup current; rust-toolchain.toml pins 1.99.1
cargo run                   # dev build, native for the machine
cargo build --release       # release (fat LTO) -> target/release/russet

# Prebuilt macOS release artifacts ride CI (.github/workflows/macos.yml,
# manual dispatch — Actions -> macOS builds -> Run workflow): the unit tests
# run natively on arm64 first, then the lane builds aarch64-apple-darwin
# (native), x86_64-apple-darwin (cross-compiled on the same runner) and a
# lipo universal, packs unsigned Russet.app bundles (Info.plist + icns from
# build.rs's OUT_DIR icon.png) and attaches Russet-macos-arm64.zip /
# Russet-macos-intel.zip / Russet-macos-universal.zip to a prerelease.
# Release assets download without a GitHub login — that is how a tester gets
# the link. The builds are unsigned: Gatekeeper's first-launch warning clears
# via right-click -> Open, `xattr -cr Russet.app`, or System Settings ->
# Privacy & Security -> Open Anyway (macOS 15+). Code signing/notarization
# needs an Apple Developer account — deliberately out of scope for now.

# --- Windows release lane (owner request 2026-12-22) ---
# Prebuilt Windows release artifacts ride CI (.github/workflows/windows.yml,
# manual dispatch — Actions -> Windows builds -> Run workflow; the same lane
# shape as the macOS one): the unit tests run first on the windows runner
# (`--profile gates`, fail fast), then the lane builds the plain
# `cargo build --release` x64 exe (fat LTO — build.rs embeds the generated
# .ico icon resource; rc.exe comes with the runner's Visual Studio Build
# Tools), smoke-tests `--help` (prints and exits without a window), packs
# Russet-windows-x64.zip (russet.exe + INSTALL.txt) and attaches it to a
# prerelease ("create release" off = artifacts-only dry run). Release assets
# download without a GitHub login. The exe is unsigned: SmartScreen's
# "Windows protected your PC" clears via More info -> Run anyway (also in
# INSTALL.txt). Code signing needs a certificate — deliberately out of scope
# for now, same as the macOS lane's Gatekeeper situation.
```

cargo and trunk build in parallel on all logical cores by default — no `-j` flags are needed and none should be passed.
(For future reference: a Linux build will require the packages `libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libgtk-3-dev` — do NOT install or test this now. Owner decision 2026-11-09: on Linux the app is built and run via `flake.nix`, which needs none of these packages.)

A human-readable copy of the build & run instructions lives in `README.md` (English; build & run only — that file is written for people, not for agents). Keep it in sync with this section and `flake.nix` when commands change.
