# DEBTS-functional — deliberate simplifications, postponed work, open decisions

> **Why this file exists.** Functional debts are things the code does NOT do (yet)
> on purpose: first-iteration placeholders, postponed jobs, decisions the owner
> still owes. They used to be scattered across `PROGRESS.md` entries and SPEC
> notes; this file is the single live list (owner decision 2026-11-13).
>
> **Rules (AGENTS.md "Debts"):**
> - Paying a debt is the OWNER's decision: this is a reference list, not an
>   autonomous work queue (same engagement rules as `PERF.md` §0).
> - The agent surfaces open items at session start and at task end, in ONE
>   batched list together with `DEBTS-verification.md`.
> - A debt is born in the SAME edit as the task that creates it. A paid debt
>   gets `Status: paid <date>` and is dropped at the next compaction.
> - Open items are sorted: V checks first, then F debts (this file), then
>   anything else — NEWEST birth date first within a group (owner request
>   2026-11-16, AGENTS.md "Debts" rule 6). A paid item moves to the Paid list
>   in the same edit.
> - `PERF.md` stays the separate owner-gated backlog for RAM/build-speed work;
>   the pointer below is the only cross-reference.

| # | Opened | Debt | Why it exists | Pay when |
|---|---|---|---|---|
| F30 | 2026-12-23 | THE IMAGE-SIZE (STRETCH) RESIZE MODE IS DISABLED: the Resize Canvas dialog's second mode button ("Stretch image" — the `ResizeMode::Image` half: the aspect-ratio lock + the Nearest/Bilinear/Bicubic/Lanczos3 resampling, `apply_resize`'s per-layer rescale path) renders `enabled(false)` because the owner has NEVER verified the mode works (owner request in chat: «Image size я не проверял, я даже не знаю работает ли он, задизейблить» — he first described the second mode as not existing yet, then named the existing "Image size" as its body). The unit tests (`layers/tests/resize.rs`, `layers/tests/anchor.rs`) cover the math, but no human has ever clicked through a real Image-mode resize; while the button is disabled the mode's UI (the aspect checkbox + the resampling radios) is unreachable and the dialog always opens in Canvas mode. The debt pays by a hand pass over a real Image-mode resize (all four filters if practical), then dropping the `enabled(false)` in `app/dialogs.rs::resize_mode_buttons` and closing this row. | The owner's explicit disable (2026-12-23) — the mode exists but nobody knows whether it works. | When the owner opens the verification round (owner-gated like every F item). |
| F29 | 2026-12-21 | THE STARTUP PROMPT'S PLATFORM REACH — the §3.15 "Edit last screenshot?" feature (the probe + the launch-time modal) is WINDOWS-ONLY at birth (owner request in chat: «добавляем пока только для Windows и в долги запиши что добавить нужно будет и на Linux и на MacOS»): Linux and macOS need their own "where do screenshots land" story, because the folders differ per OS and desktop — macOS writes `Screen Shot …png` to the DESKTOP by default (`defaults write com.apple.screencapture location` can move it), GNOME/KDE screenshot tools land in `~/Pictures` or `~/Pictures/Screenshots` depending on the version and portal config, and the folder names localize. The seams are ready: `file_io::screenshots::find_recent_screenshot` is a `#[cfg(windows)]` real scan + a `#[cfg(not(windows))]` "nothing" stub — the extension means replacing the stub with per-OS candidate sets (`screenshot_candidate_dirs` grows the per-OS lists, the window/decision helpers stay shared); the modal, the prompt state and the open path are platform-neutral already. ALSO parked with the same decision: seeing clipboard-only shots (a Snipping Tool without auto-save) would need a per-OS clipboard-image API — a dependency ask each (the approval flow applies). | The owner's explicit sequencing (2026-12-21) — Windows first. | When the owner opens the Linux/macOS screenshot work (owner-gated like every F item). |
| F28 | 2026-12-21 | THE BEZIER LINE DRAWING OPTIMIZATION (owner request in chat: «напиши в долги что надо будет потом оптимизировать рисование безье линий»): the Line tool's Bézier rendering — the flatten/rasterize path that turns anchor placements into pixels (`tools/shapes.rs::flatten_bezier`, `tools/shapes.rs::rasterize_bezier`, feeding the preview rasters and the committed ink) — is parked for a later speed pass. The owner gave no symptom, no target metric and no approach: NOTHING is measured or decided yet — when picked up, the pass starts with a profile of the real slow path (the flattening step count vs the rasterization, the per-frame rework of pending previews) and the owner's confirmation of what "slow" means on his machine. No parking of a concrete number is recorded on purpose — the debt is the INTENT, not a spec. | The owner's explicit park (2026-12-21) — recorded before any work started, so the intent survives session breaks. | When the owner reports the slowness or names the optimization round (owner-gated like every F item). |
| F26 | 2026-12-14 | THE LAYER VISIBILITY EYE ICON replaces the dot/ring pair (owner request in chat: «Иконка видимости вместо точки/кольца пока не делаем, это в долги запиши»): the row's visibility indicator becomes an EYE — open eye = visible, closed eye = hidden, NO strikethrough line over the closed eye, and the CLOSED state renders slightly more transparent. The current painted dot (visible) / ring (hidden) pair in `layers_window.rs::layer_row` stays until then; painted shapes remain the rule (no font glyph needed). | The owner's explicit park (2026-12-14) — the rework is decided, just not now. | When the owner opens the next Layers-window polish round (owner-gated like every F item). |
| F24 | 2026-12-09 | THE APP ICON'S LINUX SLICE (the WEB slice is PAID — 2026-12-10): the exe resource icon ships Windows-only (build.rs + winresource, release-only) and the window icon is cfg(all(windows, not(debug_assertions))). LINUX will need the desktop-icon story (the flake installing a .png/.desktop entry — the png is generated by build.rs into OUT_DIR at build time, derivable from the frozen SVG). The WEB slice landed the same day the owner asked for it ("сделай так чтобы при билде для web в релизе иконка ставилась в favicon"): web/index.html links the frozen SVG directly through trunk's icon pipeline — no generated binary needed (browsers rasterize the SVG themselves); V111 carries the browser check. UPDATE 2026-12-09 (still true): the icon binaries are generated into OUT_DIR, never committed. | The owner's explicit sequencing — Windows first (2026-12-09), Linux later ("для Linux и web будет позже, сейчас только с Windows"). | When the owner opens the Linux icon work (owner-gated like every F item). |
| F23 | 2026-12-08 | THE SCENARIO SUITE FULL REWORK: the owner decided the OWNER-LOCKED whole-app suite `app/scenarios/tests.rs` will be COMPLETELY REWORKED ("По V30 там полностью надо будет переделывать сценарии, закомментируй те тесты") — the ENTIRE pre-rework suite (8 scenarios, 8 `OWNER STATUS: NOT YET CONFIRMED` markers, 0 of 8 ever approved) is COMMENTED OUT IN FULL in the same edit: ONE block comment wraps the 725-line file byte-verbatim, so nothing compiles or runs from it (the shim `app/scenarios.rs` keeps `#[cfg(test)] mod tests;` mounted and compiles empty; its test-only `use super::App;` is commented out with the suite — an unused import would fail `clippy -D warnings`). V30's one-by-one approval round is CLOSED by the same decision, and AGENTS.md "Tests" rule 7 carries a one-line amendment. Do NOT uncomment piecemeal, do NOT edit the frozen body, do NOT add scenarios — the file stays owner-locked; the rework itself (the new suite's shape, the new scenarios) is the owner's future job and will open its own born-with-the-task checks. NOTE (2026-12-16, the size-model rework): the frozen scenarios encode the REPEALED size law (resize_all adapting every layer, the base-choice dialog, bottom-layer restores resizing the canvas) — the rework rewrites them against the standalone canvas state, the resize-only canvas tree and the lazy fit. | The owner's explicit decision (2026-12-08): the old scenarios no longer match where the app is heading, and approving them one by one is moot before a full rework. | When the owner launches the rework (owner-gated like every F item); until then the commented state is the INTENDED state, not a regression. |
| F21 | 2026-12-07 | THE RGBA CALQUE'S OWN SPEEDUP RESEARCH: the line preview's scratches (and every off-layer bitmap) are FULL-COLOR premultiplied RGBA pixmaps — three of the four bytes per pixel carry the same stroke-color constant, and the texture upload to egui/GPU takes the full four bytes per pixel of the box every frame (the tail-only upload of V103 already shrank the per-frame box; the FORMAT itself is untouched). The owner parked the research: "Пока оставляем кальки в RGBA, но пометь в долги поискать варианты как это ускорить, потому что я уверен что можно". KNOWN LANDSCAPE (sketched in the 2026-12-07 chat round): a single-channel coverage (A8) calque would cut CPU memory traffic and the mask/erase passes, but egui's texture system accepts only full-color images, so the pipe to the screen stays four-channel (an A8→RGBA expansion step would be added, not removed) — the real win needs either an egui-side single-channel texture path or bypassing egui's upload (a custom-painted widget / renderer integration), OR shrinking the UPLOADED BOX further (upload only the tail's changed sub-rows). Options to weigh when picked up: (a) the upload-region minimization (a cropped image re-set + a shifted quad), (b) the A8 coverage calque + the expansion pass (CPU-side wins only), (c) a custom renderer texture format, (d) skipping the re-upload when the tail's pixels did not change (idle frames). | The owner's explicit park (2026-12-07); nothing is broken — the multi-calque preview already moved the per-frame costs to the small tail. | When the owner picks this debt up (owner-gated like every F item); the V103 delivery memo lists the options. |
| F20 | 2026-11-21 | INPUT DEVICES BEYOND THE DESKTOP MOUSE: the WEB slice is now PAID (owner request 2026-11-25, implemented the same day): multi-touch PAN in the web build — two or more fingers pan by the average movement (egui `multi_touch().translation_delta`, `app/camera.rs::TouchPan`; when the SECOND finger lands — in its OWN frame; the raw Touch stream's 1→2 id transition, `camera.rs::fold_touch_ids`, NOT the gesture — the touch session's tool marks are REVERTED — `input.rs::touch_takeover`, owner bug reports 2026-11-26 both passes: eframe-web's emulated primary press makes the first finger paint before the gesture engages, and the second report showed the GESTURE-GATED trigger misfiring on a real phone (the fingers land in different frames and the gesture may seed late or never), so the takeover and the suppression ride the RAW stream alone. The 2026-11-26 THIRD pass hardened it: the takeover DISCARDS the in-flight stroke (no node ever), REMOVES every session node back to the ROLLING pre-tap baseline — latched at every quiet pass and every fresh bare press, always BEFORE the press's own dispatch (`App::touch_baseline`) — restores the baseline snapshot and truncates the Tool Log, and the web tap's duplicate press (the browser's real pointerdown runs an app pass BEFORE any touch exists, then the touchstart's emulated press follows — a stateless click tool fired TWICE per tap before) is deduped (`TouchGestureFrame::press_duplicate`); the session stays poisoned/panning until the last finger lifts, gesture or no gesture) — plus the SMARTPHONE compact rules for the phone-sized web viewport (§3.11: every floating window first-open FLUSH 0, the Tool Log window starting hidden with a live View item; the gate `main.rs::is_smartphone_viewport`, 600 pt, STARTUP-latched since 2026-11-26). The PINCH-ZOOM slice followed 2026-11-26 (owner request in chat): the same two-plus-finger gesture zooms by `multi_touch().zoom_delta`, continuously (not the wheel's discrete steps), anchored at the previous frame's `center_pos` so the content follows the fingers exactly (`camera.rs::TouchGesture`, renamed from `TouchPan` with the zoom); `set_zoom` re-uploads the texture only when the crisp/smooth sampling family flips. A phone rotation changes nothing — the smartphone rules are latched once at startup (`app.rs::latch_smartphone_session`). NO native Android build is planned (owner 2026-11-25). STILL OPEN: trackpads (two-finger pan, pinch zoom), pen/graphics tablets (pressure? eraser end? per-app mapping), and native touchscreens beyond what egui reports for free — the phone/tablet WEB surface and the native touchscreen finger-pan now ride the same code, the rest is unhandled input. | The owner's own parking note at birth; the 2026-11-25 slice was his explicit unpick. | When the owner returns to input devices, or a mobile/touch build makes the surfaces real. |
| F18 | 2026-11-20 | THE SELECTION BOUNDS ARE NOT HISTORY: undo restores the pixels of a move/cut/paste/crop, but the selection BOUNDS are plain tool state (a deselect or an old pre-op selection shape is not replayable). Both OTHER halves are PAID — the floating paste (2026-12-22) and the OS-clipboard interop (2026-12-23, below). | The round's scope was the full select/move/copy/cut/paste/crop loop on the app's own canvas; replaying selection bounds is a separate piece of machinery (an ActionKind for state, or the bounds into the node snapshots). | When the owner asks for undoable selection bounds (owner-gated like every F item). |
| F17 | 2026-11-19 | CONSIDER other file formats for Open and Save beyond PNG/JPEG (owner request 2026-11-19). OPTIONS NOTE (the owner asked for it 2026-11-25; facts verified against the PINNED image 0.25.10 source): **BMP** — the `bmp` feature flag on the pinned crate alone, ZERO new dependencies (the codec is in-crate pure Rust), full decode AND encode (Rgb8/Rgba8, no options row needed — a quality knob does not apply); **WebP** — the `webp` feature adds exactly ONE pure-Rust crate (`image-webp` 0.2): full DECODE (lossy + lossless) and LOSSLESS-ONLY ENCODE (no quality slider possible — lossy saving needs the C-libwebp `webp` crate, which is wasm-hostile for the web build and would bring native libs + flake runtime); a Save-dialog radio for either also touches `save_dialog.rs::compose_file_name`'s extension rules, the Open filter list in `file_io.rs::open_image`, and the MCP export's path-extension mapping. Which formats make the cut for OPEN, which for SAVE, and any per-save-format options row is an owner decision. BMP IS DECIDED AND PAID 2026-11-26 (owner request in chat: "Добавь формат BMP в open и save") — the `bmp` feature flag on the pinned crate, OPEN (both platform filters) and SAVE (the dropdown's "BMP image", the locked-ON Lossless row, no knob), zero new dependencies. WEBP remains the OPEN decision (the options note above). | The owner asked to RECORD the consideration; the Save dialog shipped with PNG/JPEG as its scope; BMP was his first named format (2026-11-26). | When the owner names the formats he wants — WebP is the remaining call (or he closes F17 paid). |
| F16 | 2026-11-18 | CI rust-cache is NOT installed (owner decision 2026-11-18: not now — recorded as a POSSIBLE IMPROVEMENT for when CI speed matters): when the time comes, add ONE step `uses: Swatinem/rust-cache@v2` to the `native` job right after `actions/checkout` in `.github/workflows/ci.yml`. How it works: the runner is a CLEAN VM per push today, so cargo downloads and compiles every dependency each time (~3–4 min); the action restores `~/.cargo` (downloaded dependency sources) and `target/` keyed on `Cargo.lock` + `Cargo.toml` + the toolchain version — unchanged deps are instant, only the crate itself rebuilds (the full `native` job drops from ~4 min to ~1 min). Facts to know: the first run after adding it stays cold (the cache builds up after), cache ≤ 10 GB per repo (ours fits easily), an occasional eviction costs one cold run, no config beyond the one line (the action locates `~/.cargo` and `target/` itself). | Nothing is broken and CI latency does not hurt yet; the improvement only pays when it does. | When the owner says CI is too slow and approves the edit (a ci.yml change is build tooling — needs the owner's OK per AGENTS.md "Repo facts"; one-line diff, owner-reviewed). |
| F15 | 2026-11-18 | The Tools window's TWO-COLUMN icon grid is INTERIM (owner decision 2026-11-18, owner: "two columns for now — it will be reworked later, because I have a better idea, but I'm not up to it now"): the grid stays the configurable `TOOL_COLUMNS = 2` (`app/windows.rs`) until the owner redesigns the tools layout. The icon buttons themselves (1.5rem, cached tiny-skia atlas — SPEC §3.2) are NOT part of the debt. | The owner explicitly deferred the better layout; the interim grid is growth-ready (a configurable column count, the original §3.2 rule). | When the owner describes the better idea and says "do it now" (owner-gated, like F14). |
| F14 | 2026-11-18 | Replace `egui::Window` with an IN-HOUSE window solution (owner decision 2026-11-18, owner: "record it in the debts — replace egui::Window with our own solution, we'll do it later"): a hand-rolled frame over `egui::Area` with its own title bar, dragging, z-order and close buttons, replacing ALL floating windows and dialogs. The decision's pros/cons summary (chat review 2026-11-18): pros — full look/behavior control, freedom from the recorded `egui::Window` quirks (340×420 default outer size, first-pass `available_width`, non-shrinking `desired_size`, `default_pos` consumption rules, the private `"__title_click"` id), trivial re-centering without the `forget_dialog_position` reset; cons — reimplementing by hand what the window gives for free (drag, z-order/focus, input occlusion — clicks must not paint the canvas, resize, AccessKit nodes), ~9 `Window::new` call sites in 6 files, the 1024-line §3.11 placement glue plus `dialogs/tests.rs` / `windows/tests.rs` / scenarios coupled to `egui::Window` behavior — a wide regression surface for zero user-facing pain today. The ALTERNATIVE (a frameless MAIN window with an egui-drawn title bar) was considered and REJECTED for now: the native WM integration loss (edge resize, half-screen snap, tiling, Alt+Tab) is not worth it, and the Wayland decoration pain is already solved by the `wayland-csd-adwaita` AdwaitaFrame. | Nothing is broken today: the helper layer (`dialog_window` / `dialog_button_row` / `forget_dialog_position` / `place_floating_window`) already absorbs the recorded quirks; the job is pure control/polish, deliberately deferred by the owner. | Owner-gated: when the owner says "do it now", or a window need appears that `egui::Window` cannot express (docking/tabs/snap-grid), or a visual redesign pass. |
| F8 | 2026-11-13 | History nodes have NO eviction/limits (owner decision 2026-11-13: "no limits"): every node keeps its full PNG snapshot forever, so RAM grows linearly with node count. | The eviction-by-memory policy needs the action model (there is nothing to rebuild from yet — nodes are pure snapshots). | When action replay lands (the design doc's §6 policy). |
| F9 | 2026-11-13 | Resize Canvas policy is the interim "keep the nodes; old-size PNGs are crop/pad fitted on restore" (owner decision 2026-11-13, with his wording: click an old-size node shows the cropped part; continuing to draw bases the next node on the fitted piece). UPDATE 2026-11-17 (owner's resize-feature request): the crop/pad-fit restore is SUPERSEDED — restores keep the node's NATIVE size now (SPEC §3.6), the bottom layer owns the canvas size, and resize commits one node per layer with the full dialog choices; the underlying open question #9 (the action model) is untouched. | Resize + history is genuinely hard; the owner asked for "at least some solution to start with". | When the design doc's open question #9 is settled for the action model. |
| F3 | 2026-11-11 | CI has no wasm/trunk job. | Deliberately postponed by the owner "until the web build has something to be shown". | After M8 gets its human pass (V9) or the owner says so. |
| F5 | 2026-11-10 | PERF.md decisions pending: P3 (region-based undo — rewrites SPEC §3.6) and P6 (canvas/history budgets on wasm). | Owner-gated backlog; this line is a POINTER, the details live in PERF.md §0/§6. | Owner decision 2026-11-13: parked for the long term ("long-term parking") — during active development these are not needed; the owner picks them from PERF.md when he says so. |

Owner reconfirmation 2026-11-21: F5 reconfirmed parked ("parked for later — all the features need implementing first").
Owner reconfirmation 2026-11-13: F3, F8, F9, F10 stay open as is ("the rest — not now").
Owner hand-check 2026-11-13: F10's behavior — undo/redo act on the ACTIVE layer only — was
verified by the owner manually ("I verified this by hand"): it matches this documented
simplification, nothing to fix on the spot; the debt stays open until the design doc's
open question #3 is answered.

Paid / closed (kept until the next compaction, then dropped):

- F18 (the OS-CLIPBOARD INTEROP half — "russet cannot paste from other apps /
  the system clipboard") — **paid 2026-12-23**: the owner's chat ask opened it
  (the token protocol + the OS-image paste + the oversized-image modal). The
  bridge lives in `file_io/clipboard.rs` (arboard — the already-compiled eframe
  `clipboard` crate, zero new crates), the decision in `app/clipboard.rs`; V143
  carries the owner's hand pass. The row above keeps the bounds half open.

- F18 (the FLOATING-PASTE half — "paste stamps immediately instead of leaving a
  FLOATING selection the user drags before committing") — **paid 2026-12-22**:
  the owner's chat ask opened it ("не сразу вставлять, а дать сначала переместить
  куда хочет"). The pending paste landed the same day: the piece floats above
  the canvas as the move overlay's contract (SPEC §3.13 "Paste floats first"),
  the commit/cancel protocol per the SPEC bullet, ONE paste node at the stamp;
  the row above keeps the OS-clipboard interop half open. The headless probe
  (14 checks, green) + V136 carry the verification.

- F27 (the preview tint's base double-blend — the exact path was parked as the
  wet-display rework, owner-gated) — **paid 2026-12-21**: the owner reported the bug
  live ("drawing an opaque second square over the first reads MORE opaque in the
  overlap; correct after the release") — that report is the gate opening. The
  wet-display integration landed the same day: the pending Line/Shape ink stamps into
  the wet view of the active layer's plane content (`app/preview/wet.rs`) and the
  display buffer recomposites with the active layer's pixels substituted
  (`layers::composite_with_wet`) — the committed bytes at ANY opacity, over ANY
  backdrop (the F27 checker residual died with the overlay path), under the layers
  above the active one; the tinted-texture overlay path and `preview_tint` /
  `display_alpha` are retired; the multi-calque split survives as the rasters' cache
  (the per-frame recomposite covers the previous tail's rect ∪ the current one);
  `composite_dirty` and Save drop the wet (no stale display, no pending ink in an
  encode). SPEC §3.5 amended; V133 born (supersedes V131's wording).

- F25 (the resvg 0.45 build-dependency awaited the owner's explicit OK per the
  AGENTS.md dependency flow) — **paid 2026-12-09**: the owner approved in chat
  ("build-зависимость resvg пойдёт"). The dependency stays exactly as shipped —
  `resvg = { version = "0.45", default-features = false }` in
  `[build-dependencies]` (build-time only, no runtime code, no runtime libs);
  the `text`/`raster-images` features stay OFF (no `<text>`/`<image>` in the
  icon SVG — re-enabling one later is a NEW dependency ask).

- F22 (the wand/fill flood TOLERANCE is a FIXED shared const, `selection.rs::FLOOD_TOLERANCE`
  = 32, with no user-facing control) — **paid 2026-11-23**: the owner asked for the
  tolerance slider in the magnetized panel, in % — implemented and verified as V77
  (resolved 2026-11-25 via chat). The row had lingered in the open table since its
  payment; it moves here on 2026-12-04 per the debt-ordering rule (a paid item leaves
  the open table in the same edit — bookkeeping move only).
- F21 (the native dialogs froze the window — the owner's GNOME screenshot
  «"Russet" Is Not Responding») — **paid 2026-11-21**: the owner picked
  variant A in chat ("We go with Variant A"). One correction to the debt's birth
  record: the pinned rfd 0.15.4 uses the xdg-portal backend on Linux (NOT a
  nested GTK loop) — the freeze was `pollster::block_on` running the portal
  round-trip ON the UI thread. The fix: both native pickers (File ▸ Open
  with its decode; the Save dialog's Browse… AND its Save-click fallback)
  run on a worker thread, the frame polls the shared `FileTask` slot
  (`file_io.rs::FileTask` + `app/document.rs::poll_file_task`; the web
  `AsyncFileDialog` rides the same slot, `WebTask`/`WebOutcome` folded in);
  the single-dialog guard rejects a second chooser (Open…/Browse… gray);
  the Save-click fallback continues automatically when its pick answers.
  No task in flight = zero machinery. +4 tests; V67 born (the human pass).

- F19 (the AccessKit trim decision) — **paid 2026-11-21**: the owner approved
  and applied the trim ("the AccessKit removal went smoothly") — the `accesskit`
  feature is OFF the eframe feature list (the owner's local commit "Build:
  AccessKit removed from the eframe feature list"; the sandbox tree already
  carries it). The audit's other candidates (`system_fonts` ≈126 edges ~16%,
  `links`) stay recorded in the archived entry for a future size round.
- F12 (the wheel-pan parity final design) — **paid 2026-11-21**: the owner
  closed the design ("there are differences across systems but they are minor —
  we keep it as is") — the interim constants ARE final, no retune owed.
  The `diagnostics` feature's last consumer is gone; dropping it is now a
  possible cleanup on the owner's word (nothing scheduled). The input
  surfaces the owner asked to record during the closure (touch, tablets,
  touchpad, graphics tablet) opened as F20 below.
- F10 (undo/redo act on the ACTIVE layer only) — **paid 2026-11-21**: the
  owner accepts the active-layer behavior as the answer for now ("it is
  already implemented and good enough for now"); the design doc's open
  question #3 stays a design note, not a tracked work item.

- F13 (floating windows JITTER during main-window resize on Linux/Wayland and Web) —
  **paid 2026-11-16**: the F13-A reference-based repositioning (`resize_step`) was
  implemented the day the debt was born; the ONLY pending condition in the entry was the
  owner's Wayland feel pass (V24), and the owner verified V23 + V24 via chat 2026-11-16
  ("checked V23, V24") — no jitter on Wayland, Windows unchanged. The temporary
  `diagnostics` feature stays until F12 closes (its last consumer).
- F11 (wheel pan ANOTHER ×5 faster, plain wheel = vertical pan, Shift+wheel = horizontal) —
  **paid 2026-11-16**: folded into the F12 variant-B fix — the fixed notch is
  `WHEEL_NOTCH_PAN` 15 pt (`src/app.rs`) = the pre-fix Windows notch ±3 pt (`SCROLL_PAN_SPEED`
  3.0, the speed the owner calibrated the ×5 on) × 5. The literal how-to (bump
  `SCROLL_PAN_SPEED` to 15.0) is superseded by the notch conversion
  (`app/camera.rs::wheel_notches`); the feel verification rides with V23 in
  DEBTS-verification.md.
- 2026-11-13 — CI did not run the `mcp` feature gates (the code compiled only in manual builds and could rot unseen) — **paid 2026-11-13**: clippy+test with `--features mcp` added to the CI `native` job (owner OK 2026-11-13) and already gated in `verify.sh` since 2026-11-13.
- 2026-11-13 — keep-or-drop question for the two python helpers in `scripts/` — **paid 2026-11-13**: kept; `visual_driver.py` is now the reusable scenario runner (owner request 2026-11-13).
- F1 (the Layers window is a placeholder) — **paid 2026-11-13**: REAL layers + the interactive Layers window (select/rename/visibility/reorder/delete-with-confirm) landed together with the per-layer PNG-snapshot history trees (owner request 2026-11-13); SPEC §3.6 rewritten.
- F4 (History Tree pseudo-layers caveat: interleaved brush/eraser strokes shift the mirror) — **paid 2026-11-13**: the tree IS the history now (one PNG canvas per node, every tool records), and each layer owns its tree, so the caveat cannot occur.
- F6 (round line caps in Straight/Curve previews drawn as endpoint circles) — **closed 2026-11-13, owner decision**: the instrument works well enough for the current project state; the circles stay and the item is no longer tracked. Revisit only if the owner asks for a cap choice.
- F7 (the color-picker popup keeps its drop shadow) — **closed 2026-11-13, owner decision**: "shadows are fine for now" — the popup shadow stays as is; not tracked anymore.
- F2 (the History window is a read-only action log; the old "interactive undo-to-state"
  promise) — **closed 2026-11-13, owner decision**: the window stays AS IS and is not
  tracked anymore; when it is no longer needed, the owner will say himself what to do
  with it. Do not remind.
