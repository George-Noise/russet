# PROGRESS — archive (Russet)

### 2026-12-28 — `Feat:` WebP joins Open and Save (the image `webp` feature — decode lossy+lossless, lossless-only save; F17 paid); the V80 bench's first sandbox run recorded; F16 closed; the per-format F family born

- **What:** four orders from the 2026-12-28 chat. (1) WEBP (owner pick "прямо
  сейчас добавим тогде WebP через image-webp", F17 paid): the `webp` feature on
  the pinned image 0.25 — ONE pure-Rust crate (`image-webp` 0.2.5, no runtime
  libs); both Open filters list .webp (decode = lossy + lossless), the Save
  dropdown gains "WebP image" with the locked-ON Lossless row + the one-line
  reason and NO knob (the lossy flavor would need the C libwebp —
  wasm-hostile); the CF_HDROP paste probe and the MCP path export learn .webp;
  the web Blob carries image/webp. (2) V80 PAID by the owner's explicit chat
  instruction: ONE release-lane bench run in the sandbox (HEAD dfd7c81) —
  `benchmarks/fill_bench_release_20261228081054.log` is the first reference
  baseline; the run policy (the agent runs it on request; the sandbox is the
  shared comparable reference) lives in `fill_bench.rs`'s doc. (3) F16 closed
  by owner decision (the sandbox speed suits him; the recipe survives in the
  Paid note). (4) F31 (the broad optimization intent) + F32–F46 born (one row
  per candidate format: prevalence, browser support, raster-or-not,
  save-vs-read, the recommendation).
- **Files:** `Cargo.toml` + `Cargo.lock`, `SPEC.md` (§1, §3.7), `src/file_io.rs`
  (+ `codecs.rs`, `tests.rs`), `src/app/save_dialog.rs` (+ tests),
  `src/file_io/clipboard.rs` (+ tests), `src/app/fill_bench.rs` (the policy
  doc), `benchmarks/fill_bench_release_20261228081054.log` (NEW),
  `DEBTS-verification.md` (V80 + V32 closed, V145 born), `DEBTS-functional.md`
  (F16 + F17 closed, F31–F46 born), `TIMING.md`, `PROGRESS.md`.
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN — rules.sh HARD-green;
  fmt clean; clippy `-D warnings` (default + mcp + fill-bench); `cargo test
  --profile gates` 648 green (± mcp → 661; 1 ignored; +3 tests). The wasm check
  GREEN. No GUI probe: the dropdown row rides the headless rendered-rows test
  (the BMP-branch pattern); V145 carries the hand pass.
- **Owner-checks:** V145 born — the WebP pass (Windows `cargo run`, SPEC §3.7):
  the dropdown + the locked Lossless row, a WebP save/reopen (transparency
  intact), a LOSSY WebP opens, the Open filter, the copied .webp paste.
- **Commit title:** `Feat: WebP joins Open and Save (the image webp feature — decode full, lossless-only save; F17 paid); the V80 bench's first sandbox run recorded; F16 closed; the per-format F family born`

### 2026-12-24 — `Debts:` the bookkeeping round — 13 owner-verified checks recorded; V143 and V137 stay open (docs-only)

- **What:** the owner verified THIRTEEN open checks in one chat batch ("Проверил
  V144 V142 V141 V140 V139 V138 V136 V135 V134 V133 V132 V130 V106") — the
  Explorer file-copy pass (V144), the checker contrast (V142), the resize dialog's
  new UI (V141), the web launch (V140), the text entry (V139), the two-layer
  startup (V138), the floating paste (V136), the delete-selection pass (V135),
  the startup prompt (V134), the wet preview (V133), the layer duplication (V132),
  the transparency slider (V130) and the nix build over winresource+resvg (V106).
  All thirteen rows left DEBTS-verification.md's open table in the same edit (one
  batched Resolved bullet carries the owner's quote verbatim). V143 (the
  OS-clipboard bridge) and V137 (the Windows release lane) were NOT in the batch —
  they stay open and head the re-ask. F17's format options went to the owner in
  chat only (the WebP decision pending; the durable facts already live in the F17
  row's options note) — no repo change beyond this entry.
- **Files:** `DEBTS-verification.md` (13 rows -> Resolved), `PROGRESS.md` (the
  snapshot row + this entry).
- **Verified:** docs-only round — the diff touches only `.md` files, so per the
  AGENTS.md docs-only shortcut the gate is `scripts/rules.sh` ALONE (HARD rules
  green; NO verify.sh / cargo / wasm / new tests) + the delivery byte-compares
  (scripts/deliver.sh: patched base <-> worktree <-> unpacked zip, all MATCH).
- **Owner-checks:** none born. Still open: V143 (the OS-clipboard bridge pass),
  V137 (the Windows release lane's first run), V80 (the permission-locked bench —
  the agent cannot run it without the owner's explicit chat instruction); V32
  stays as the verified anchor row (dropping it is the owner's word).
- **Commit title:** `Debts: record 13 owner-verified checks via chat; V143 and V137 stay open`


### 2026-12-23 — `Fix:` the Explorer-copied image file pastes — the bridge reads the CF_HDROP file list through the SAFE clipboard-win wrapper; unsafe BANNED project-wide (owner report + owner law in chat)

- **What:** on Windows, a .png copied in EXPLORER (Ctrl+C on the FILE) pasted nothing. Explorer
  puts NO pixels and NO text on the clipboard for a copied file — no `CF_DIB` for arboard's
  `get_image`, no `CF_UNICODETEXT` for its `get_text` — only the FILE LIST (`CF_HDROP`) plus the
  shell formats (Shell IDList, FileGroupDescriptor, DropEffect, FileNameW) arboard does not read.
  Both reads failed → `OsClipContent::Nothing` → the decision's rules 3/4 (the internal fallback —
  a silent no-op with an empty in-app clipboard): the file was valid, the bridge never saw it.
  NOW: after arboard's two reads fail, the bridge probes the clipboard for that file list directly
  (the `hdrop_probe` FFI — hand-declared `user32`/`kernel32` calls: `IsClipboardFormatAvailable` /
  `OpenClipboard` / `GetClipboardData` + `GlobalLock`/`GlobalSize`/`GlobalUnlock` — ZERO new crates,
  the dependency approval flow untouched), copies the bytes out, closes the clipboard BEFORE the
  slow work, then runs the pure pipeline: `hdrop_paths` parses the `DROPFILES` block (the
  bounds-checked 20-byte header, the double-NUL-terminated wide list; a short/ANSI/lying block
  answers empty), `first_image_file` picks the first entry whose extension the pinned `image`
  codecs decode (png/jpg/jpeg/bmp, case-insensitive), `decode_image_file` reads the file from disk
  and decodes it (straight RGBA, `image::load_from_memory`) → the SAME `OsClipContent::Image` a
  screenshot or another app's copy answers — the decision tree runs unchanged (rule 2: the float,
  the oversized "Paste Image" question). Every failure path answers `None` (a copied .txt keeps the
  rules 3/4 fallback), never a panic. Non-Windows native: a copied file stays foreign text or
  nothing (unchanged); web untouched (the stub never reaches the probe — the wasm check is green).
  The pure helpers compile under `any(windows, test)` — the screenshots pattern — so the pick/decode
  contract is tested on every platform; the file-list READ is the wrapper's Windows-only half.
  REWORK SAME DAY (owner law: "unsafe is FORBIDDEN — write it into the rules, rework so it is not
  needed, and the program must not crash"): the probe's FIRST version hand-declared the
  user32/kernel32 FFI (the zero-new-crates design) — every Win32 call is an `unsafe` one, so the
  law killed that design. The probe moved onto the pinned `clipboard-win` 5.5 SAFE one-call
  wrapper (`get_clipboard(formats::FileList)` — open with 10 retries, read, close on drop; the
  first consumer draft hit E0425 `bytes` out of scope AND a generic-inference error the LINUX
  gate cannot see — the cfg(windows) half never compiles there; the `rustup target add
  x86_64-pc-windows-msvc` cross-check lane now runs on every cfg(windows) round). The law landed
  three ways: `#![forbid(unsafe_code)]` at the crate root (AGENTS.md "Repo facts"), a HARD
  rules.sh grep gate (comment-only lines stripped), and the CONTRIBUTING.md pointer for outside
  agents. The dependency went through the approval flow (declared in chat, swap on request):
  Windows-target-gated (`[target.'cfg(windows)'.dependencies]`), zero runtime libs, one tiny
  transitive dep (`error-code`); no-unsafe alternative does not exist for the CF_HDROP list
  (arboard has no file API, the official `windows` crate is unsafe calls).
- **Files:** `src/file_io/clipboard.rs` (+ the probe: the `file_list_image` cfg halves,
  `first_image_file`/`decode_image_file`, the SAFE `file_probe` module — the hand-declared
  `hdrop_probe` FFI and the `hdrop_paths` parser are REMOVED, the wrapper returns the paths),
  `src/file_io/clipboard/tests.rs` (−4: the hand-parser table tests go with the parser; +1
  pipeline test renamed/retargeted to pick→decode over a wrapper-shaped list),
  `src/app/clipboard.rs` (the rule-2 doc line names the copied file), `src/main.rs`
  (`#![forbid(unsafe_code)]`), `scripts/rules.sh` (HARD unsafe gate), `AGENTS.md` (the law),
  `CONTRIBUTING.md` (the outside-agents pointer), `SPEC.md` (§1: the arboard row + the
  clipboard-win row + the manifest block section; §3.13: the copied-FILE extension paragraph),
  `Cargo.toml` + `Cargo.lock` (clipboard-win 5.5 + error-code, Windows-gated),
  `DEBTS-verification.md` (V144 born), `TIMING.md`, `PROGRESS.md`.
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN 82 s hot — rules.sh HARD-green INCL. the
  new unsafe gate; fmt clean; clippy `-D warnings` (default + mcp + fill-bench); `cargo test
  --profile gates` 645 green (± mcp → 658; 1 ignored; −4 net — the hand-parser table tests left
  with the parser). The WASM check GREEN (0.8 s hot). The WINDOWS cross-check GREEN
  (`cargo check --target x86_64-pc-windows-msvc`, 0.2 s hot — the cfg(windows) probe compiles;
  the lane caught both the E0425 scope error and the generic-inference error the Linux gate
  cannot see). No GUI probe this round: the Windows clipboard's file-copy state cannot be
  reproduced headlessly (the wrapper read rides the owner's Windows pass, V144).
- **Owner-checks:** V144 born — the Windows pass (SPEC §3.9): copy a .png in Explorer → Ctrl+V
  floats it on the canvas (an oversized file opens the Paste Image question: Scale/Full/Cancel);
  copy a .txt (or any non-image file) → no paste with an empty in-app clipboard, the in-app piece
  with one; a file renamed .png→.txt does not paste (the extension gates the read); the token loop
  is untouched (V143's pass covers it).
- **Commit title:** `Fix: the Explorer-copied image file pastes via the SAFE clipboard-win CF_HDROP probe; unsafe banned project-wide (forbid + rules.sh + the Windows cross-check lane)`

### 2026-12-23 — `Feat:` the OS-clipboard bridge — the copy token, the OS-image paste and the "Paste Image" question (the F18 OS-interop half, owner request in chat)

- **What:** the owner's protocol, in full: Copy/Cut save the extract in-app AND write a random
  16-character alphanumeric TOKEN into the system clipboard (egui's `copy_text` — the pixels
  never leave the app; the token is remembered in `App::clipboard_token`, minted from the egui
  frame time + a process counter — no std::time on wasm). Paste (ALL THREE surfaces — the
  hotkey, the Edit menu, the Select panel — one decision entry) reads the OS clipboard through
  the arboard bridge (image first, then text) and decides: our token → the in-app piece floats;
  a decodable image → the image floats through the SAME pending-paste machinery; anything else
  (foreign text, unreadable formats, empty) → the in-app piece; unclear AND the in-app empty →
  a silent no-op. An OS image LARGER than the canvas opens the "Paste Image" modal — Scale to
  fit (Lanczos3 through the Resize machinery's `layers::rescale`, now re-exported `pub(crate)`)
  / Full size (the commit clips to the canvas — drag = crop-by-placement) / Cancel; the §3.9
  ladder stands down while it is open and a document reset clears it. Web: the bridge is a
  stub — every web paste is the "unclear" fallback, the pre-bridge behavior byte-identical.
  The arboard 3.7.0 dependency is the ALREADY-COMPILED eframe `clipboard` crate (its exact
  resolved version, egui-winit's own feature request) — the dependency graph gains ZERO crates.
- **Files:** `src/file_io/clipboard.rs` (NEW — the bridge + `pixmap_from_rgba_straight` + tests),
  `src/app/clipboard.rs` (NEW — the token, the decision, the receive path + tests),
  `src/app/dialogs.rs` (`paste_image_dialog` + `dialogs/tests/paste_image.rs` NEW),
  `src/app/selection/ops.rs` (the announce calls; `paste_clipboard` out, `seed_paste` in),
  `src/app/selection/tests.rs` (+1), `src/app.rs` (the three fields, the headless bridge off,
  the ladder gate), `src/app/input/hotkeys.rs`, `src/app/document.rs`, `src/layers.rs` +
  `src/layers/resize.rs` (the `rescale` re-export), `Cargo.toml` + `Cargo.lock`, `SPEC.md`
  (§3.9 row + §3.13 three bullets), `DEBTS-functional.md` (F18's OS half PAID),
  `DEBTS-verification.md` (V143 born), `TIMING.md`, `PROGRESS.md`.
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN 70 s hot — rules.sh HARD-green; fmt
  clean; clippy `-D warnings` (default + mcp + fill-bench); `cargo test --profile gates`
  641 green (mcp → 654; 1 ignored; +22 tests net). The wasm check GREEN (the wasm32 lane
  cold, 41 s — the bridge's cfg halves are web-facing). No GUI probe: the OS-clipboard half
  is untestable on bare Xvfb (no clipboard peer, no xdotool) — V143 carries the owner's
  hand pass; the decision tree, the token, the fit math, the conversion and the App routing
  ride the +22 unit tests.
- **Owner-checks:** V143 born — the Windows pass (SPEC §3.9): Copy in Paint.NET-land, Ctrl+V
  in russet (the image floats); Copy in russet, paste the token string elsewhere; a foreign
  text copy falls back to the in-app piece; a screenshot larger than the canvas opens the
  question (Scale/Full/Cancel paths).
- **Commit title:** `Feat: the OS-clipboard bridge — the copy token, the OS-image paste and the Paste Image question (the F18 OS-interop half, owner request in chat)`

### 2026-12-23 — `UX:` the transparency checker's LIGHT cells drop from #FFFFFF to #EEEEEE — the dark cells stay #CCCCCC (owner request in chat)

- **What:** the owner asked to soften the checker's contrast («белые клетки чуть темнее,
  тёмные не трогать»). The 2×2 tile's inline color list in `App::new` became the pure
  `checker_image()` helper (right above `impl App`): the LIGHT cells read `#EEEEEE`
  (238 per channel — slightly BELOW pure white, no longer glaring against the `#404040`
  backdrop), the DARK cells stay `#CCCCCC`; the diagonal layout, the ~16 screen px tile
  and the Nearest/Repeat options untouched. SPEC §3.4's colors clause amended in the
  same edit. +1 test (`the_checker_light_cells_read_below_white_and_the_dark_cells_stay`):
  the tile stays 2×2 on its diagonals, the shades are exactly #EEEEEE/#CCCCCC, the
  light cells sit below 255 and above the dark ones.
- **Files:** `src/app.rs`, `src/app/tests.rs` (+1), `SPEC.md` (§3.4),
  `DEBTS-verification.md` (V142 born), `TIMING.md`, `PROGRESS.md`.
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN 73 s hot — rules.sh HARD-green;
  fmt clean; clippy `-D warnings` (default + mcp + fill-bench); `cargo test --profile
  gates` 619 green (± mcp → 632; 1 ignored; +1 net). The wasm check not re-run (no
  web-facing code — the §Commands economy rule). The GUI lane: the checker probe GREEN
  (Xvfb, the mcp dev binary + `--tool eraser`, MCP `set_active_layer 0`, an xdotool drag
  across the mid-band: the x11grab frame's erased span reads ONLY #EEEEEE (211 px) and
  #CCCCCC (210 px), zero pure white, the unerased canvas stays #FFFFFF) + ALL
  visual_driver scenarios green through the real binary (15 checks).
- **Owner-checks:** V142 — the checker's look in the real app (erase on the Background;
  the softer contrast reads at every zoom).
- **Commit title:** `UX: the transparency checker's LIGHT cells drop from #FFFFFF to #EEEEEE — the dark cells stay #CCCCCC`

### 2026-12-23 — `Feat:` the Resize dialog's mode switch + the canvas-ratio buttons — the unverified Image-size (stretch) mode is disabled (F30) (owner requests in chat)

- **What:** the "Resize Canvas" dialog's top now carries TWO PADDED mode buttons (the
  2026-11-17 "Mode" radio row is gone): "Canvas size" and "Stretch image", each riding
  egui's `.selected` semantics — the chosen mode paints the selection fill, so it reads
  at a glance. "Stretch image" (the Image-size resampling mode) renders
  `enabled(false)`: the owner never verified the mode works («Image size я не проверял,
  я даже не знаю работает ли он, задизейблить») — the debt F30 born the same edit (a
  hand verification pass, then re-enable); the Image-mode body stays in the code,
  unreachable from the UI. Under the Width/Height fields: the seven canvas-ratio
  buttons /4 /3 /2 x1 x2 x3 x4 — each sets BOTH fields relative to the CURRENT canvas
  size in plain Rust integer math (division truncates — the owner's rounding call),
  clamped 1..=4096; every click recomputes from the canvas, not from the fields, and a
  same-frame two-field write keeps the Image-mode aspect lock out of the way. The pure
  helpers (`ratio_target`, `RATIO_BUTTONS`, `resize_mode_buttons`) carry the behavior;
  the headless-egui tests pin the selected/disabled visuals and the click semantics
  (the advancing-clock idiom — the fade-in quirk — was needed for the color asserts).
- **Files:** `src/app/dialogs.rs`; NEW `src/app/dialogs/tests/resize_ui.rs` (+ the
  `mod resize_ui;` line in `dialogs/tests.rs` — the rule-7 split, the parent hit ~300
  lines); SPEC §3.8 amended; DEBTS-functional F30 born; DEBTS-verification V141 born;
  TIMING.md; PROGRESS.md.
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN 68 s hot — rules.sh
  HARD-green; fmt clean; clippy `-D warnings` (default + mcp + fill-bench);
  `cargo test --profile gates` 618 green (± mcp → 631; 1 ignored; +4 net). The wasm
  check not re-run (no web-facing code — the §Commands economy rule). The GUI lane:
  the visual-driver scenarios ALL GREEN through the real mcp binary + an xdotool
  dialog probe (open via Canvas menu: the padded mode buttons + the ratio row + the
  anchor grid render; /4 → 200×150, then x2 → 1600×1200 recomputed FROM THE CANVAS;
  the Stretch-image click changed nothing).
- **Owner-checks:** V141 — the dialog's look and feel in the real app (the padding,
  the selected fill, the disabled gray, the ratio clicks' rhythm).
- **Commit title:** `Feat: the Resize dialog's mode switch and canvas-ratio buttons — the unverified Image-size mode is disabled (F30)`

### 2026-12-22 — `Fix:` the web build launches again — the startup prompt's wall-clock read moves INSIDE the Windows probe (owner report in chat)

- **What:** the owner's Firefox console showed the web build dying at launch: a panic "time not
  implemented on this platform" (`library/std/src/sys/time/unsupported.rs`) → the JS trap
  "Uncaught RuntimeError: unreachable executed" → eframe unsubscribed its 5 events and the page
  went dead before any UI. ROOT CAUSE: the §3.15 startup-prompt probe is Windows-only BY BODY
  (the `#[cfg(not(windows))]` stub answers None), but the shared call site in `App::new_with`
  passed `std::time::SystemTime::now()` as the probe's ARGUMENT — Rust evaluates arguments at
  the call site BEFORE the callee's body runs, and on wasm32-unknown-unknown std::time is
  unimplemented, so `SystemTime::now()` panicked there; the cfg'd stub half never protected the
  argument. THE FIX: `find_recent_screenshot()` takes NO clock argument — the wall-clock read
  lives INSIDE the Windows probe's body; the call site passes nothing; nothing on the web lane
  touches std::time any more. The pure `newest_recent_entry` keeps its injected `now` (the
  tests stay literal-time). +1 regression test (`the_non_windows_stub_answers_none_without_a_clock`,
  the non-Windows lanes — it cannot compile against the old signature). SPEC §3.15's web
  sentence amended; the full why lives in the `file_io/screenshots.rs` module doc.
- **Files:** `src/file_io/screenshots.rs` (the signature, the clock move, the doc), `src/app.rs`
  (the call site), `src/file_io/tests/screenshots.rs` (+1 test, the `now()` doc line), `SPEC.md`
  (§3.15), TIMING.md (+2 rows), DEBTS-verification.md (V140), PROGRESS.md (this entry + the
  snapshot + the stamp + the Log compaction — the 2026-12-22 Windows-lane and floating-paste
  entries moved to PROGRESS-archive.md verbatim; the Log's ORPHAN "Delete key" heading — its
  body was lost in an earlier compaction, the content lives in the snapshot row + git — dropped).
- **Dependencies:** none added, none changed.
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN (fmt, clippy default/mcp/fill-bench
  `-D warnings`, cargo test 614 default / 627 mcp, +1 test net, 1 ignored) — 61 s hot; the wasm
  check GREEN (`cargo check --target wasm32-unknown-unknown`, the wasm32 lane cold: 42 s after
  the component download — this change IS web-facing, the §Commands economy rule requires it);
  the grep proof: the only production `SystemTime::now()` left sits inside `#[cfg(windows)]`,
  and `fill_bench.rs`'s time calls compile only under `fill-bench` (never the web build).
- **Owner-checks:** V140 born (the browser pass: the page loads, no console panic, the app draws).
- **Commit title:** `Fix: the web launch crash — the startup prompt's clock read moves inside the Windows probe (a call-site SystemTime::now() argument panicked on wasm)`
### 2026-12-22 — `Feat:` the Text entry breaks lines on Ctrl/Shift/Alt+Enter and drags its anchor with a held press (owner requests in chat)

- **What:** two owner asks. (1) The entry field is a MULTILINE editor: Enter under ANY of
  Ctrl/Shift/Alt inserts a line break at the field's cursor instead of committing; a bare
  Enter (or Place) commits as before. The key event's OWN modifier state decides
  (`plan_enter` scans the public `i.events` — the TextEdit never consumes key events), the
  widget's `return_key` is DISABLED (`.return_key(None)`: the singleline default would
  surrender focus, the multiline default would break on the commit key too), the breaks
  insert through the public `TextEditState` cursor (`insert_line_break` maps the
  char-index cursor into bytes; key repeats stack breaks); the commit rasterizes the whole
  buffer (`rasterize_text` already breaks rows at the explicit `\n`) and the preview
  renders the same breaks. (2) The anchor is NOT click-only: while the press that started
  it stays HELD, the anchor follows the pointer every frame (hover-independent, clamped
  into the canvas rect — `clamp_anchor`; the Text window follows via the reposition flag),
  the release keeps the drop point, a plain click still places at the click point. Hints
  updated (the window's weak lines + the Tools panel's Text hints).
- **Files:** `src/app/text_tool.rs` (both features + the helpers), `src/app/text_tool/tests.rs`
  + NEW `src/app/text_tool/tests/{common,placement,enter}.rs` (the topic split per rule 7;
  +7 tests, 10 in the module), `src/app/windows/settings_panel.rs` (the Text hint line),
  `scripts/visual_driver.py` (`layers_independent` is two-layer-aware — see below),
  `SPEC.md` (§3.2 grew the Text-entry paragraph), `docs/agents/egui-quirks.md` (the
  TextEdit/Enter fact), `TIMING.md`, `DEBTS-verification.md` (V139), PROGRESS.md (this entry).
- **Note:** the standard driver run FAILED at `layers_independent` BEFORE any fix — a
  PRE-EXISTING staleness: the scenario still encoded the ONE-layer startup's index
  arithmetic (its `set_active 0` = the drawing layer) while the two-layer round (master
  HEAD) made index 0 the Background; the MCP surface itself works per the promise (a state
  probe verified the layer list + the tree switching). The scenario is two-layer-aware
  now; all three scenarios green.
- **Dependencies:** none added, none changed.
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN (fmt, clippy default/mcp/fill-bench
  `-D warnings`, cargo test 613 default / 626 mcp, +7 tests net, 1 ignored); the wasm check
  not re-run (no web-facing code — the §Commands economy rule); the Xvfb GUI pass GREEN
  through the real mcp binary TWICE — the standard `visual_driver.py` run (15 checks, all
  three scenarios) + a REAL-input probe (xdotool, window focus per the SANDBOX trap 11:
  Shift+Enter committed TWO rows on the canvas as distinct ink bands, a held press dragged
  the anchor, the release committed at the moved position with the original spot empty —
  3 checks; the probe script lives OUTSIDE the repo).
- **Owner-checks:** V139 born (the Windows click-through of both behaviors).
- **Commit title:** `Feat: the Text entry breaks lines on Ctrl/Shift/Alt+Enter and drags its anchor with a held press (owner requests in chat)`
## older entries live in PROGRESS-archive.md (compacted EIGHTEEN times 2026-12-15..23;
## the eighteenth moved the 2026-12-22 two-layer-startup entry; the seventeenth moved
## the 2026-12-22 Windows-lane + floating-paste entries and dropped the Log's orphan
## Delete-key heading — its body was lost in an earlier compaction; the content lives
## in the snapshot row + the git commit).

### 2026-12-22 — `Feat:` the new-document stack starts with TWO layers — the white "Background" below, the transparent ACTIVE "Layer 1" above (owner request in chat)

- **What:** `LayerStack::new` (the app-open and New shared constructor) builds TWO layers: index 0 "Background" filled WHITE (the §3.8 white New canvas, the 2026-11-13 white promise kept at the bottom) and index 1 "Layer 1" fully TRANSPARENT and ACTIVE — the first stroke lands on its own layer while the canvas still reads white. The Start roots take ids 1/2/3, `next_node_id` starts at 4, `next_layer_number` stays 2 (the next add is "Layer 2"). Open (`with_root`) and the startup prompt keep ONE layer — the loaded picture. SPEC §3.6 + §3.7 (New) + §3.12 (`--canvas-size`) amended in the same edit.
- **Files:** `src/layers.rs` (the constructor), `src/app/document.rs` + `src/app.rs` (the comments), `SPEC.md`; tests to the new promise: `layers/tests.rs` (the new-stack test rewritten; the ids/active/duplicate/move/add-remove flows), `layers/tests/{anchor,resize}.rs` (the fit/crop reads follow the ACTIVE layer), `app/launch/tests.rs` (the NEW startup-structure test + the every-argument asserts), `app/selection/tests.rs`, `app/input/tests/{fill_clipping,key_events,f2_rename}.rs`, `app/preview/tests/{wet,line_edit}.rs`, `app/camera/tests/*` (the layer_nodes reads follow the active layer; the touch_baseline tuple's active-index field), `app/layers_window/tests/*` (the row indices shift by the Background row).
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN (fmt, clippy default/mcp/fill-bench `-D warnings`, cargo test 606 default / 619 mcp, +1 test net, 1 ignored); the Xvfb GUI pass GREEN through the real mcp binary — an MCP startup probe (8 checks: two layers, the names, visible, active=1, the white composite, the stroke lands on Layer 1, the Background untouched) + an x11grab frame eyeballed (the Layers window: "Layer 1" selected with the checker thumb above the white-thumbed "Background", "Canvas size: 800 × 600").
- **Owner-checks:** V138 born (the Windows click-through of the two-layer startup).
- **Commit title:** `Feat: the new-document stack starts with two layers — the white Background below and the transparent, ACTIVE Layer 1 above (owner request in chat)`

### 2026-12-22 — `Build:` the Windows release lane — GitHub Actions packs the x64 exe into Russet-windows-x64.zip on a prerelease (owner request in chat)

- **What:** the owner's ask — a GitHub Actions RELEASE build for Windows, the macOS lane's shape
  (`.github/workflows/macos.yml`) mirrored. NEW `.github/workflows/windows.yml` ("Windows builds",
  manual `workflow_dispatch`, the owner-approved build-tooling change): a windows-latest runner,
  the pinned 1.99.1 (rust-toolchain.toml installs it on the first cargo command) → the unit tests
  first (`--profile gates`, fail fast) → `cargo build --release` (the fat-LTO x64 exe; build.rs
  embeds the .ico icon resource — rc.exe ships with the runner's VS Build Tools) → the `--help`
  smoke (prints and exits without a window) → the zip (russet.exe + INSTALL.txt, Compress-Archive
  — no Info-ZIP `zip` in the runner's Git Bash) → a prerelease via `gh release create` (tag
  `windows-YYYYMMDD-runN`; "create_release" off = artifacts-only dry run). The exe is UNSIGNED:
  SmartScreen's "Windows protected your PC" clears via More info → Run anyway — in the release
  notes AND the INSTALL.txt (the macOS lane's Gatekeeper situation mirrored; a code-signing
  certificate stays out of scope). SPEC §8 grew the lane paragraph; README.md's Windows section
  grew the prebuilt-zip note (the macOS section's pattern). NO Rust changes, no new dependencies;
  §6 untouched — Windows native was never out of scope (the owner's daily platform, §8 already
  documents `cargo build --release`).
- **Files:** `.github/workflows/windows.yml` (NEW — the release lane), `SPEC.md` (§8), `README.md`
  (the Windows section), PROGRESS.md (this entry + the snapshot + the stamp + the Log compaction —
  the 2026-12-21 startup-prompt entry moved to PROGRESS-archive.md verbatim),
  DEBTS-verification.md (V137 born).
- **Dependencies:** none added, none changed.
- **Verified:** full gate green (`bash scripts/verify.sh`: HARD rules green, fmt clean, clippy
  default/mcp/fill-bench `-D warnings`, cargo test **605 default / 618 mcp**, +0 tests, 1 ignored)
  — 56 s hot; no command crossed the ~1-minute TIMING bar. The workflow YAML parse-checked and the
  staging script (version/SHA extraction + the heredoc) dry-run locally; the lane itself verifies
  only through its first GitHub run — V137 born. The wasm check not re-run (no web-facing code —
  the §Commands economy rule).
- **Owner-checks:** V137 born — run the lane once on GitHub (Actions → Windows builds → Run
  workflow; master only), download Russet-windows-x64.zip on Windows, launch (SmartScreen → More
  info → Run anyway), check the icon and the basics; optionally the dry-run variant (no release).
- **Commit title:** `Build: the Windows release lane — CI packs the x64 exe into Russet-windows-x64.zip`


### 2026-12-22 — `Feat:` the paste floats first — Ctrl+V / the Edit menu / the Select panel seed the pending paste; the piece hovers above the canvas until the user places it (owner request in chat; the DEBTS-functional F18 drag-after-paste half)

- **What:** the owner's ask — "не сразу вставлять, а дать сначала переместить куда хочет". Paste (ONE shared op:
  `paste_clipboard`, all three surfaces) no longer stamps: it SEEDS `App::paste_drag` — the clipboard's piece floats
  ABOVE the canvas as the move overlay's contract (a Foreground painter + the piece's dashed rect ants), seeded at the
  old stamp position (viewport-centered, canvas-clamped); NOTHING stamped, no node, no Tool Log row. While the piece
  waits, the canvas input belongs to the paste (the per-tool dispatch stands down — the modal contract: the click that
  resolves the piece never also starts a stroke/region/text gesture) and the hotkey ladder's GLOBAL Esc stands down
  (the paste handler consumes its Esc first: the piece is discarded, the selection stays). COMMIT paths: a drag's
  release (press inside the piece → the move's integer-offset overlay ride — the layer is never written mid-drag; a
  same-frame press+release accepts in place), any canvas press (inside = accept in place, outside = accept where it
  floats — the Paint.NET commit-on-outside-click), Enter (the keyboard path; the wants-keyboard + §3.15 prompt gates).
  The commit: the lazy-fit draw gate, the stamp (the layer's ONLY write), the bounds-only composite/texture sync, the
  selection = the pasted rect clipped to the canvas (the move's off-canvas rule), ONE `paste` node, the Tool Log
  "Paste"; a FULLY-off-canvas drop places nothing and falls back to the cancel's semantics. CANCEL: Esc, a pan, a tool
  switch, a document reset, a resize, a crop, a canvas-tree move, a touch takeover — a PURE STATE DROP (the piece never
  touched a pixel; no node, no row, the selection and the clipboard untouched). A re-paste while pending RESTARTS at
  the seed (the Paint.NET re-paste); a paste under a live canvas gesture is a silent no-op (the Select All rule — the
  pending would freeze the gesture's per-frame dispatch); the clipboard SURVIVES everything; the cursor shows the MOVE
  arrow over the piece (the per-tool cursor logic stands down). SPEC §3.9's combo row grew the seed note; §3.13 grew
  the "Paste floats first" bullet; the parent selection.rs doc's "paste stamps immediately" line retired; DEBTS
  F18: the floating half PAID, the OS-clipboard interop half stays.
- **Files:** `src/app/selection.rs` (the `PasteDrag` type + the module docs), `src/app/selection/paste_drag.rs` (NEW —
  the frame handler, the commit, the cancel, the hit test), `src/app/selection/ops.rs` (`paste_clipboard` as the seed),
  `src/app/selection/overlay.rs` (`draw_paste_overlay` + `paste_overlay_rect`), `src/app.rs` (the field + init, the
  dispatch gate, the draw call, the cursor block, the cancel sites), `src/app/input/hotkeys.rs` (the Esc guard + the
  seed note), `src/app/document.rs` + `src/app/input/touch_takeover.rs` (the cancel sites), tests: `src/app/selection/
  tests.rs` (+9 — the seed/cancel/commit/off-canvas-clip/restart/texture/no-clipboard/gesture-wait rounds; the round-
  trip and translucent rounds updated to the commit flow), `src/app/input/tests/key_events.rs` (+1 the Ctrl+V ladder
  seed; the dedicated-twin round reworded to the pending invariants), SPEC.md, SANDBOX.md (pitfall 14), TIMING.md
  (+2 rows), PROGRESS.md (this entry + the snapshot + the stamp), DEBTS-verification.md (V136 born), DEBTS-functional.md (F18).
- **Dependencies:** none added, none changed.
- **Verified:** full gate green (`bash scripts/verify.sh`: HARD rules green, fmt clean, clippy default/mcp/fill-bench
  `-D warnings`, cargo test **605 default / 618 mcp**, +10 tests net, 1 ignored) — 55 s first pass / 40 s final (the
  gates lane hot). The Xvfb visual-driver pass: the NEW floating-paste probe — 14 checks ALL GREEN through the real
  mcp binary: the blob lands, the cut erases + records, the piece FLOATS (the screen shows it at the viewport center
  while the canvas snapshot stays white and no paste node exists), the drag commits at the destination (the ink bbox
  within ±8 px of the commanded delta), ONE paste node, a second paste dies on Esc with nothing changed. SANDBOX.md
  pitfall 14 records the round's three probe traps (the coalescing pointer sequence needs sleeps between the calls;
  the ✕ root cursor pollutes dark-pixel scans; the snapshot checks must ride the ALPHA channel). An ad-hoc
  `cargo test --features mcp` outside the gate stalled after its green summary twice — the SANDBOX pitfall 10 pipe
  (no `< /dev/null`); verify.sh itself never stalled. The wasm check NOT re-run (no web-facing code — the §Commands
  economy rule).
- **Owner-checks:** V136 born — the human pass on Windows (SPEC §3.13): Cut a piece, Ctrl+V — the piece floats at the
  viewport center (the piece + the ants, the canvas under it unchanged); drag it — the release stamps there (ONE
  "paste" tree row, the ants now around the pasted rect); a plain click accepts it where it floats; Enter accepts in
  place; Esc discards (nothing stamped, no node, the selection stays); a re-paste restarts the piece at the center;
  the piece stays visible PAST the canvas bounds while floating; Ctrl+S mid-float encodes no piece; the brush cannot
  paint while the piece waits (the modal contract) but paints right after the commit.
- **Commit title:** `Feat: the paste floats first — Ctrl+V seeds the pending paste, the piece hovers until the user places it (the F18 drag-after-paste half, owner request in chat)`


### 2026-12-21 — `Feat:` the startup prompt asks "Edit last screenshot?" — a screenshot written within the last minute offers itself for editing at app open (the Windows folder probe; Enter=Yes, Esc=No; debts F29 the Linux/macOS reach + F28 the Bezier optimization born, owner request in chat)

- **What:** the owner's two asks landed together. (1) The §3.15 STARTUP PROMPT: if an image file
  (the §3.7 Open extensions) was written within the last minute in the known Windows screenshot
  folders (`%USERPROFILE%\Pictures\Screenshots` + the OneDrive redirect), the app opens with ONE
  modal — "Edit last screenshot?" (the owner's shortest-readable wording), Yes/No per the §3.7
  convention (Yes rightmost), the YES button holds the ONE-TIME default focus so ENTER = Yes and
  ESC = No (the ✕ close counts as No — the prompt is one-shot). Yes opens the shot through the Open
  machinery (`file_io::open_image_at` — the file task's worker-thread decode — then
  `apply_loaded`); the probe runs ONCE in `App::new_with` (the newest fresh file wins; the
  boundary is inclusive; a future mtime saturates to fresh; Windows ONLY — the non-Windows stub
  answers None, debt F29; clipboard-only shots are invisible — a Windows clipboard API would be a
  dependency ask). While the prompt is open the §3.9 hotkey ladder stands down COMPLETELY (the
  modal owns Enter/Esc even with the focus lost). (2) The DEBTS: F28 (the Bezier line drawing
  optimization — the owner-parked intent, no symptom/metric/approach given yet) and F29 (the
  prompt's Linux/macOS reach), born in this same edit; V134 (the Windows human pass) born in
  DEBTS-verification.md. SPEC §3.15 added + the §6 exception recorded.
- **Files:** `src/file_io/screenshots.rs` (NEW — the probe + the pure decision helpers,
  `any(windows, test)`-gated), `src/file_io.rs` (`open_image_at` — the known-path decode on the
  existing task pattern — + the shared `decode_image_file` + the re-exports), `src/app.rs` (the
  `startup_prompt`/`startup_prompt_focus_done` fields, the probe in `new_with` — the test
  constructors skip it, the dialog call in `ui`, the module-map line), `src/app/dialogs.rs` (the
  prompt modal + `dialog_button_row_focused` — `dialog_button_row` delegates, all callers
  unchanged), `src/app/document.rs` (`open_startup_prompt` — the platform cfg glue in the document
  home), `src/app/input/hotkeys.rs` (the stand-down gate), SPEC.md, DEBTS-functional.md (F28/F29),
  DEBTS-verification.md (V134), TIMING.md (+4 cold/hot rows), PROGRESS.md (this entry + the
  snapshot + the stamp + the Log compaction — the 2026-12-18 opacity-fix entry moved to
  PROGRESS-archive.md verbatim). Tests: `file_io/tests/screenshots.rs` (NEW, +7: the window,
  boundary, freshest-wins, future-mtime and candidate-set decisions — literal times),
  `app/tests/startup_prompt.rs` (NEW, +5: the hotkey stand-down + its control, the first-frame Yes
  focus, Esc=No, Enter=Yes — through headless passes).
- **Dependencies:** none added, none changed (the probe is plain `std::fs` — no approval-flow
  round needed).
- **Verified:** full gate green (`bash scripts/verify.sh`: HARD rules green, fmt clean, clippy
  default/mcp/fill-bench `-D warnings`, cargo test **592 default / 605 mcp**, +12 tests net, 1
  ignored) — 42 s hot; `cargo check --target wasm32-unknown-unknown` green (the wasm stub of the
  Yes path compiles). The Xvfb visual-driver pass NOT re-run (no canvas/preview behavior touched —
  the prompt is startup-only).
- **Owner-checks:** V134 born — the human pass on Windows: the fresh-shot launch asks (the modal
  centered, Yes focused), Enter opens (the file's name in the title, no dirty star), Esc/✕/No
  decline, an older-than-a-minute shot never asks, no §3.9 hotkey fires while the modal is open,
  the newest of several fresh shots wins.
- **Commit title:** `Feat: the startup prompt asks "Edit last screenshot?" — a screenshot written within the last minute (the Windows folder probe) offers itself for editing at app open, Enter=Yes/Esc=No; the Linux/macOS reach and the Bezier optimization recorded as debts F29/F28`

### 2026-12-18 — `Feat:` layer duplication — the toolbar's "Dup" button copies the ACTIVE layer right above itself, the clone's history is its OWN fresh Start root at the clone point (no tree cloning, no shared nodes, owner request in chat)

- **What:** the Layers window's bottom toolbar gains "Dup" (right after `+`; a short WORD for
  now, no icon yet — the "Duplicate layer" tooltip names it, owner's wording). It duplicates the
  ACTIVE layer: the copy lands directly ABOVE its original (one step later in the composite),
  takes the active slot, and carries the original's CURRENT state — pixels, plane position,
  visibility, opacity; the name is "<name> copy" (the "Layer N" numbering stays for added
  layers); ONE "Layer duplicated" Tool Log row; composite re-blend + dirty. THE HISTORY IS NOT
  CLONED (the owner's rule): the copy's tree is ONE fresh Start root BEGUN at the clone point —
  a deep copy of the original's HEAD-node snapshot (its own bytes, its own document-wide node
  id, the head's placement as the root's `pos`; `LayerTree::new_at` is the new constructor,
  `new` delegates at (0,0)). Clone and original keep PERSONAL nodes — no `TreeNode`/snapshot is
  shared — so a future node-edit feature changes either side without the other ever moving.
  Out-of-range indices are refused (`None`), no panic.
- **Files:** `src/history_tree.rs` (`LayerTree::new_at`), `src/layers.rs`
  (`LayerStack::duplicate_layer` + the module doc), `src/app/layers_window.rs`
  (`LayerRequest::duplicate`), `src/app/layers_window/toolbar.rs` (the "Dup" button,
  `App::duplicate_layer`, the module doc), `SPEC.md` §3.6 (the duplication bullet),
  DEBTS-verification.md (V132), TIMING.md (+2 rows), PROGRESS.md (this entry + the snapshot +
  the stamp). Tests (+3): `layers/tests.rs` (+2: the clone-point copy with its own Start root /
  the mutual independence of the two trees), `app/layers_window/tests/toolbar.rs` (+1: the
  request copies the active layer above itself, carries the display state, logs ONE row,
  refuses out-of-range). No files added or removed.
- **Dependencies:** none added, none changed.
- **Verified:** full gate green (`bash scripts/verify.sh`: HARD rules green, fmt clean, clippy
  default/mcp/fill-bench `-D warnings` clean, cargo test **572 default / 585 mcp**, +3 tests,
  1 ignored) — 51 s hot; the SANDBOX.md Xvfb rider: ALL VISUAL-DRIVER SCENARIOS GREEN through
  the real mcp binary, and an x11grab frame shows the toolbar reading `+ | Dup | × | ▲ | ▼`
  (no xdotool in this sandbox — the click path itself is the toolbar request test's).
- **Owner-checks:** V132 born — the human pass on Windows: the Dup look/tooltip, the copy above
  the original with the carried pixels/opacity/visibility, the clone's Start-root-only tree,
  the two trees' mutual independence.
- **Commit title:** `Feat: layer duplication — the Layers toolbar's Dup copies the active layer above itself, its history a fresh Start root at the clone point (own nodes, no tree cloning)`

### 2026-12-18 — `Fix:` the in-flight Line/Shape preview draws at the ACTIVE layer's opacity — the pending ink shows the transparency the committed pixels will (the slider's follow-up, owner request in chat)

- **What:** the preview-then-commit gestures (the straight/curve/Bezier line, the shape) drew their
  pending paint at FULL opacity over a dimmed layer — the ink jumped at the release. The overlay's
  texture draws now carry a tint: `App::preview_tint` = `layers::display_alpha(active.opacity())`
  (the composite's own display alpha `(255·op + 50)/100` — same integer law, premultiplied invariant
  survives), applied to the per-frame scratch AND the frozen multi-calque textures (egui's tint is a
  component-wise vec4 multiply), so the in-flight ink shows the layer's transparency live; 100 =
  byte-exact former WHITE (the default untouched), 0 hides the pending paint like the composite
  hides the layer; read live every frame. The affordances (anchors, handle guides, diameter guides)
  stay full-color; the freehand wet path was already exact. RESIDUAL → **F27** (born, canonical home
  DEBTS-functional.md): over the canvas view's DARK checker squares the pending ink sits ≤ ~12/255
  lighter than the committed look at mid opacities (the overlay's alpha blend lets the layer's dimmed
  content beneath the footprint show through; over light squares byte-identical — measured in the Xvfb
  probe; the tint path is mathematically incapable of exactness over non-white backdrops — the exact
  display is the wet-display integration, owner-gated).
- **Files:** `src/layers/composite.rs` (`display_alpha`), `src/layers.rs` (the re-export),
  `src/app/preview/overlay.rs` (`App::preview_tint` + the scratch tint + the module doc),
  `src/app/preview/layers.rs` (the frozen layers' tint), `SPEC.md` §3.5 (the rasterizer bullet grows
  the tint law), DEBTS-verification.md (V131), DEBTS-functional.md (F27), TIMING.md (+2 rows, 2
  dropped), PROGRESS.md (this entry + the snapshot + the stamp + the Log compaction — three 2026-12-17
  entries moved to PROGRESS-archive.md verbatim). Tests: `layers/tests/composite.rs` (+1: display_alpha
  pinned against the composite's own output), `app/preview/tests/tint.rs` (NEW, +2: the tint follows
  the ACTIVE layer's opacity, a non-active layer's never tints), `app/preview/tests.rs` (the mod).
- **Dependencies:** none added, none changed.
- **Verified:** full gate green (`bash scripts/verify.sh`: HARD rules green, fmt clean, clippy
  default/mcp/fill-bench `-D warnings` clean, cargo test **569 default / 582 mcp**, +3 tests, 1
  ignored) — 50 s hot; the SANDBOX.md Xvfb rider: ALL VISUAL-DRIVER SCENARIOS GREEN through the real
  mcp binary + a scripted xdotool probe (a committed line, the slider to ~61, a second line held
  mid-drag, the released frame): pending and committed ink read the same bytes at the same points
  (99/99 over the light checker squares; 91→79 over the dark ones = the F27 residual; the old
  mid-drag look was full-black 0; the white start dot mid-drag is the anchor affordance).
- **Owner-checks:** V131 born — the human pass on Windows (the pending ink shows the layer's
  transparency live; the release pops at most the F27 residual; the affordances stay full-color;
  opacity 100 unchanged).
- **Commit title:** `Fix: the in-flight Line/Shape preview draws at the active layer's opacity — the pending ink shows the transparency the committed pixels will`

### 2026-12-17 — `Feat:` the still-drawable layer row reads a SECONDARY highlight — while the canvas-size pseudo-row holds the selection the paint-active row paints a dimmed selection tint, so the drawable state stays visible (owner request in chat)

- **What:** the 2026-12-17 selection round made the exclusive selection leave the paint-ACTIVE layer's row PLAIN while the pseudo-row held the highlight — the owner noticed the still-drawable state became INVISIBLE ("когда мы выбираем псевдослой у нас всё ещё активен последний выбранный слой на котором мы можем рисовать... давай сделаем его явно видимым... но нужно сделать это другим цветом, каким нибудь второстепенным цветом"). The active row now paints the SECONDARY still-drawable fill while the pseudo-row holds the selection: `row_paint::drawable_row_fill` — the theme's own selection fill at HALF its alpha (pure helper, tested against both themes' egui defaults). The color rides the theme (no hand-picked constant to carry through a selection/theme change), reads as the same hue family's secondary weight, and stays visible in BOTH themes — egui's selection fills are opaque, so the halved one lands as a tinted strip against the plain window fill (dark: the teal over gray 27; light: the light blue over gray 248) and keeps its distance from the dragged row's pressed gray (55/212) and the window fill. The pseudo-row itself keeps the PRIMARY fill, so the two highlights never read as the same state; the exclusivity contract (V127) is otherwise untouched. Mechanics: the call site passes the HONEST activeness again (`index == active` — the `&& !self.canvas_row_selected` mask is gone); `layer_row` decides the fill — the secondary tint while `canvas_row_selected` (the active row being dragged keeps the active-row fill priority, as before: the secondary tint wins over the pressed gray), the primary fill normally, the pressed gray for a non-active dragged row, the window fill elsewhere; the thumbnail's corner cutters ride `row_fill` (they blend into the secondary tint on the drawable row). The still-drawable layer's behavior is unchanged: drawing keeps writing it, the toolbar keeps acting on it, F2 stays a no-op while the pseudo-row holds the selection.
- **Files:** src/app/layers_window/row_paint.rs (+`drawable_row_fill`, the fill branch, the module + canvas-row docs), src/app/layers_window.rs (the honest call site + the module doc), src/app.rs (the `canvas_row_selected` field doc), src/app/layers_window/tests.rs (+the topic declaration), src/app/layers_window/tests/canvas_row_drawable_fill.rs (NEW, +2: the pure halving test, the headless UI pass — before/after the pseudo-row click/after the layer click, counting the primary and secondary fill rects through the shared collector), src/app/layers_window/tests/common.rs (+`count_rect_fills` moved in from the selection topic), src/app/layers_window/tests/canvas_row_selection.rs (its three private collectors slimmed to one wrapper over the shared one — the file was AT the 300-line guard), SPEC.md (§3.6 selection paragraph amended), DEBTS-verification.md (V129 born), PROGRESS.md (this entry + the snapshot + the stamp).
- **Dependencies:** none added, none changed.
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN (rules + fmt + clippy default/mcp/fill-bench + cargo test 559 default / 572 mcp, +2 tests, 1 ignored); the SANDBOX.md Xvfb lane: ALL VISUAL-DRIVER SCENARIOS GREEN through the real mcp binary (the scenarios' layer-tree behavior untouched; the new paint rides the unit-tested headless passes).
- **Owner-checks:** V129 born (the Windows click-through, the agent's decisions enumerated — the half-alpha choice above all).
- **Commit title:** `Feat: the still-drawable layer row reads a SECONDARY highlight — while the canvas-size pseudo-row holds the selection the paint-active row paints a dimmed selection tint, so the drawable state stays visible`

### 2026-12-17 — `Fix:` the History Tree's horizontal scroll — the pins jump only vertically and tend left, a wider graph snaps back left, the floating thumb never covers the bottom node (owner report in chat)

- **What:** (1) THE SHIFT-RIGHT BUG: egui's `Response::scroll_to_me_animation` applies ONE align to BOTH scroll axes, so every Pin::End in the default top-down direction (Align::Max) threw the viewport hard right, past the node dots, on every switch/clone/reset — the owner's "всё сдвинуто вправо и не видно точек узлов". The pins now ride `Ui::scroll_to_rect_animation` with a target rect built by the pure `paint.rs::pin_target_rect`: the X range spans the VIEWPORT width inset by the item spacing (the inset cancels egui's own spacing term), so the horizontal delta lands at offset 0 — TEND LEFT (owner request: "по умолчанию скролл должен стремится влево… но только если точки узлов слева") — while Y lands exactly where the old align did: a node row's top at the viewport top, and on End pins the tree's TRUE end (the old Align::Max aimed the HEAD row's bottom, which sits above the end whenever a redo chain hangs below the head — the pin and the `at_end` bookkeeping now agree, and `stick_to_bottom` re-engages). (2) THE THUMB-OVER-NODE BUG: egui paints floating scrollbars ON TOP of the content, so with the horizontal bar visible its thumb covered the bottom-most node — `paint_graph` now appends a trailing spacer of exactly the bar's covered zone (`floating_bar_zone` = `bar_outer_margin + bar_width`; 10 pt on egui's floating defaults) whenever the graph overflows the viewport — the SAME condition egui's own bar visibility uses (`needs_bottom_reserve`, the ceiled viewport width vs the content) — working in both reading directions (the content's bottom edge is the last allocated row either way); with the y auto-shrink the window simply grows the pad. (3) TEND LEFT ON GROWTH: when the content paints WIDER than the last frame (`paint_graph` now returns its content width; `content_grew` keeps half a point of jitter slack), the next frame snaps the horizontal scroll to the left edge (`TreeView::snap_x_left` one-shot → the builder's `horizontal_scroll_offset(0)` — always valid, no clamp, no blank frame); a pin frame skips the flag (already reset by the pin's own X landing); the user's own horizontal position survives when nothing grows; the width baseline clears on every wholesale swap (subject/layer switches, New/Open). (4) THE OWNER'S MARK lives in the code (paint.rs pin note + tree_window.rs snap note): when a right-dots layout ever lands, the tend-left defaults and the X landing must follow the dots. (5) THE DELIVERY MODE-COMPARE GUARD: this sandbox's umask (002, group-writable) turned `git archive | tar -xf`'s extracted modes 644 → 664 and failed the patched-base mode-compare on CONTENT-UNCHANGED files — `scripts/deliver.sh` pins its own `umask 022` (the same family as the 2026-12-07 mode-churn report; the compares are deterministic on any machine now).
- **Files:** src/app/tree_window.rs (TreeView +snap_x_left/+prev_content_width, the width-growth snap + the builder, the swap clears, `content_grew`, the module doc), src/app/tree_window/paint.rs (`floating_bar_zone`, `needs_bottom_reserve`, `pin_target_rect`, the bottom reserve, the pin rewire off `scroll_to_me_animation`, `paint_graph` returning the content width, the module doc), src/app/tree_window/paint/tests.rs (+5: the reserve condition, the bar zone, the REAL-path reserve probe, the pin-rect pair), src/app/tree_window/tests.rs (+2: `content_grew`, the settle-geometry flip test reading the painted text positions), scripts/deliver.sh (+the umask 022 guard, clause (5)), TIMING.md, DEBTS-verification.md (V128 born), PROGRESS.md (this entry + the snapshot + the stamp).
- **Dependencies:** none added, none changed.
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN (rules + fmt + clippy default/mcp/fill-bench + cargo test 557 default / 570 mcp, +7 tests, 1 ignored); the SANDBOX.md Xvfb lane: ALL VISUAL-DRIVER SCENARIOS GREEN through the real mcp binary (the tree windows render; the scenarios' tree-layout dumps unchanged).
- **Owner-checks:** V128 born (the Windows click-through, the agent's decisions enumerated).
- **Commit title:** `Fix: the History Tree's horizontal scroll — the pins jump only vertically and tend left, a wider graph snaps back left, the floating thumb reserves its zone so it never covers the bottom node`

### 2026-12-17 — `Feat:` the canvas-size pseudo-row is SELECTABLE — a single LMB click highlights it like a layer, hands the MAIN History Tree window to the canvas's resize-only tree and retargets undo/redo to the canvas tree (owner request in chat)

- **What:** (1) the pinned row's single left-click SELECTS it (`App::canvas_row_selected`, `LayerRequest::select_canvas` → `App::select_canvas_row`): the SAME selection fill the active row paints, the selection EXCLUSIVE (the active layer's row loses the fill while the row holds it); the paint-ACTIVE layer deliberately untouched — drawing keeps writing it, the toolbar keeps acting on it, the MCP tools never see the selection; any layer-row click hands the selection back (`switch_active_layer` clears it — add/delete route through it too); F2 is a silent no-op while the row holds it. (2) The MAIN History Tree window's SUBJECT follows the selection (the main window's subject is dynamic now): the canvas's resize-only tree ("Canvas: W × H") while the row holds it, back to the active layer's graph on a layer click; clones keep their own subjects; a closed main window is retargeted, not auto-opened; New/Open reset the subject + the flag (`reset_tree_views`). (3) Undo/redo (Ctrl+Z/Y/Shift+Z, the Edit menu, Mouse4/Mouse5) follow the selection (`can_undo_now`/`can_redo_now` gates; the branch inside `undo`/`redo`): while the row holds it they step the CANVAS tree (`layers::canvas_undo/redo/can_*` wrappers) — the head moves one resize node, the size AND placement follow (`canvas_head_moved`, the shared follow-up of jump/removal/undo), NO layer's pixels or tree ever move. (4) BUG FIX found by the Xvfb pass: canvas-subject tree windows read their ROW nodes through the ACTIVE layer's tree — every row degraded to the "action" fallback (no "start", no resize summary, no node-aware hover); `paint_graph` now takes the subject and reads the canvas tree for canvas windows.
- **Files:** src/layers.rs (+canvas undo/redo wrappers + the resize test), src/app.rs (field, the undo/redo branch + gates, canvas_head_moved), src/app/tree_window.rs (select_canvas_row, the switch/reset follow, the paint_graph call), src/app/tree_window/paint.rs (subject-aware node lookups, the +rows test), src/app/layers_window.rs + row_paint.rs + toolbar.rs (the request, the fill, the click, the highlight), src/app/input/hotkeys.rs (gates + F2), src/app/menu.rs, src/app/mouse_side.rs (gates), src/app/layers_window/tests/{canvas_row_menu (updated), canvas_row_selection NEW}, SPEC.md (§3.1/§3.6/§3.9), DEBTS-verification.md (V127 born, V124 amended), TIMING.md, PROGRESS.md (this entry + the snapshot + the stamp).
- **Dependencies:** none added, none changed.
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN (rules + fmt + clippy default/mcp/fill-bench + cargo test 550 default / 563 mcp, +5 tests, 1 ignored); the SANDBOX.md Xvfb lane: ALL VISUAL-DRIVER SCENARIOS GREEN + an xdotool pass — the click moved the highlight onto the pinned row (the layer row lost it), the main tree window turned to "Canvas: 800 × 600", the double-click opened the dialog (the grid, Center), the 800×600→1000×800 resize landed "start" + "resize canvas 800×600→1000×800" rows in the main window, Ctrl+Z returned 800×600 (the head back at start, the row reachable) and Ctrl+Y the 1000×800 — no layer recalculated, nothing moved visually.
- **Owner-checks:** V127 born (the selection's Windows click-through, with the agent's decisions enumerated); V124 amended in place (its "a LEFT-click does nothing (never selects)" clause is superseded).
- **Commit title:** `Feat: the canvas-size pseudo-row is selectable — the click highlights it like a layer, the MAIN History Tree window follows to the canvas's resize-only tree and undo/redo step the canvas tree (no layer ever recalculated)`


### 2026-12-16 — `Feat:` the 3×3 anchor grid returns to the Canvas-mode resize — the canvas rect repositions over the layers' content plane, the layers' pixels never move (owner request in chat: the grid is basic resize functionality)

- **What:** the same-day size-model rework had dropped the anchor with the repealed law; the owner
  asked it back ("базовый функционал любого уважающего себя paint"). (1) `history_tree.rs::
  ResizeAnchor` is back (label/code/axes), `ResizeInfo` carries `anchor` again, and `TreeNode`
  gained `pos: (i64, i64)` — the commit-time PLANE position of the buffer (a layer's placement;
  the CANVAS tree's node pos = the canvas rect's plane top-left). (2) THE ANCHOR'S SEMANTICS
  (agent decision, to verify): the canvas rect repositions over the content plane so the
  content's point AT the anchor keeps its canvas position — the layers' PIXELS NEVER MOVE and a
  Canvas-mode resize still touches no layer; `layers::reanchored_origin` resolves the placement
  (halves truncate toward zero), `LayerStack::canvas_origin` derives it from the head node's pos,
  so a node click restores size AND placement while recalculating no layer; Image mode scales the
  origin with the plane (`scaled_origin`, a fitted layer stays glued to the rect); a crop lands
  the origin on the rect's plane corner. (3) `Layer::pos` + the composite reads each layer against
  the moved rect; the lazy fit RE-ANCHORS a mismatched or aged buffer onto the canvas rect (the
  gate checks size AND placement) and stays visually neutral (the byte-equality test extended to a
  moved origin); restores bring the node's commit-time pos back. (4) The dialog: the grid +
  "Anchor — the part that stays in place" + the lazy-fit note; the default CENTER (the Paint.NET
  convention and the pre-rework default — agent decision); the action log names the anchor.
- **Files:** src/history_tree.rs (ResizeAnchor + ResizeInfo.anchor + TreeNode.pos + the record
  fns' pos param), src/layers.rs (Layer.pos, canvas_origin, the resize/crop/fit/record updates,
  the helpers' re-export), src/layers/resize.rs (reanchored_origin/scaled_origin),
  src/layers/composite.rs (the per-layer origin offset), src/app.rs (resize_anchor field,
  apply_resize's origin math, restore-with-pos, the composite callers), src/app/dialogs.rs
  (anchor_grid + the wiring), src/app/mcp/tools/edits.rs (+tests, the pos through apply_stroke),
  src/layers/tests/anchor.rs NEW (+8 tests), src/layers/tests/{resize,snapshot,composite}.rs and
  the tree/canvas-row test callers updated, SPEC.md (§3.6 Sizes/history/fit/resize bullets,
  §3.8 dialog), TIMING.md, DEBTS-verification.md (V126 born, V125 amended), PROGRESS.md (this
  entry + the snapshot + the stamp + the ninth compaction).
- **Dependencies:** none added, none changed.
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN (rules + fmt + clippy default/mcp/
  fill-bench + cargo test 545 default / 558 mcp, +8 tests, 1 ignored); the SANDBOX.md Xvfb lane:
  ALL VISUAL-DRIVER SCENARIOS GREEN (mcp build) + an xdotool-driven pass: the dialog's grid
  renders (center default), a BottomRight 800×600→1000×800 resize moved the content +200,+200
  relative to the canvas (the vacated corner shows the checker; the strokes moved +200,+200 on
  screen against the re-centered rect), the pseudo-row read "Canvas size: 1000 × 800", and
  drawing in the vacated corner fired ONE "resize canvas 800×600→1000×800" node in THAT LAYER's
  tree with the stroke row on top — visually nothing moved.
- **Owner-checks:** V126 born (the anchor restoration's Windows click-through); V125 amended in
  place (its clause (a) — "shows NO anchor grid" — is superseded: the grid is back).
- **Commit title:** `Feat: the 3×3 anchor grid returns to the Canvas-mode resize — the canvas rect repositions over the layers' plane (the layers' pixels never move; node clicks restore size and placement), the lazy fit re-anchors onto the moved rect`

### 2026-12-16 — `Refactor:` the size model — the canvas lives its own life: a standalone size state with a resize-only personal history, node jumps that recalculate no layer, the lazy per-draw fit, the pseudo-row pinned after the scroll (owner request 2026-12-16, the §3.6 Sizes law of 2026-11-17 REPEALED)

- **What:** the owner repealed the bottom-layer-owns-the-canvas law. (1) `layers.rs::CanvasState`
  owns the size: an initial size + a `LayerTree` carrying ONLY resizes (a crop's canvas side
  records as one too); the CURRENT size derives from the tree's head — never a layer's.
  (2) Canvas-mode resize = the canvas size + ONE canvas-tree node (the 3×3 anchor grid and
  the base-choice "Canvas Size Source" dialog die with the law; `ResizeAnchor` deleted);
  Image mode keeps the filter and rescales every layer (`rescale_all_layers`, per-layer
  nodes). (3) The pseudo-row moved OUT of the scroll (always visible; the layers-window
  tests read it through a STABLE `interact` response id, and a wheel test pins the row
  against the list's scroll); its "History Tree" menu item opens the canvas-subject window
  (`tree_window.rs::TreeSubject::Canvas`, "Canvas History Tree") — a dot click jumps the
  CANVAS SIZE and recalculates NO layer. (4) THE LAZY FIT: every active-layer write path
  (stroke press, Fill, Line/Shape/Text commits, Cut, Paste, the move lift, the MCP stroke)
  runs the draw gate `fit_active_layer_to_canvas` — a mismatched layer top-left crop/pads
  FIRST, changing NOTHING visually (byte-equality composite test), records ONE `resize`
  node in THAT LAYER's tree, the gesture's node lands on top; undo twice restores the
  layer's native size, never the canvas. The durable facts live in SPEC §3.6/§3.8 and the
  module docs; the below-scroll reserve (row + toolbar) replaced the toolbar-only one.
- **Files:** src/layers.rs (CanvasState + the canvas-tree API + fit/rescale/crop; the old
  resize trio removed), src/layers/{resize,snapshot,composite}.rs, src/history_tree.rs
  (the anchor removed), src/app.rs (apply_resize, jump_canvas_node, remove_canvas_last_
  action, the draw-gate wrapper), src/app/dialogs.rs, src/app/document.rs, src/app/
  layers_window{,/row_paint,/toolbar}.rs, src/app/tree_window.rs + NEW tree_window/tests.rs,
  the gate call sites (input/stroke, input/pick_fill, preview/commit, text_tool,
  selection/ops, selection/move_drag, mcp/tools/edits) + queries.rs, SPEC.md (§3.6, §3.8,
  §3.7, §7), DEBTS-verification.md (V124 amended, V125 born), DEBTS-functional.md (F23
  note), PROGRESS.md (this entry + the snapshot + the eighth compaction).
- **Dependencies:** none added, none changed.
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN 38 s hot (rules + fmt + clippy
  default/mcp/fill-bench + cargo test 537 default / 550 mcp, +6 tests, 1 ignored);
  `cargo check --target wasm32-unknown-unknown` green; the SANDBOX.md Xvfb lane: ALL
  VISUAL-DRIVER SCENARIOS GREEN (mcp build) + a frame grab eyeballed the pinned row.
- **Owner-checks:** V125 born (the rework's Windows click-through); V124 amended in place
  (the row's new position + the menu's second item). Nothing else moved.
- **Commit title:** `Refactor: the canvas size lives its own life — a standalone size state with a resize-only personal history tree (node jumps recalculate no layer), the lazy visually-neutral per-draw fit, and the pseudo-row pinned after the scroll; the 3×3 anchor and the base-choice dialog die with the repealed law`

### 2026-12-16 — `Feat:` the Layers window's canvas-size pseudo-row — a pinned, text-only bottom row whose double-click and one-item RMB menu open the same Resize Canvas dialog (owner request 2026-12-16)

- **What:** the canvas size decouples from the bottom layer's ROW in the Layers list: the list ends
  UNDER the bottom layer with ONE pinned pseudo-row (36 pt — about two thirds of the 56-pt layer row,
  `CANVAS_ROW_HEIGHT`; no thumbnail to house, never cramped) carrying NO eye and NO thumbnail, only
  the label "Canvas size: <width> × <height>" reading the LIVE canvas (`canvas_row_label`; follows
  every resize). The text starts at the row's CONTENT column (`THUMB_LEFT_INSET` — the same x the
  previews start at; the eye/thumb offsets became the shared EYE_* constants) and is CENTERED
  vertically. The row is inert toward the stack: its rect never joins `layer_row_rects` (the drag's
  row mapping cannot see it — unmovable, no insertion line lands inside it), a click never selects,
  it never becomes the ACTIVE layer (F2 cannot reach it), and no rename path exists. A double-click
  and its ONE-item context menu ("Resize Canvas…") both open the SAME dialog the Canvas menu opens
  (`LayerRequest::resize_canvas` → `open_resize_dialog` — the same prefill, the same defaults). The
  size MODEL is untouched — the bottom layer still owns the canvas size (SPEC §3.6 Sizes law).
- **Files:** src/app/layers_window.rs (CANVAS_ROW_HEIGHT + EYE_*/THUMB_LEFT_INSET constants,
  LayerRequest::resize_canvas, the row rendered after the layer rows, module doc),
  src/app/layers_window/row_paint.rs (+`canvas_size_row` +`canvas_row_label`; `layer_row` rides the
  shared constants), src/app/layers_window/toolbar.rs (apply_layer_request runs open_resize_dialog),
  src/app/layers_window/tests.rs (+[`canvas_row`] +[`canvas_row_menu`] topics),
  src/app/layers_window/tests/canvas_row.rs (NEW, the geometry + label: the measured ~1.5× height band
  + no-cramp margins, the label text + the resize-follow, the thumb-column alignment + vertical
  centering, the strip outside the drag mapping), src/app/layers_window/tests/canvas_row_menu.rs
  (NEW, the interactions: the double-click opens the dialog without renaming/activating, the
  resize-only RMB menu, the no-select/no-drag semantics), SPEC.md (§3.6 Layers bullet), TIMING.md,
  PROGRESS.md (this entry + the snapshot row + the stamp), DEBTS-verification.md (V124 born).
- **Dependencies:** none added, none changed.
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN 48 s hot (rules + fmt + clippy default/mcp/
  fill-bench + cargo test 532 default / 545 mcp, +8 tests, 1 ignored); `cargo check --target
  wasm32-unknown-unknown` green 40 s (the shared layers-window UI changed); the SANDBOX.md Xvfb lane:
  ALL VISUAL-DRIVER SCENARIOS GREEN (mcp build), plus a plain frame grab eyeballed the row in the
  live app — the text sits at the preview column, vertically centered, under the bottom layer.
- **Owner-checks:** V124 (the Windows click-through) born in DEBTS-verification.md — nothing else
  moved; the V-items below stay as-is, the agent's session-start ask covered V123/V122/V121/V120.
- **Commit title:** `Feat: the Layers window's canvas-size pseudo-row — a pinned text-only bottom row (no thumbnail, no eye, no rename) whose double-click and one-item menu open the same Resize Canvas dialog`

### 2026-12-16 — `UX:` the Layers window's first-open lift derives from the zoom % label's painted rect — the label's breathing room is symmetric (owner request 2026-12-16)

- **What:** the owner's request — lower the Layers window a bit so the distance from the zoom % label
  to the screen edge ≈ the distance from the label's top edge to the window. The static 36-pt bottom
  gap (0.5rem + 1.75rem, owner request 2026-11-10) becomes LABEL-DERIVED:
  `placement::layers_first_open_lift` reads the label's painted galley rect (`App::zoom_label_rect`,
  stored by `draw_canvas` — the canvas paints before the windows, so the same-frame rect is in) and
  pins the window's bottom edge exactly one `ZOOM_LABEL_INSET_BOTTOM` (6 pt) above the label's TOP
  edge — the breathing room is symmetric above/below and survives any font change; the static 1.75rem
  stays as the None-fallback. The label's font size/insets became named constants shared by
  `draw_canvas` and the lift (the two literal call sites could drift before). First-open bottom gap
  36 → 28 pt with the default fonts; the smartphone flush-0 rule and every §3.11 mechanic untouched.
- **Files:** src/app.rs (the ZOOM_LABEL_* constants, the `zoom_label_rect` field, the paint call),
  src/app/placement.rs (the derived lift + the LAYERS_FIRST_OPEN_LIFT_FALLBACK rename),
  src/app/layers_window.rs (the call + docs), src/app/placement/tests/first_open.rs (+1 test — the
  above-gap == inset-below relation at three synthetic label heights; the flush-zero test extended;
  the two anchor tests re-pinned to the 28-pt sample), SPEC.md (§3.11 "First-open positions" + the
  smartphone wording), TIMING.md, PROGRESS.md (this entry + the snapshot row + the stamp),
  DEBTS-verification.md (V123 born).
- **Dependencies:** none added, none changed.
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN 104 s cold (rules + fmt + clippy default/mcp/
  fill-bench + cargo test 524 default / 537 mcp, 1 ignored); the SANDBOX.md Xvfb lane + an AGENT-SIDE
  pixel probe (a PIL measurement of the x11grab frame — NOT part of the repo) over the app's
  1196×800 OS window: the label's glyph gap 9 px BELOW (to the panel edge) vs 10 px ABOVE (to the
  window's bottom edge) — visually equal, the owner's ask.
- **Owner-checks:** V123 born (Windows `cargo run`, FRESH launch: the Layers window opens with the
  label's breathing room symmetric; a drag + a main-window resize still anchor and follow per §3.11).
- **Commit title:** `UX: the Layers window's first-open lift derives from the zoom % label's painted rect — the label's breathing room is symmetric above/below (36 → 28 pt bottom gap)`

### 2026-12-16 — `UX:` the Tool Log window starts hidden by default on every platform — View ▸ Tool Log stays the lever

- **What:** the owner's request — hide the Tool Log window by default, the View item still able to
  enable it. The `history_window_open` default flips to FALSE in `App::build` (every platform and
  viewport — the smartphone-only compact rule of 2026-11-26 made the GLOBAL default); the phone
  branch of `latch_smartphone_session` is GONE (it forced the flag false on a latched phone — now
  redundant), the latch itself STAYS: the frozen verdict still drives the compact first-open
  flush-0 gaps (SPEC §3.11) and nothing toggles on its own. Everything else unchanged: View ▸
  Tool Log stays LIVE (the user's only lever), the window's ✕ closes it back, the ActionLog keeps
  recording every row underneath while the window is closed.
- **Files:** src/app.rs (the default + the latch simplification + the field/latch docs),
  src/app/tool_log.rs + src/app/menu.rs (docs), src/app/tests.rs (the smartphone-latch test
  updated for the new semantics; +1 test: a fresh headless app starts with ONLY the Tool Log
  closed, the log records a theme row while closed, the View toggle re-opens it), SPEC.md (§3.1
  View row, §3.6 log bullet, §3.11 smartphone paragraph), TIMING.md (2 cold + 1 hot rows),
  PROGRESS.md (this entry + the snapshot row + the stamp), DEBTS-verification.md (V122 born).
- **Dependencies:** none added, none changed (the crate's manifests and the flake untouched).
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN 46 s (rules + fmt + clippy default/mcp/
  fill-bench + cargo test 523 default / 536 mcp, 1 ignored — the two window tests re-run green),
  a warm re-run 27 s. No web-facing change — no wasm/trunk run (AGENTS.md wasm-check economy).
- **Owner-checks:** V122 born (Windows `cargo run`: the Tool Log closed at startup while the other
  windows stay open; View ▸ Tool Log opens and ✕ closes; the log shows the actions done while it
  was closed; the web build on desktop AND phone-width viewports behaves the same).
- **Commit title:** `UX: the Tool Log window starts hidden by default on every platform — View ▸ Tool Log stays the lever, the log keeps recording underneath`

### 2026-12-16 — `Fix:` the web build explains a missing WebGL instead of reporting a crash

- **What:** the owner's screenshot pair (webgl disabled in the browser): the page showed the old
  "The app has crashed. See the developer console for details." while the console carried eframe
  0.37's glow-painter failure `JsValue("WebGL isn't supported")` (webgl2 AND webgl1 refused →
  `web_painter_glow.rs::init_glow_context_from_canvas`) plus the `src/main.rs` panic — a
  USER-FIXABLE environment problem reported as an app bug. The wasm entry now runs a pre-flight
  probe (`webgl_available`) BEFORE `WebRunner::start`: a DETACHED canvas (`createElement`, thrown
  away — never `#russet_canvas`, so eframe's context ownership is untouched) asks for
  `webgl2`/`webgl` in eframe's default `BestFirst` order; NO context → the startup stops cleanly:
  the page's loading text gets the soft explainer (owner's wording request — cause, the likely
  "disabled in the browser settings", the fix): "This app can't run without WebGL, but your browser
  doesn't provide it — most likely WebGL is disabled in the browser settings. Please enable WebGL
  (or try another browser) and reload the page." — NO "crashed" wording, NO panic. A
  `WebRunner::start` error that still mentions WebGL (the probe passed but eframe's context failed:
  GPU blocklist, immediate loss) gets the SAME explainer, no panic; every OTHER failure keeps the
  pre-2026-12-16 crash note + the panic (`start_failure_message` / `start_failure_is_missing_webgl`
  classify the JsValue Debug text by a case-insensitive "webgl" substring — genuine bugs keep their
  console details). `#loading_text` gained wrapping CSS (`max-width: min(80vw, 36em)`, centered,
  1.5 line-height) — the explainer is multi-line, the old short texts render unchanged.
- **Files:** src/main.rs (the probe + the two constants + the classifier + the reworked wasm
  entry; the pure helpers compile on native test lanes under `cfg(any(wasm32, test))`),
  web/index.html (the loading-text CSS), src/tests.rs (+3 tests: the EXACT
  `JsValue("WebGL isn't supported")` shape classifies to the explainer; other failures keep the
  PINNED crash note; the explainer must name WebGL, admit "disabled" and say "reload"), Cargo.toml
  (+ the `HtmlCanvasElement` web-sys feature gate — zero new crates, the type already rode
  eframe's feature set), SPEC.md §3.10 (the gate documented), TIMING.md (5 cold rows),
  PROGRESS.md (this entry + the snapshot row + the stamp), DEBTS-verification.md (V120 born).
- **Verified:** full gate green — rules.sh HARD, fmt, clippy `-D warnings` (default + mcp +
  fill-bench), `cargo test --profile gates` 522 default / 535 mcp (1 ignored) — verify.sh 212 s;
  `cargo check --target wasm32-unknown-unknown` green; `trunk build` (dev web lane) green.
  END-TO-END in headless Chromium 143 (agent-browser over CDP, dist served locally): with
  `--disable-webgl --disable-webgl2` the page shows EXACTLY the explainer and the console carries
  ONE probe info line — no panic, no crash text, no `unreachable`; with WebGL enabled the app
  STARTS (loading text removed, eframe's canvas focus installed).
- **Owner-checks:** none born beyond V120 (the real-browser pass: the explainer with WebGL
  disabled, the unchanged normal start with it enabled, the message wrap on a narrow viewport).
- **Commit title:** `Fix: the web build explains a missing WebGL instead of reporting a crash — a pre-flight probe stops the startup with a soft explainer (no panic); genuine bugs keep the crash note`

### 2026-12-15 — `Fix:` the generated icons compress properly — a per-size PNG encoder search replaces tiny-skia's near-uncompressed Fast lane

- **What:** the owner's "the .png/.ico out of the SVG are almost uncompressed" report, diagnosed
  and fixed. ROOT CAUSE: `build.rs` encoded through `Pixmap::encode_png()`, which rides png's
  `Fast` lane (fdeflate — encode speed over ratio): 18056 bytes for the 256 px PNG where a proper
  encoding reaches 7955 (~2.3x). The owner's level question (max vs near-max) is a false
  dichotomy on this stack: png exposes only Default(6)/Fast(1)/Best(9) — level 8 is
  inexpressible — and flate2's miniz_oxide is NOT zlib, its levels are not size-monotonic (on
  the identical 256 px filtered stream level 6 beat BOTH 8 and 9: 8849 < 8998 < 9089). The REAL
  lever is the scanline filter: a per-size deterministic search over 6 filter modes (5 fixed +
  the adaptive heuristic) × 2 deflate strengths keeps the smallest encoding. Winners on the
  frozen icon: None+Default 16–64 px, None+Best 128/256 px — the adaptive heuristic lost EVERY
  size. Measured: the .ico ladder 33364 → 17529 bytes (−47.5 %), the window PNG 18056 → 7955
  (−56 %), the whole .ico 33482 → 17647; the search costs ~50 ms per full icon build and re-runs
  only when the SVG / build.rs / the packer change. The demultiplication is BYTE-EXACT against
  the old encoder (the old settings through the new path reproduce `encode_png()`'s bytes). The
  macOS CI icns and the Windows exe resource shrink for free (same bytes). `png` 0.17 joins
  [build-dependencies] — version-unified with tiny-skia's own png, ZERO new crates (the owner
  pre-approved the release build-dependency in the same chat; SPEC §1 carries the row).
- **Files:** build.rs (the encoder search + the doc), Cargo.toml (+ png, the comment),
  Cargo.lock (the russet package's dep list only), SPEC.md §1 (the png row), src/tests.rs (+1
  test: the shipped window PNG AND the .ico's 256 px entry must beat a Fast+Sub re-encode of
  the same decoded pixels — the old pipeline's exact settings), TIMING.md (2 cold rows + the
  count-capture lesson), PROGRESS.md (this entry + the snapshot row + the stamp).
- **Verified:** full gate green — rules.sh HARD, fmt, clippy `-D warnings` (default + mcp +
  fill-bench), `cargo test --profile gates` 519 default / 532 mcp (the 518/531 baseline + the
  new compression test) — verify.sh 228 s cold / 27 s hot. The OUT_DIR artifacts byte-match the
  throwaway benchmark: all seven .ico entries decode at their sizes, every PNG stream inflates
  to w·(h·4+1) bytes, icon.png == the 256 px entry byte-identical. No web-facing change — no
  wasm run.
- **Owner-checks:** none born (the pixels are untouched — only the compression; the icons decode
  identically). V106's next `nix build` covers the Cargo.lock change in kind (a build-dep edge,
  no new packages → the vendor hash is expected to stay untouched).
- **Commit title:** `Fix: the generated icons compress properly — a per-size PNG encoder search replaces tiny-skia's near-uncompressed Fast lane; png 0.17 as a build-dependency`

### 2026-12-15 — `Refactor:` the second split round — camera, input, app/selection + the touch_takeover_web test suite come apart along their task seams

- **What:** the owner's "continue the split" pick of the round-1 next-round proposal — the
  same AGENT-CONTEXT criterion, pure code motion. Four over-guard files split along the seams
  the task types already follow: `app/camera.rs` 742 → the parent (the module map + the shared
  consts/latches) + `pan` (the drag/WASD pan) / `zoom` (the steps, the wheel notches, the
  sampling + snapping) / `touch` (the two-finger gesture machine); `app/input.rs` 918 → the
  parent (the module map) + `hotkeys` (SPEC §3.9) / `stroke` (the freehand pipeline) /
  `pick_fill` (the Eyedropper + Fill press tools) / `touch_takeover` (the two-finger revert);
  `app/selection.rs` 736 → the parent (the module map + the shared state) + `gesture` (the
  press/drag/release dispatch) / `move_drag` (the lift/commit/cancel) / `ops` (the clipboard +
  Select All + crop) / `overlay` (the ants + the floating-pixels foreground); the worst test
  suite `camera/tests/touch_takeover_web.rs` 1197 → the parent + 6 topics (`common` /
  `freehand` / `click_tools` / `select_move` / `select_region` / `gesture_takeover`).
  `app.rs`'s doc-comment paths repointed to the new submodules.
- **Files:** the four above + 17 new child/topic files; app.rs (doc paths only); PROGRESS.md
  (this entry + the round-1 entry's stray Russian quote replaced with English — the language
  whitelist); DEBTS-verification.md (V112–V118 verified in chat, resolved; V119 born). No
  behavior change anywhere.
- **Verified:** full gate green — rules.sh HARD, fmt, clippy `-D warnings` (default + mcp +
  fill-bench), `cargo test --profile gates` 518 default / 531 mcp — BYTE-IDENTICAL counts to
  the pre-split state for the second time, the pure-code-motion proof. verify.sh 27 s (warm).
  No web-facing change, so the wasm green stands.
- **Owner-checks:** V119 born (a Windows `cargo run` smoke after this round: the app opens
  and draws, a stroke works, undo/redo work, the hotkeys, the WASD pan + Ctrl+wheel zoom +
  the wheel pan, the Select tool, the Fill + Eyedropper, and a two-finger gesture revert on
  a touch device if at hand).
- **Commit title:** `Refactor: split the second over-guard batch along their task seams — camera, input, app/selection + the touch_takeover_web test suite; pure code motion`

### 2026-12-15 — `Fix:` the Layers follow-up — no pixels past the miniature border, the height drag follows the pointer with no size cap, the shrunk window stays shrunk, the edge autoscroll doubled

- **What:** the owner's four-point follow-up (a Windows screenshot). (1) Stray pixels still
  poked past the selected miniature's border — the ROOT CAUSE was the feathering: epaint
  renders a 1 pt stroke as a triangular ridge (pixel-aligned on straight edges, ~50 % alpha
  on the arc) and the PathShape cutters' fill fringe extends inward, leaving the band
  partially covered — the white/checker content bled through both. The miniature's cutters
  and border are now HARD-EDGED MESHES: `miniature_corner_cutters` returns a Mesh fan, the
  new `miniature_border_ring` a concentric annulus strip, both sharing the `arc_points`
  samples (no seam), the fitted rect snapped to physical pixels. (2) The height resize: the
  builder's half-screen `max_height` cap is GONE (the screen is the only limit) and the
  DRAGGED EDGE follows the pointer — egui's pivot re-anchor pinned the RIGHT_BOTTOM pivot
  with a lagging size (bottom-edge drags grew the window upward, top-edge drags doubled the
  delta); the `LayerHeightDrag` latch + `set_window_pivot_y` (placement.rs) pin the pivot
  absolutely every drag frame — the pointer's previous-frame position while live (matching
  egui's one-frame size lag, so the opposite edge stays still), the final position on the
  release. (3) The re-expansion: the unbounded user-mode viewport let the ScrollArea eat the
  toolbar's room and egui's `Resize` grew the window +32 pt/frame FOREVER; the user-mode
  viewport now caps at the offered height MINUS the measured toolbar reserve
  (`App::layer_toolbar_height`, `layers_scroll_max_height`). (4) The edge autoscroll:
  240 → 480 pt/s.
- **Files:** `src/app/layers_window.rs`, `src/app.rs` (2 App fields: `layer_toolbar_height`,
  `layer_height_drag`), `src/app/placement.rs` (`set_window_pivot_y`),
  `src/app/layers_window/tests/resize.rs` + `tests/resize/{edge_follow,viewport}.rs` (the
  split per the 300-line test guard), `tests/miniature.rs` (the mesh/ring tests),
  `docs/agents/egui-quirks.md` (3 new quirks: the 1-pt-stroke ridge, the pivot-vs-resize
  drag, the unbounded-viewport runaway).
- **Verified:** full gate green — fmt/clippy/`cargo test --profile gates` 518 default +
  the mcp lane 531 (+7 tests); the Xvfb pixel probe green (the white miniature's TL corner:
  every pixel pure blue/gray/white — the pre-fix bleed values 112–216 gone); the headless
  drag simulations assert the edge-follow (bottom + top), the past-half-screen growth, the
  shrink persistence over 10 quiet frames and the toolbar reserve.
- **Owner-checks:** V117 born (the Windows click-through of this round); V116 marked
  FAILED (this report). The file-size guard now flags `layers_window.rs` (1619 lines) and
  `placement.rs` (511) — a split proposal rides the next natural Layers task, the owner
  decides.
- **Commit title:** `Fix: the Layers follow-up — no pixels past the miniature border, the height drag follows the pointer with no size cap, the shrunk window stays shrunk, the edge autoscroll doubled`

### 2026-12-15 — `Refactor:` the owner-approved split round — the six biggest over-guard files come apart along their task seams

- **What:** the owner's "time to do the split" instruction with the AGENT-CONTEXT criterion
  (not the guard for its own sake). Six files whose size taxed every agent task in their area, split along
  the seams the task types already follow: `app/layers_window.rs` 1619 → the parent (the
  window shell + shared consts/structs + `layer_delete_dialog`) + `row_paint` / `thumbnail`
  / `toolbar` / `viewport`; `selection.rs` 1213 → the parent (Mask/Selection + the ants) +
  `region` / `flood` / `pixels`; `tools/shapes.rs` 1158 → the parent (the entries + the
  scratch plumbing) + `open_stroke` / `outline`; the three worst test suites split by topic
  per Tests rule 7: `input/tests.rs` 932 → 6 topics + `common`, `selection/tests.rs` 807 →
  5 topics + `common`, `preview/tests.rs` 715 → 6 topics. External paths
  (`crate::selection::*`, `tools::shapes::*`) preserved by re-exports — call sites
  untouched; moved methods widened to `pub(super)` inside their subtree only.
- **Files:** the six above + 20 new child/topic files; no other file changed (the
  re-exports kept `tools.rs`, `app/selection.rs`, `app/input.rs`, `fill_bench.rs`, the
  tests as-is).
- **Verified:** full gate green — rules.sh HARD, fmt, clippy `-D warnings` (default + mcp +
  fill-bench), `cargo test --profile gates` 518 default / 531 mcp — BYTE-IDENTICAL counts
  to the pre-split run, the pure-code-motion proof. verify.sh 45 s (warm).
- **Owner-checks:** V118 born (a Windows `cargo run` smoke: the app opens, a stroke draws,
  the Layers window + the Select tool behave as before). The remaining over-guard list is
  the NEXT-ROUND proposal, the owner picks: `app/input.rs` 918, `app/camera.rs` 742,
  `app/selection.rs` 736, `camera/tests/touch_takeover_web.rs` 1197 (the touch cluster
  leads); then `tool_icons.rs` 731, `settings_panel.rs` 544, `tools/tests.rs` 569 + the
  500–650 test topics; `tools.rs` 593 (the module's shared vocabulary, like app.rs) and the
  five 500–521 files (placement/preview/file_io/layers/tree paint) are recommended LEAVE —
  a split there adds indirection, not readability; `history_tree.rs` stays owner-deferred.
- **Commit title:** `Refactor: split the six biggest over-guard files along their task seams — layers_window, selection, shapes + the three worst test suites; pure code motion`

### 2026-12-15 — `Fix:` the Layers round — the thumbnail's corner specks, the height resize, the drag cursors, the insertion-line pair, the edge autoscroll, F2 rename

- **What:** the owner's six-point bug report. (1) The selected row's miniature
  corner specks: the content (checker/picture) paints square while the 1 pt border
  rounds at 4 pt — the tips between the arc and the square corner stayed
  content-colored (light squares in the light theme, near-black in the dark one).
  Fixed by per-corner CUTTER polygons in the row's own background color (selection
  fill / active fill / window fill — `miniature_corner_cutters`), painted between
  the picture and the border; the border stroke covers the fan's chord-vs-arc seam.
  (2) The height resize: `.resizable([false, true])` (egui 0.37's per-axis idiom;
  the inner `Resize` is forced non-resizable — the window drives its own edge
  widgets) + `.min_height(140)` + the half-screen ceiling; the list hugs
  min(content, 5.5 rows, ½ screen) UNTIL the first edge drag (detected through
  `ctx.read_response` on the reconstructed `edge_drag` widget ids — the resize
  state itself is pub(crate)), then FILLS the user's height for the session (egui's
  resize persists only while the content fills the offered rect — the y
  auto-shrink flips off, `layers_scroll_max_height` lifts the cap). (3) The
  cursors: row hover = the DEFAULT arrow, a live drag = the POINTER hand (the
  grab/grabbing hands and the four-way move arrows are both out). (4) The drag
  paints the clamp PAIR: the hovered row's top edge + the DRAGGED row's bottom
  edge (`paint_drag_insertion_line`). (5) The edge autoscroll: the pointer within
  24 pt of the viewport's top/bottom edge scrolls at 240 pt/s (dt-scaled), the
  step decided post-pass and applied by the next frame through
  `Ui::scroll_with_delta` INSIDE the scroll's own closure — the delta is consumed
  at that scroll's end and never leaks into another window's scroll area; the live
  reorder keeps stepping under the stationary pointer. (6) F2 (SPEC §3.9) opens
  the inline rename editor for the ACTIVE layer — window open, no drag session,
  no editor running (the want-keyboard gate holds); consumed unconditionally.
  Durable facts: the per-axis window resize + the fan-only PathShape fill + the
  headless fade-in opacity trap → `docs/agents/egui-quirks.md`.
- **Files:** src/app/layers_window.rs, src/app.rs (the three window fields),
  src/app/input.rs (F2), src/app/layers_window/tests/{miniature,resize,scroll}.rs
  (new) + drag.rs (+2) + tests.rs (the module tree), src/app/input/tests.rs (+2),
  SPEC.md §3.6+§3.9, docs/agents/egui-quirks.md (+3 quirks), TIMING.md (+4 rows),
  DEBTS-verification.md (V116 born), scripts/gui_layers_2026_12_15_check.sh (new).
- **Verified:** full gate green (rules/fmt/clippy default+mcp+fill-bench; `cargo
  test --profile gates` 511 default / 524 mcp = 496/509 +15, 1 ignored); the Xvfb
  GUI probes GREEN (the corner tips pixel-read as the row fill / arc blend — no
  white or checker pixels; the top-edge drag grows the window mid-drag AND the
  size persists after release; F2 opens the editor — 6350 editor-field pixels in
  the active row, the SANDBOX.md `windowfocus` trick needed for keys under a bare
  Xvfb); `scripts/visual_driver.py` all scenarios green (15 checks).
- **Owner-checks:** V116 born (the Windows click-through of this round; folds
  into the V115/V112/V114 Layers passes if they haven't run yet).
- **Commit title:** `Fix: the Layers thumbnail's rounded corners stop leaking checker specks; the window height resize; the drag cursor pair; the insertion-line clamp; the drag edge autoscroll; F2 rename`

### 2026-12-14 — `Feat:` the Layers window polish — the list scrolls, the miniature border, the drag cursors, the paint-only insertion line

- **What:** the owner's chat batch. The list SCROLLS: the viewport cap
  `layers_list_max_height` = min(5.5 rows = 308 pt, half the content_rect height) — the
  cut-off sixth row hints the scroll, a list that fits keeps its natural height (the
  ScrollArea's y auto-shrink; the window hugs its content EVERY frame — egui's
  `Resize::end` sizes a `!with_stroke && !resizable` window from `last_content_size` per
  axis; the sticky `desired_size` max() only shapes the OFFERED rect — the fact recorded
  in `docs/agents/egui-quirks.md`). The canvas miniature carries a thin 1 pt border with
  0.25rem (4 pt) rounded corners (`MINIATURE_CORNER_RADIUS`), inside-stroked over the
  picture. Row hover = `CursorIcon::Grab`, a live drag = `Grabbing` (set after the pass,
  wins the frame), the toolbar +/× = `PointingHand` (enabled only — the arrows' rule).
  The drag paints an INSERTION LINE at the hovered row's top edge (`insertion_line_y` +
  `insertion_indicator_shapes`, pure helpers): 2 pt with end caps in the SELECTION-STROKE
  color (the fill's contrast partner — a selection-colored line merged into the active
  row above it, caught by the headless probe), painted AFTER the layout through the
  viewport-clipped painter — NO layout height, the rows never shift. The eye stays the
  dot/ring pair (the open/closed-eye icon is F26 in DEBTS-functional.md, born this round).
- **Files:** src/app/layers_window.rs, src/app/layers_window/tests/{common,layout,drag}.rs
  (+6 tests: the viewport cap ×2, the insertion line y/shapes, the headless live-drag line
  emission + the no-drag negative), SPEC.md §3.6, docs/agents/egui-quirks.md,
  DEBTS-functional.md (F26 born), DEBTS-verification.md (V115 born), TIMING.md.
- **Verified:** full gate green (rules/fmt/clippy default+mcp+fill-bench; `cargo test
  --profile gates` 496 default / 509 mcp = 490/503 +6, 1 ignored); the headless Xvfb
  probe GREEN (8 layers: the 5.5-row viewport cut mid-row, the border on every miniature,
  the xdotool drag: the live reorder + the line pixel-verified (0,83,125) at the target
  row's top edge, gone on release); `scripts/visual_driver.py` all scenarios green
  (15 checks).
- **Owner-checks:** V115 born (the Windows click-through of the polish pass).
- **Commit title:** `Feat: the Layers list scrolls (5.5 rows, ≤ half the screen); the miniature border; the grab cursors; the paint-only insertion line`

### 2026-12-11 — `Feat:` macOS builds — the CI lane ships arm64 + intel + universal .app zips (owner request)

- **What:** macOS joined the release matrix with ZERO Rust changes — the code compiles for macOS unchanged (the platform branches are `cfg!()` macros; `platform_label` already reports "macOS"; rfd 0.15.4 dispatches its native dialogs to the main thread itself, so the FileTask worker-thread pattern is safe there; winit's wayland/x11 crates are target-gated away on macOS — all verified against the pinned vendored sources). NEW `.github/workflows/macos.yml` (manual dispatch, macos-15 arm64 runner — the owner-approved build-tooling change): pinned 1.99.1 + both targets → unit tests native on arm64 (fail fast) → release builds `aarch64-apple-darwin` + `x86_64-apple-darwin` (cross-compiled — the Apple SDK ships both slices) → `lipo` universal → unsigned `Russet.app` bundles (Info.plist + a one-entry icns packed from build.rs's OUT_DIR `icon.png`, which renders on every target) → three zips → a prerelease via `gh release create` ("create release" off = artifacts-only dry run). README gains the macOS section (from-source setup + the CI lane + the Gatekeeper fixes); SPEC §6's "macOS and Linux builds/CI" narrows to Linux-only by exception, §8 documents the lane. The builds are unsigned: right-click → Open / `xattr -cr Russet.app` / System Settings → Privacy & Security → Open Anyway (macOS 15+) — in README + the INSTALL.txt inside every zip.
- **Files:** `.github/workflows/macos.yml` (NEW — the CI lane, owner-approved), README.md (the macOS section + the launch-arguments intro line), SPEC.md (§6 exception + §8), PROGRESS.md, DEBTS-verification.md (V113 born).
- **Verified:** rules.sh + `cargo fmt --check` clean; full gate green (clippy `-D warnings` default + mcp + fill-bench; `cargo test --profile gates` 485 green, ± mcp → 498; 1 ignored); the workflow YAML parsed; the pack step REHEARSED in-sandbox with mock binaries + the real OUT_DIR icon.png (the zip layout, the substituted Info.plist, the icns byte layout, the exec bit all checked). macOS itself is NOT verifiable in this Linux sandbox — the lane's first real run is the owner's (V113). The wasm check skipped per the economy rule — nothing web-facing changed.
- **Owner-checks:** V113 — run the lane, hand the prerelease link to the friend, his M-chip Mac smoke test.
- **Commit title:** `Feat: macOS builds — the CI lane ships arm64 + intel + universal .app zips`

### 2026-12-11 — `Feat:` the Layers window reworked — letterboxed thumbnails, uniform rows, the bottom toolbar, drag reordering, the RMB context menu

- **What:** the owner's request (improve the Layers window for users; the message lists
  the expectations). Rows: eye + THUMBNAIL + name, back-to-back, ONE uniform height — the
  thumbnail letterboxes the layer's own pixmap into a fixed 4rem × 3rem box (64 × 48 pt;
  wide canvases letterbox vertically, tall ones horizontally); the resample is a
  box-average in PREMULTIPLIED space (shrink) / center-nearest (grow), no straight-alpha
  conversion, no new dependencies; a transparency CHECKER (the theme's extreme background
  ± one gray step, 4 pt squares) sits under every preview — a fully transparent layer's
  preview must stay readable; the texture rebuilds only when the layer's
  (size, head node id) key changes — node ids are document-wide unique, so an equal key
  IS equal pixels (a reorder swaps the keys). The per-row ×/▲/▼ are gone: the BOTTOM
  toolbar owns `+` (renamed from "+ Add layer"), `×` (the ACTIVE layer, the same confirm
  dialog) and ▲/▼ (the ACTIVE layer, the old per-row semantics). A PRIMARY-button drag on
  a row reorders the stack LIVE: the decision runs AFTER the layout pass, reading the
  frame's rendered row rects (`App::layer_row_rects`) + the pointer (`display_row_at`'s
  uniform-pitch math); one "Layer moved" Tool Log row per drag, not per crossed row; the
  dragged layer stays active. A right-click opens the context menu at the pointer —
  Rename / Show-Hide / Move to Top / Move to Bottom / Delete layer, all acting on THAT
  row's layer (the first cut — the owner grows it later). Incidental fix: the rename
  editor now takes focus when it appears (a fresh egui TextEdit is never auto-focused —
  the typing went nowhere until a manual click).
- **Files:** src/app/layers_window.rs (the rework + the pure helpers `fit_size` /
  `axis_boxes` / `thumbnail_image` / `display_row_at` + the `LayerDrag`/`LayerThumb`
  state), src/app/layers_window/tests.rs (NEW — the topic split per "Tests" rule 7,
  mod decls only) + tests/{common,fit,thumb,layout,drag,row_interactions,toolbar}.rs
  (NEW — the +18 tests), src/app.rs (the three new fields + the module-map note),
  SPEC.md §3.6 (the durable laws), DEBTS-verification.md
  (V112 born; V111+V105+V104 → Resolved per the owner's "Проверил долги V111 V105 V104"),
  TIMING.md, PROGRESS.md (this entry + the snapshot).
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 36 s (485 default / 498 mcp,
  +18, 1 ignored); `cargo check --target wasm32-unknown-unknown` green (42 s — the shared
  window code rides the web build). The drag test proven RED on the temporarily disabled
  drag-start line (the stack order stayed put); the uniform-pitch test caught the real
  bug on the way: the eye's hand-positioned `allocate_rect` advanced the PARENT cursor
  36 pt past the row top (rows overlapped) — the fix renders each row inside its own
  scoped Ui pinned to the strip rect, so the parent gets exactly one ROW_HEIGHT step.
- **Owner-checks:** V112 (the rework's Windows click-through — the items live in
  DEBTS-verification.md).
- **Commit title:** `Feat: the Layers window reworked — letterboxed thumbnails, uniform rows, the bottom toolbar, drag reordering, the RMB context menu`

### 2026-12-10 — `Feat:` the web release build sets the favicon — the frozen SVG rides the page through trunk's icon pipeline

- **What:** the owner's request ("сделай так чтобы при билде для web в релизе иконка
  ставилась в favicon") — F24's web slice, paid. `web/index.html` gains
  `<link data-trunk rel="icon" href="../assets/made-without-ai/icon.svg" />`: the frozen
  vector source ITSELF is the favicon — no generated binary (the same no-icon-binaries
  law as the Windows slice; browsers rasterize SVG favicons — Chrome/Edge/Firefox; Safari
  shows them only pinned). Trunk 0.22.1's icon pipeline (read from the pinned crate's
  source) copies the file into dist CONTENT-HASHED and BYTE-IDENTICAL, and rewrites the
  tag to `<link rel="icon" href="/icon-<hash>.svg">` + a sha384 integrity digest
  (`dist/icon-58b2cb04204392a1.svg`, sha256 00b72f05…490 == the source's). Trunk has no
  profile-conditional HTML, so `trunk serve` emits the same link (harmless; the release
  build is what ships). F24's Linux slice stays open (the flake's .desktop + icon
  install). Durable facts live in index.html's own comment (the why + the trunk
  semantics).
- **Files:** web/index.html (the link + its comment), src/tests.rs (the doc note + the
  new wiring test), DEBTS-verification.md (V111 born; V108+V110 → Resolved per the
  owner's "Проверил V108, V110"), DEBTS-functional.md (F24: the web slice paid),
  TIMING.md, PROGRESS.md (this entry + the snapshot + the compaction).
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 97 s (467 default / 480 mcp,
  +1, 1 ignored); `cargo check --target wasm32-unknown-unknown` green (1m 23s, cold).
  The trunk proof (0.22.1 pinned, installed in-session): `trunk build --release` green
  (3m 11s) — dist carries the hashed icon SVG and the rewritten link (line 43 of
  dist/index.html). The new test `the_web_page_links_the_frozen_icon_svg_as_its_favicon`
  proven RED on the link's temporary removal, GREEN with it restored.
- **Owner-checks:** V111 (the favicon visible in a real browser after a web release
  build or `trunk serve`).
- **Commit title:** `Feat: the web release build sets the favicon — the frozen SVG rides the page through trunk's icon pipeline`

### 2026-12-10 — `Fix:` the collapsed Palette strip keeps its background — an explicit `.title_frame` is required when the window frame is suppressed

- **What:** the owner's V110 check ("V110 стало хуже" + the screenshot: three collapsed
  strips, only Tool Log correct, a bare faint "Palette" text where the white strip should
  be, Tools acceptable): the first cut suppressed the auto-sized windows' window frame
  with `Frame::NONE` while collapsed, but egui resolves the strip's paint frame as
  `title_frame.unwrap_or(window_frame)` (`window.rs::show_dyn`) — the Palette window
  carried NO explicit `.title_frame`, so its strip INHERITED the suppressed frame and
  painted no background at all (at best the radius-0 strokeless topmost-highlight fill;
  pixel-measured headless: a lone rect [[8 771] - [139 792]] at radius 0). Tools
  survived — its `tools_title_frame` is explicit since variant A2; Tool Log/Layers/
  History Tree were never touched (not auto-sized). FIX: `palette_window_builder` passes
  `.title_frame(Frame::window(&ctx.global_style()))` — the exact frame the implicit path
  unwraps to while expanded (the expanded look cannot move), the strip's own paint source
  while collapsed. The `window_frame_unless_collapsed` suppression itself is unchanged
  (the left-edge pixels stay fixed; Tools untouched). Durable law amended: egui-quirks.md
  now states the RULE — a window frame suppressed while collapsed REQUIRES an explicit
  `.title_frame`.
- **Files:** src/app/windows/palette_window.rs (the explicit title frame), src/app/
  windows.rs (the helper doc's corrected paint-source claim), src/app/windows/tests/
  collapsed_frame.rs (+1 test; the strip-presence asserts tightened to the ROUNDED paint —
  the first draft's size-only assert passed on the regression: the topmost-highlight fill
  is strip-sized at radius 0), docs/agents/egui-quirks.md, DEBTS-verification.md (V110
  re-worded; V109+V107 → Resolved per the owner's "Проверил V109 V107"), TIMING.md,
  PROGRESS.md (this entry + the snapshot + the compaction).
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 40 s (466 default / 479 mcp,
  +1, 1 ignored); `cargo check --target wasm32-unknown-unknown` green (44 s — the shared
  windows code rides the web build). The new strip-background test proven RED on the
  builder without the explicit `.title_frame` (a temporary revert), GREEN with it. The
  Xvfb GUI probes through the real mcp binary: `gui_collapse_check.sh` OK (the Tools
  collapse/expand + the settings panel hide/show) and a throwaway Palette strip pixel
  probe (kept out of the repo, /home/z/my-project/scripts/) — the collapsed strip's left
  column carries the uniform strip background, nothing sticks out left of the strip's
  edge, the rounded-corner stroke ink visible at the band edges.
- **Owner-checks:** V110 stays open, re-worded (the Palette strip's white background +
  the left-edge pixels + no artifacts on collapse/expand cycles; Tool Log/Layers/History
  Tree unchanged).
- **Commit title:** `Fix: the collapsed Palette strip keeps its background — an explicit title frame is required when the window frame is suppressed`

### 2026-12-10 — `Fix:` the collapsed auto-sized windows' window-frame sliver — Tools/Palette grew gray pixels at the strip's left edge

- **What:** owner report 2026-12-10 (the collapsed Tools/Palette strips grew a
  few gray pixels sticking out at their LEFT edge; the other three windows never
  did). ROOT CAUSE (pixel-measured headless + egui 0.37 source): `title_ui`
  clamps the title strip's cursor advance to ZERO WIDTH for AUTO-SIZED windows
  ("We may not allocate in the horizontal direction as that would break auto
  sizing"), and a collapsed window has no body — so the `Resize` container's
  last content size collapses to ~0 and the window's AREA rect degenerates to a
  ~stroke-width sliver (measured [[8 382] - [10 418]] against the strip's own
  painted [[8 382] - [85 418]] — the strip's paint IS the visible strip). The
  window frame still paints fill+stroke on that sliver: a rounded rect (radius
  6) NARROWER than its own corner radius tessellates into a self-intersecting
  path whose ink lands past the strip's rounded corners at the left edge. Tool
  Log/Layers/History Tree have a `default_width` (not auto-sized) — their strip
  advance is not clamped and the collapsed rect stays wide, so they never
  degenerate. FIX: `windows.rs::window_frame_unless_collapsed` — the two
  auto-sized builders (Tools, Palette) now feed `.frame(...)` with `Frame::NONE`
  while the window's animated openness is 0 (`CollapsingState::load` +
  `.openness(ctx) <= 0.0`, read BEFORE `Window::show` — safe: egui's
  `AnimationManager::animate_value` mutates nothing on a re-read, so the
  pre-show read and `title_ui`'s own read agree per frame); the strip's own
  paint carries the same window_fill/window_stroke/rounding, so the collapsed
  look is pixel-identical, while expanded windows and the collapse/expand
  animation (openness > 0) keep the normal frame. The Palette window builder
  moved out of the `App` method into `palette_window_builder` (pure code
  motion, mirroring `tools_window_builder`, so the tests run the exact
  builder). Durable law: docs/agents/egui-quirks.md (the sliver quirk + the
  safe re-read fact).
- **Files:** src/app/windows.rs (the helper + the Tools builder), src/app/
  windows/palette_window.rs (the builder extraction + the frame), src/app/
  windows/tests/collapsed_frame.rs (NEW, +4 tests), src/app/windows/tests.rs
  (the topic mod), docs/agents/egui-quirks.md, DEBTS-verification.md (V110),
  TIMING.md, PROGRESS.md (this entry + the snapshot).
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 19 s (465 default /
  478 mcp, +4, 1 ignored); `cargo check --target wasm32-unknown-unknown` green
  (the shared windows code); the Xvfb visual-driver pass ALL SCENARIOS GREEN
  through the real mcp binary. Both regression tests proven RED on the
  un-fixed builders (a temporary revert), the two controls GREEN.
- **Owner-checks:** V110 born (the collapsed strips on HIS Windows build: the
  left-edge pixels are gone, collapse/expand cycles leave no artifacts, the
  collapsed look is otherwise unchanged).
- **Commit title:** `Fix: collapsed Tools/Palette windows paint no window frame — the strip's own paint replaces the degenerate sliver that grew the left-edge pixels`
(Compacted 2026-12-10: the 2026-12-09 `Windows:` icon-pipeline entries, the 2026-12-08 `Debts:` entry and the icon round's third-pass entry moved to PROGRESS-archive.md; this section keeps the newest 3 entries.)

### 2026-12-09 — `Windows:` the release build prints the Explorer-restart hint — the stale icon look was the shell's cache, not the bytes

- **What:** the owner confirmed the third round's icon was CORRECT all along:
  "explorer кеширует иконки и именно поэтому я видел старую" — Windows' shell
  icon cache keyed on the exe's path kept drawing the previous picture, so
  the freshly built release exe LOOKED wrong while its resource was already
  the resvg render. So the WINDOWS + RELEASE lane of build.rs now PRINTS a
  console note after winresource's compile: the embedded-icon line
  ("Application icon embedded into the release executable."), the cache
  warning ("Windows Explorer caches icons: the taskbar may draw the old
  one.") and a restart one-liner that works in BOTH cmd.exe and Windows
  PowerShell 5.1+: `cmd /c "taskkill /f /im explorer.exe & start
  explorer.exe"` — `&&` is no statement separator in Windows PowerShell 5.1
  and `;` is no command separator in cmd, so the portable form delegates the
  whole restart to one `cmd /c` child. Reliability beyond the icon inputs:
  the script's rerun-if-changed list pins re-runs to the icon inputs, but
  cargo RE-PLAYS a build script's cached cargo:warning lines on every build
  even when the script does not re-run — probed on the pinned toolchain with
  a throwaway crate (the warning re-appeared after touching only lib.rs and
  on a fully cached build), so the hint shows on every release build, not
  only after an icon-input change. No src/, Cargo.toml/lock or dependency
  changes — build.rs only.
- **Files:** build.rs (the note + the header bullet), DEBTS-verification.md
  (V109 born), PROGRESS.md (this entry + the snapshot row; the 2026-12-07
  `Fix:` entry moved to PROGRESS-archive.md).
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 28 s (461
  default / 474 mcp, 1 ignored). The cargo:warning replay probed on the
  pinned 1.99.1 (see What). No wasm run: nothing web-facing (the wasm-check
  economy rule).
- **Owner-checks:** V109 born (the note shows on HIS release build —
  including a rebuild where build.rs does not re-run — and the one-liner
  restarts Explorer from both cmd.exe and PowerShell). V104–V108 stay as
  before.
- **Commit title:** `Windows: release builds print the Explorer-restart hint — the stale icon look was the shell's cache, not the bytes`


### 2026-12-09 — `Windows:` the icon round's third pass — resvg approved, the .gitignore guards reverted, the patch re-delivered (no commit)

- **What:** three owner verdicts on the second delivery, all applied in one edit:
  (1) "build-зависимость resvg пойдёт" — the resvg 0.45 build-dependency is
  APPROVED; F25 paid in DEBTS-functional.md in the same edit; (2) "Убери из
  .gitignore то что ты указал" — the `/assets/icon.ico|icon.png` ignore entries
  are REVERTED (.gitignore is back to the base `/target` `/dist` `/result`
  trio): a fixed name in .gitignore could shadow a file the owner creates
  himself under that name, and the entries were unnecessary — the generated
  artifacts are written into OUT_DIR (`target/<lane>/build/russet-*/out/`),
  which the base `/target` rule already covers, so nothing icon-like can
  appear in `assets/` BY CONSTRUCTION; (3) "Коммит не принимаю, перепиши
  patch" — there is and was NO commit (master stays at origin/master); the
  round re-delivers as ONE patch (scripts/deliver.sh, every byte- and
  mode-compare). The owner's "the exe in target/release still shows the wrong
  icon (no stripes on the sun, no brush)" report traces to the exe built from
  the FIRST delivery (the out-of-repo cairosvg render) — the resvg patch was
  not applied/built yet at check time. The pipeline's output re-verified this
  session on the generated bytes: the .ico's 7 PNG entries decode at their
  directory sizes, the 256 px entry is byte-identical to the window icon.png,
  and the contact sheet shows the sun's stripes AND the brush at every size
  down to 16 px (the Chrome pixel-parity pin from the second round stands:
  365/65536 px, anti-aliasing only). After applying this patch a
  `cargo build --release` regenerates both artifacts and rc.exe embeds them;
  if Explorer still draws the OLD picture afterwards, that is Windows' icon
  cache keyed on the exe's PATH — reopen the folder, or rename/copy the exe,
  or restart explorer.exe to bust it.
- **Files:** .gitignore (the 5 icon lines reverted), DEBTS-functional.md
  (F25 → paid), DEBTS-verification.md (V108's text — the .gitignore clause
  dropped), SPEC.md (the resvg row — approved), TIMING.md, this file. NO
  Rust/Cargo/lock changes — the code is byte-identical to the second round's
  verified state.
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 19 s
  (461 default / 474 mcp ± mcp, 1 ignored). The generated
  artifacts re-inspected (the container structure, the per-entry decodes, the
  256 px parity, the visual ladder). No wasm run: nothing web-facing (the
  wasm-check economy rule).
- **Owner-checks:** V107 (the icon LOOK vs Inkscape/browser on his machine)
  and V108 (a clean tree regenerates the icons into `target`; the release exe
  + the running window carry them) stay open, riding V104/V105/V106 as
  before.
- **Commit title:** `Windows: the icon round's third pass — resvg approved (F25 paid), the .gitignore icon guards reverted`


### 2026-12-09 — `Windows:` the icon binaries leave the repo — the icons generate at build time into `target` via resvg (the owner's mismatch report)

- **What:** the owner declined the committed-asset shape (the .ico/.png must NOT live in the repository; on release they must generate into `target/`) and reported the first delivery's icon WRONG (`.ico` ≠ the SVG as a browser/Inkscape shows it). Root cause: the out-of-repo cairosvg pipeline — cairosvg drops the drawing's masks and gradient inheritance (the sun's stripe mask + the whole brush group were gone; 11 % of the 256 px pixels differed). Now `build.rs` renders the frozen `assets/made-without-ai/icon.svg` DIRECTLY per size (16/24/32/48/64/128/256 + the 256 px window PNG) with `resvg` 0.45 into OUT_DIR under `target/` on EVERY lane (cargo reruns it only when the SVG changes); the exe resource step stays WINDOWS + RELEASE only (`winresource`); `main.rs` embeds the window PNG from OUT_DIR under the same gates. The .ico packer is ONE shared file (`src/icon_ico.rs`, mounted by build.rs via `#[path]` and by main.rs under cfg(test)). `assets/icon.ico|png` deleted; `.gitignore` guards the paths. The resvg build-dependency rides the approval flow as F25 (the formal ask rides the round's reply).
- **Files:** build.rs (rewritten), src/icon_ico.rs (NEW), src/main.rs (the OUT_DIR include + the cfg(test) mount), src/tests.rs (rewritten — 3 tests pin the GENERATED bytes + the packer), Cargo.toml (+resvg 0.45; the winresource note updated), Cargo.lock, .gitignore; assets/icon.ico + assets/icon.png deleted.
- **Verified:** `cargo test --profile gates` 461 green; `verify.sh` ALL GATES GREEN 40 s (461 default / 474 mcp); the build.rs-rendered 256 px equals a CHROME screenshot of the same SVG pixel-for-pixel (365/65536 px differ — anti-aliasing only, agent-browser); the 7-size ladder eyeballed crisp down to 16 px.
- **Owner-checks:** V107 (the icon LOOK vs Inkscape/browser on his machine), V108 (a clean tree regenerates the icons into `target` and the exe/window still carry them) — riding V104/V105/V106, which stay open.
- **UPDATE 2026-12-09 (the round's third pass):** the owner APPROVED resvg (F25 paid) and REJECTED the .gitignore guards — the five lines are reverted (.gitignore back to the base trio; a fixed name there could shadow his own future files); nothing icon-like can appear in assets/ by construction (the artifacts live in OUT_DIR under target/).
- **Commit title:** `Windows: the icon binaries leave the repo — the build-time generation into target via resvg; the shared packer + the generated-bytes tests`

### 2026-12-09 — `Windows:` the app icon — the release exe resource + the running window's icon (owner request)

- **What:** `assets/made-without-ai/icon.svg` (FROZEN — byte-identical after the
  round) becomes the Windows app icon, WINDOWS + RELEASE ONLY per the owner's
  instruction (dev builds carry no icons): (1) the exe resource — `assets/icon.ico`
  (16/24/32/48/64/128/256, PNG-compressed entries) embedded by the NEW `build.rs`
  via `winresource` 0.1.34 (build-dependency, default-features OFF so its toml-config
  stack stays out; rc.exe from the VS Build Tools the Windows builds already require),
  gated at runtime on `CARGO_CFG_TARGET_OS == windows` AND `PROFILE == "release"`;
  (2) the running window's icon (title bar/taskbar/Alt-Tab) — `assets/icon.png`
  (256 px) decoded by `main.rs::window_icon` into `egui::IconData` → `with_icon`,
  behind `cfg(all(windows, not(debug_assertions)))` (the same predicate as the
  release-only `windows_subsystem` attribute). main.rs gained `#[cfg(test)] mod
  tests;` — the crate-root tests home resolves to `src/tests.rs` (NOT
  `src/main/tests.rs`: root-module children sit in `src/`). The asset generator
  lives OUTSIDE the repo (no build tooling added; the SVG is the source of truth).
- **Files:** `build.rs`, `src/tests.rs` (new); `src/main.rs`, `Cargo.toml`,
  `Cargo.lock`; `assets/icon.ico`, `assets/icon.png` (new); SPEC §1 dep table;
  both DEBTS files; TIMING.md; this file.
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 42 s (460 default /
  473 mcp, 1 ignored — +2 asset tests). No wasm run: nothing web-facing changes
  (build.rs early-returns on non-Windows targets; its host compile is proven by
  every cargo command — the wasm-check economy rule).
- **Owner-checks:** V104 (the release exe's icon in Explorer/shortcuts/taskbar),
  V105 (the running release app's title bar/taskbar/Alt-Tab), V106 (`nix build`
  after the Cargo.lock change); F24 born (the Linux/web icon slices postponed —
  the owner's sequencing).
- **Commit title:** `Windows: the SVG app icon — the release exe resource via winresource + the window icon; the asset tests`

### 2026-12-08 — `Debts:` V96-V102 verified; V46 closed by decision; the scenario suite commented out for the full rework (V30 closed, F23 born)

- **What:** the owner's one-batch verdict ("Проверил V102 V101 V100 V99 V98 V97
  V96") closes the seven caps/preview checks; V46 is closed by his decision
  (the X11 leg will NOT be checked — Wayland was verified 2026-11-21); V30 is
  closed by his decision ("там полностью надо будет переделывать сценарии") and
  the OWNER-LOCKED suite `src/app/scenarios/tests.rs` is COMMENTED OUT IN FULL —
  one block comment wraps the 725-line file byte-verbatim (8 scenarios, 8
  `OWNER STATUS` markers), nothing compiles or runs from it until the rework.
  The rework is born as F23 (DEBTS-functional.md); AGENTS.md "Tests" rule 7
  carries a one-line amendment; the shim `app/scenarios.rs` keeps `mod tests;`
  mounted (compiles empty) and comments its test-only `use super::App;`.
- **Files:** `src/app/scenarios/tests.rs`, `src/app/scenarios.rs`, `AGENTS.md`,
  `DEBTS-verification.md`, `DEBTS-functional.md`, `TIMING.md` (+ the 5-newest
  prune), `PROGRESS-archive.md`, this file.
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 28 s (471 tests on
  the `--features mcp` lane, 458 default, 1 ignored — the 8 scenario tests left
  both lanes by design, was 479/467). No wasm run (nothing web-facing). Cold
  lane warmed in-session (rustup + 1.99.1 + the detached warm-up ≈3 m — 2
  TIMING.md rows).
- **Owner-checks:** none born — no runtime behavior changed (the suite was
  test-only). Surfaced in the reply: V80 (the only open V), F23, F21, F20, plus
  the rules.sh soft notes (`caps_seam.rs` 608, `open_path.rs` 635 — over the
  ~300 test guard; split proposals in the reply).
- **Commit title:** `Debts: V96-V102 verified; V46 closed by decision; the scenario suite commented out for the full rework (V30 closed, F23 born)`

### 2026-12-07 — `Fix:` the cap is a HALF-disk — a dash shorter than the half-width keeps its flat cut (owner report)

- **What:** the owner's screenshot ("[когда рисуется маленькая чёрточка то
  получается что-то корявое"): a dash SHORTER than the half-width (a 6 px dash
  at width 30) with one cap painted a round bulge PAST the opposite uncapped
  butt plane — the full cap disk's near half is covered by the body only when
  the body is LONGER than the radius; a 6 px body does not cover it, the
  far half poked out around the flat cut and the cut went wavy. Reproduced
  1:1 with a sprite before the fix; the fix's sprite is the exact strouk
  shape (flat cut the full width + a clean semicircle cap).
- **The fix:** the caps are HALF-disks now — a 12-chord semicircle bulging
  outward past the end's cap plane, closed by the chord ON the plane; the
  outward direction is the end GROUP's chord (fold), so the flat chord lands
  exactly on the body's butt cut, and one fill sums the plane coverage to
  one. On bodies longer than the radius the near half was covered by the
  body anyway — zero visual change; on stubby dashes the bulge is gone.
  The returning-segment law (caps ADD coverage) is untouched: a half-disk
  still only adds.
- **Files:** `src/tools/shapes.rs` (`push_cap_disk` + `cap_outward` added,
  the cap block of `open_silhouette_path` switched to half-disks),
  `src/tools/tests/caps_seam.rs` (+1 durable test:
  `the_stubby_dash_keeps_its_butt_cut`), `SPEC.md` (§3.x law), `TIMING.md`,
  `DEBTS-verification.md` (V102), this file.
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 43 s (470 tests
  on the `--features mcp` lane, 457 default, 1 ignored — was 469/456). No
  wasm run (nothing web-facing). Sprite V-check: the 6 px dash with one cap
  — exact flat cut + clean cap; both caps — a clean capsule; the seam net
  (16 tests) green.
- **Owner-checks:** V102 born (the click-through: stubby dashes of every
  type with the cap checkboxes, and the pipeline review the owner asked
  for — see the chat reply of this round).
- **Commit title:** `Fix: the cap is a HALF-disk — a dash shorter than the half-width keeps its flat cut`


### 2026-12-07 — `Perf+Fix:` the Bezier silhouette folds its chain and the caps stop painting over the uncapped planes (owner report)

- **What:** the owner reported BOTH on Bezier ("очень медленно работает алгоритм
  в безье и при этом не работает отключение Cap в безье если хотя бы один Cap
  включён"). Root cause of BOTH was one: the V100 silhouette kept a half-width
  disk PER FLUTTER SAMPLE (up to 128 per cubic) — a ~40-thousand-node path
  priced at ~55 ms per frame on the gates lane, and every disk near an
  uncapped end REACHED OVER the butt plane, painting a round cap where the
  checkbox says butt (the polyline never showed it: its points are far apart).
- **The fix:** the silhouette FOLDS the chain into chords with a hard sag
  budget (max deviation of the group's samples from the group's chord ≤ 0.15 px
  — the edge stays ON the stroker's edge): one half-width rectangle per chord
  group, the smooth joints bridged by the rectangles' own extension to the
  neighbors' edge crossing (`r·tan(θ/2)` + 0.25 px, both chords read FORWARD),
  disks only at the steep joints (>25°) and the capped ends; the Bezier's
  dirty rect now comes from the FLATTENED chain, not the anchors and handles
  (a far-pulled handle must not inflate the preview scratch). Along the way:
  a fill-cost probe (a one-rect fill of a 1600×800 box costs 4.6 ms on the
  gates lane — the bbox is the base price, every subpath adds ~50 us) and a
  REVERSED-CHORD bug in the extension formula (I passed `-d` where the next
  group's forward chord belongs: `θ` read as `π − θ`, `tan` exploded to ~1e16,
  the rectangles stretched across the coordinate space — 52 ms frames).
- **Numbers:** the 6-cubic one-cap Bezier bench: 55 ms (V100) → **14.8 ms**
  (3.7×); the Bezier is no longer the slowest stroke lane. Also fixed in
  passing: the V100 log entry said "µs" where milliseconds were meant.
- **Files:** `src/tools/shapes.rs` (`open_silhouette_path` folded, `push_disk`
  48→24 chords, `rasterize_bezier`/`bezier_scratch` extent by the chain,
  `bezier_extent` deleted), `src/tools/tests/caps_seam.rs` (+2 durable tests:
  `the_bezier_uncapped_end_stays_a_butt_cut`,
  `the_uncapped_end_stays_butt_with_a_short_first_segment`), `SPEC.md`
  (§3.x law rewritten), `TIMING.md`, `DEBTS-verification.md` (V101), this file.
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 42 s (469 tests on
  the `--features mcp` lane, 456 default, 1 ignored — was 467/454). No wasm
  run (nothing web-facing). Sprite V-check: an S-curve with one cap — exact
  flat butt cut on the uncapped side, a clean cap disk on the other, no seams.
- **Owner-checks:** V101 born (the click-through: the Bezier drag lag, the cap
  toggles on a Bezier, long handles).
- **Commit title:** `Perf+Fix: the Bezier silhouette folds its chain and the caps stop painting over the uncapped planes`

### 2026-12-07 — `Perf:` the one-cap lane paints its silhouette in ONE fill — no scratch round-trip (owner report)

- **What:** the owner confirmed the V99 fix and reported the cost ("Последнего бага
  нет, но теперь алгоритм когда один из Cap выключен очень неэффективен, нужно
  сделать чтобы работало быстро"). The V99 one-cap lane built a padded bbox
  scratch, zeroed it, stroked the butt body into it, filled the cap disk in
  `BlendMode::Plus` and blitted the whole box back to the layer EVERY frame —
  measured **353 ms** per 100-segment width-24 line on the gates lane (the
  preview is per-frame).
- **The fix:** ONE cap = ONE `FillRule::Winding` fill of the stroke's own
  SILHOUETTE built from the same point chain: the segments' half-width
  rectangles (their ends are the butt cuts) + the joints' and the cap's
  half-width disks — winding unions the overlaps, the cap disk and the butt
  plane add up to a full pixel, the translucent one-blend law holds, and the
  paint runs DIRECTLY on the layer. Measured **85 ms** in the same bench —
  4.1x faster, the same speed class as the both-caps stroke (83 ms). The
  `outward_*` tangent helpers and the V99 scratch painter are gone (the
  silhouette needs full disks, not tangents); `flatten_bezier` stays (the
  chain is what both the stroke and the silhouette derive from).
- **Two laws pinned on the way** (the seam detector caught the second): the
  disks MUST be wound the same direction as the rectangles (rect-as-is +
  decreasing-angle disks — a four-combination probe pinned the only hole-free
  pairing; `PathBuilder::push_circle` is wound opposite and would punch
  holes), and the disks carry 48 chords (sag ~r/500 vs the stroker's arc).
  Both live in `shapes.rs::push_disk` / SPEC §3.x.
- **Files:** `src/tools/shapes.rs`, `src/tools/tests/caps_seam.rs` (+1 durable
  test: `the_one_cap_silhouette_matches_the_all_caps_stroke` — the one-cap
  silhouette equals the all-caps stroke outside the ends' cap zones and the
  joints' AA rings; the module doc rewritten from the V98 clip story to the
  silhouette story), `SPEC.md` (§3.x PER-END CAPS law rewritten), `TIMING.md`,
  `DEBTS-verification.md` (V100), this file.
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 41 s (467 tests on
  the `--features mcp` lane, 454 on the default lane, 1 ignored — was
  466/453). No wasm run (nothing web-facing). Sprite V-check: the owner's
  kink with one cap and a returning Bezier read solid — no holes, no seams.
- **Owner-checks:** V100 born (the click-through: long one-cap strokes follow
  the pointer with no extra lag; the look is unchanged; V99's re-check still
  holds).
- **Commit title:** `Perf: the one-cap lane paints its silhouette in ONE fill — no scratch round-trip`


### 2026-12-06 — `Fix:` the returning-segment cut — the caps paint a butt stroke plus an added-coverage half-disk, no clips (owner report)

- **What:** the owner's caps round two ("обнаружил баг с ломаной и безье когда
  возвращаю в обратную сторону второй сегмент, то есть отключение Cap обрезает и то
  что не следовало бы", one screenshot): a wide V-shaped polyline with an uncapped
  end lost body wherever it passed behind the OTHER end's cut plane. Headless
  reproduction: 143 px of a 30-wide stroke's first segment eaten by the opposite
  end's half-plane clip — the clips are INFINITE, while the caps may only reshape
  their own endpoint.
- **The fix:** the cap scheme reworked on top of V98's findings. Both caps on /
  both off stay the single paints (`LineCap::Round` / `LineCap::Butt`). ONE cap: a
  Butt stroke plus the rounded end's outward half-disk on a transparent SCRATCH —
  the disk with `BlendMode::Plus` (premultiplied coverage saturates to the union:
  a pixel straddling the shared butt plane reads c1 + c2 = 1), the finished
  coverage transferred to the layer in ONE draw. No clip masks exist; the butt cut
  never touches a returning segment; the translucent one-blend law holds. The
  Bezier keeps its FIRST-class flattening (`flatten_bezier`: the stroke path and
  the cap tangents derive from the SAME point chain — the wedge stays dead). The
  intermediate V98 painter (`end_trim_clip`, the half-plane intersection) is
  removed; the scratch covers the stroke's own padded bbox, not the whole canvas.
- **Files:** `src/tools/shapes.rs` (the painter rework; the old cubic stroke path
  replaced by the flattened chain), `src/tools/tests/caps_seam.rs` (+1 durable
  test: `the_caps_never_eat_the_body` — the body-eating detector over the
  returning kink, the owner's kink, the curved Bezier and a returning Bezier;
  the V98 seam net stays green), `SPEC.md` (§4.x PER-END CAPS law rewritten),
  `TIMING.md`, `DEBTS-verification.md` (V99), this file.
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 42 s (466 tests on the
  `--features mcp` lane, 453 on the default lane, 1 ignored — was 465/452). wasm
  check green (42.6 s). Sprite V-check: the owner's kink paints whole with flat
  ends; the single-cap diagonal and the curved Bezier read seamless.
- **Owner-checks:** V99 born (the click-through: the returning kink in all three
  cap combinations, the curled-back Bezier, plus the V98 straight-line re-check).
- **Commit title:** `Fix: the returning-segment cut — the caps add coverage instead of clipping the stroke`


### 2026-12-06 — `Fix:` the single-cap wedge — one round stroke, the uncapped ends cut at their cap plane (owner report)

- **What:** the owner's caps report with two screenshots: a line with ONLY ONE cap
  checked showed a thin white gap between the cap and the body ("когда выбран только
  один Cap то происходит какой-то белый зазор между Cap и линией, когда выбраны все 2
  Cap то нормально всё"). Headless reproduction confirmed the mechanism: the old scheme
  painted the shape TWICE — a `LineCap::Butt` stroke plus an outward half-disk fill per
  rounded end — and the two cut planes only coincided for polylines; on a Bezier the
  butt cut follows the FLATTENER's last chord while the cap tangent follows the curve's
  END DERIVATIVE, so the planes fanned apart across the stroke width and a wedge of
  canvas showed through (the sprite diagnostic measured 384 interior-seam pixels; after
  the fix — 0).
- **The fix:** ONE `LineCap::Round` stroke for the whole open path; every end WITHOUT a
  cap is cut by a half-plane CLIP mask sitting ON that end's cap plane
  (`shapes.rs::paint_open_stroke` + `end_trim_clip`). The clip region is the
  INTERSECTION of the inner half-planes (rebuilt from the candidate vertices and
  ordered around the centroid): with both caps off, each plane also cross-cuts the
  other end's would-be cap — the union let the round caps survive on each other's side
  and failed the old "both flat" pin until the intersection. One paint = no seam, no
  wedge, and a translucent color blends exactly once (the darkest pixel of a
  half-opaque stroke is the body itself).
- **Files:** `src/tools/shapes.rs` (the painter rework + `end_trim_clip`),
  `src/tools/tests/caps_seam.rs` (a NEW test module: the interior-seam detector, the
  polyline matrix + the curved Bezier in both single-cap orientations, the both-caps
  baseline, the one-blend law, the flat-cut pin), `SPEC.md` (§4.x PER-END CAPS law
  rewritten), `TIMING.md`, `DEBTS-verification.md` (V98), this file.
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 37 s (465 tests on the
  `--features mcp` lane, 452 on the default lane, 1 ignored — was 460/447). wasm check
  green (40.9 s).
- **Owner-checks:** V98 born (the click-through: one cap each side, the curved Bezier,
  the both-flat rectangle, the translucent seam).
- **Commit title:** `Fix: the single-cap wedge — one round stroke, the uncapped ends cut at their cap plane`

### 2026-12-06 — `Fix:` the small-shape hole at huge widths — the fold-safe silhouette band (owner report)

- **What:** the owner's re-check of V96 (the size-100 ellipse preview) confirmed the old
  bowtie fans gone, but a NEW defect surfaced: a shape SMALLER than the stroke band (a
  circle of diameter < ~100 at Size 100) rendered as a ring with a bogus uncovered middle.
  The repro probe (a temporary test, since deleted) pinned the mechanism: tiny-skia's
  stroker FOLDS when the inward offset (half the width) exceeds the flatter end's radius
  of curvature (`b²/a`) — the folded inner contour then EXCLUDES the interior the true
  band covers (a d=60 circle must paint solid; it rendered a ring with a ~r20 hole; the
  wide-ellipse cases sprouted cusp lenses and slit holes; the Outside placement painted
  bogus bands inside the boundary). Rectangles never fold (the probe's rect stayed solid).
- **The fix:** `shapes.rs::stroke_folds` detects the fold on the stroke path's bounds;
  a folded ellipse renders through `paint_silhouette_band` — the band = [the bounds
  expanded by the placement's outer reach] MINUS [the bounds shrunk by the inner reach],
  painted on a pm-sized scratch sandwich (fill the outer silhouette, `BlendMode::Clear`
  the inner, src-over the result) so the fill painted earlier and the canvas content
  show through the hole untouched. When the inner reach swallows the bounds the inner
  silhouette degenerates and the band becomes the SOLID outer silhouette — the owner's
  "no hole at small sizes". Exact for circles and on the axes, smooth everywhere; rects
  and fold-free ellipses keep the exact stroked rendering (the V53-verified look
  unchanged at normal widths). The commit and the preview share `paint_shape`, so both
  heal together.
- **Files:** `src/tools/shapes.rs` (`shape_path`, `band_reaches`, `stroke_folds`,
  `paint_silhouette_band`, the fold-aware `paint_shape`), `src/tools/tests/open_path.rs`
  (+2 tests: the swallow-solid set across the placements, the true-ring preservation at
  Size 100 and the everyday widths), `SPEC.md`, `TIMING.md`, `DEBTS-verification.md`,
  this file.
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 40 s (458 tests on the
  `--features mcp` lane, 445 on the default lane, 1 ignored — was 456/443). wasm check
  green.
- **Owner-checks:** V96 AMENDED with the new finding and re-check steps
  (DEBTS-verification.md); V94, V84, V66 closed this round by the owner's word
  ("V94, V84, V66 проверил").
- **Commit title:** `Fix: the small-shape hole at huge widths — the fold-safe silhouette band paints solid`



### 2026-12-06 — `Feat:` the history tree says WHICH line drew it — the drawn mode's icon per Line row (owner request)

- **What:** the owner's follow-up to the Line rework: the history tree's line rows all
  showed one generic line emblem — a Straight drag, a Curve polyline and a Bezier were
  indistinguishable. The fix mirrors the Shape-kind payload (2026-12-03): the node's
  kind carries the drawn mode (`ActionKind::Line(LineMode)`), `label()` splits to
  line/curve/bezier (the same words the Tool Log's write-time entries push), and the
  row draws the Line panel's MODE-BUTTON mark from the tree atlas's new line trio —
  the SAME pictures the panel's mode buttons draw (`tree_line_preview` maps the mode
  to the panel icon, `ensure` rasterizes them at `TREE_ICON_PT`), so a row's mark is
  the button the user drew with.
- **Files:** `src/history_tree.rs` (the payload + the label split),
  `src/app/tree_window/paint.rs` (`RowIcon::Line`, the `row_icon` arm, the draw-site
  arm), `src/app/tool_icons.rs` (`TREE_LINE_ICONS`, `tree_line_preview`,
  `tree_line_texture_id`, the Atlas field + the ensure pass),
  `src/app/preview/commit.rs` (the two write sites carry the mode),
  `src/app/tree_window/paint/tests.rs` (ALL_KINDS 12→14, ICON_KINDS 8→10 with the
  three line rows), `src/app/tool_icons/tests/atlas.rs` (the trio test: distinct
  textures / row size / ink; the upload-count pins 41→44 and 40→43, the unique-ids
  chain + `TREE_LINE_ICONS`), `src/app/preview/tests.rs` (the write-side pin: a
  straight drag and both polyline modes land their mode on the node), `SPEC.md`
  (§3.6's icon law gains the line-mode sentence), `TIMING.md`,
  `DEBTS-verification.md` (V97), this file.
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 35 s (460 tests on the
  `--features mcp` lane, 447 on the default lane, 1 ignored — was 458/445). wasm check
  green (42.7 s).
- **Owner-checks:** V97 born (the click-through: the three marks differ and match the
  panel's mode buttons).
- **Commit title:** `Feat: the history tree's line rows draw their drawn mode's icon — straight / curve / Bezier marks`



### 2026-12-06 — `Fix:` the shape preview joins the commit's own raster — the size-100 ellipse's bowtie spikes gone (owner report)

- **What:** the owner's screenshots showed the ELLIPSE PREVIEW (size 100) sprouting bowtie
  fans of dark spikes at the oval's two ends while the committed canvas stayed clean. The
  old preview stroked a sampled oval with egui's feathered stroke: at width 100 the
  stroke's SHRUNK outline inverts inside the tight curvature and the tessellation
  self-intersects — the fans. The commit (tiny-skia's stroker) never spiked, so the
  defect was preview-only. THE FIX (owner request 2026-12-05's mechanism, extended):
  the Shape tool's preview now runs the COMMIT'S OWN RASTERIZER — `tools::shape_scratch`
  (the fill-then-outline paint body extracted as `shapes.rs::paint_shape`, shared by the
  commit and the scratch; the same canvas crop and selection mask) uploaded as the
  overlay texture. Both kinds covered; the diameter-circle flag converts the corners
  exactly like the commit's does; the diameter guides stay egui (measurement aids, not
  paint). A headless egui-tessellation RED probe was abandoned (the 0.37 tessellate path
  needs initialized font machinery in tests); the artifact is documented by the owner's
  screenshots and the fix removes the egui stroke BY CONSTRUCTION — the durable pins are
  the scratch==commit fidelity tests (both kinds × the three placements at width 100,
  ≤ 2 rounding steps — the wide AA fringes double-round), the masked scratch and the
  degenerate mirrors.
- **Files:** `src/tools/shapes.rs` (`paint_shape` extraction, `shape_scratch`,
  `shape_dirty_rect`), `src/tools.rs` (the re-export), `src/app/preview/overlay.rs`
  (the Shape arm → the raster preview; the imports cleaned), `src/app/preview.rs`,
  `src/tools/tests/open_path.rs` (+3 tests), `SPEC.md`, `TIMING.md`,
  `DEBTS-verification.md`, this file.
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 33 s (456 tests on the
  `--features mcp` lane, 443 on the default lane, 1 ignored — was 453/440). wasm check
  green. The ellipse at width 100 in the preview is now the commit's own raster — the
  fans cannot recur, in ANY placement mode.
- **Owner-checks:** V96 born — the shape-preview fidelity click-through
  (DEBTS-verification.md). V95 + V93 closed this round (the owner's word + his own
  folder fix); V94 and V84 rewritten as numbered step-by-step checklists (the owner
  asked for clarity).
- **Commit title:** `Fix: the shape preview runs the commit's own rasterizer — the size-100 ellipse's bowtie spikes gone`



### 2026-12-06 — `Feat:` the line rework — Bezier, pre-commit vertex editing, per-end caps, round joins, the preview = the commit's own raster (owner request)

- **What:** the owner's line round, five asks in one pass. (1) VERTEX EDITING before the
  commit: a press near a placed anchor (or a Bezier handle) grabs it — the pure
  `preview.rs::grab_at`, handles first, an 8-pt SCREEN radius scaled into canvas units — and
  the drag moves it live; a moved anchor carries its handles. (2) THE BEZIER joins
  `LineMode` (the third panel button): click = corner anchor, press–drag = the pen-tool
  symmetric handle pull (a half-pixel pull stays a corner), the commit rasterizes the cubic
  chain through the handles (`rasterize_bezier`); Enter/double-click/right-click commit,
  Esc cancels, Backspace pops. (3) THE ICON SWAP: the polyline mode's old smooth emblem
  moves to the Bezier button; the polyline carries a NEW sharp zigzag (`draw_polyline_icon`)
  — the five-icon set dumped and LOOKED at. (4) THE SCREENSHOTS' DEFECTS: the committed
  corners stroke with `LineJoin::Round` (the miter spikes gone — RED-proven: the spike
  probe passes under Round, fails under Miter), and the preview now IS the commit's own
  rasterizer (`polyline_scratch`/`bezier_scratch` — the same path builders, stroke painter,
  canvas crop and selection mask, uploaded per frame as an overlay texture via the canvas
  texture's own mapping) — the oversized start circle and the missing end cap cannot recur.
  (5) PER-END CAPS: `LineCaps` { start, end } (both on = the default look), the panel's
  "Caps:" row of two checkbox-buttons with icons (left = START, right = END); the commit
  strokes butt + fills an OUTWARD half-disk per rounded end (never overlaps the body —
  translucent-safe); a degenerate dot draws nothing when both caps are off (the no-op rule).
  Durable law: SPEC §3.2's new paragraph; the stamps: the atlas's line set widened
  [2] → [5].
- **Files:** `src/tools.rs` (LineMode::Bezier, BezierAnchor, LineCaps, ToolState::line_caps),
  `src/tools/shapes.rs` (round joins, the caps painter, `rasterize_bezier`, the two
  scratches), `src/app.rs` (the preview_stroke_tex field), `src/app/preview.rs` (the
  multi-point state: anchors, `Grab`, the drag FSM, `grab_at`), `src/app/preview/commit.rs`,
  `src/app/preview/overlay.rs` (the raster preview + the markers), `src/tools.rs` re-exports,
  `src/app/tool_icons.rs` (+ atlas [5]), `src/app/tool_icons/draw.rs`,
  `src/app/tool_icons/draw/panels.rs`, `src/app/windows/settings_panel.rs`, the tests
  (`tools/tests/open_path.rs` NEW, `app/preview/tests.rs`, `tools/tests.rs`,
  `tools/tests/stroke_size.rs`, `app/tool_icons/tests/{atlas,line_panel}.rs`,
  `app/windows/tests/settings_panel.rs`), `SPEC.md`, `TIMING.md`,
  `DEBTS-verification.md`, this file.
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 36 s (453 tests on the
  `--features mcp` lane, 440 on the default lane, 1 ignored — was 443 mcp / 430 default).
  +13 net tests: the 6-test `tools/tests/open_path.rs` topic (joins RED-proven under
  Miter, caps, bezier hull, scratch fidelity ≤ 1 rounding step, the masked scratch), the
  grab contract, the caps-snapshot commit, the panel's three-button rows, the icon set
  (the one-geometry rule moved to Bezier, the zigzag's corner box, the cap marks). wasm
  check green. The icon dump (`--ignored icons_dump`) rendered and LOOKED at: all five
  line icons read apart at 24 px.
- **Owner-checks:** V95 born — the line rework click-through (DEBTS-verification.md).
- **Commit title:** `Feat: the line rework — Bezier mode, vertex editing, per-end caps, round joins, the preview = the commit's own raster`
 (Compacted 2026-12-05, a twenty-first time: the icon-quad-snap entry moved verbatim to PROGRESS-archive.md; the newest 4 stay.)


### 2026-12-04 — `Assets:` the owner's hand-drawn app-icon SVG lands in assets/ (asset-only round)

- **What:** the owner's 512×512 Inkscape drawing (uploaded as drawing.zip) added to the
  repo BYTE-IDENTICAL as `assets/icon.svg` — the future APPLICATION icon; no code
  consumes it and none was written (the owner's explicit scope for this round: no build,
  no tests, no icon-wiring code — that is a later task). The NEW top-level `assets/`
  directory carries `assets/README.md`, the durable provenance marker the owner asked
  for: the image is HAND-DRAWN BY THE OWNER — a human drawing, NOT AI-generated — and no
  tooling may regenerate or redraw it (any edit to these files is the owner's own hand
  edit). The directory itself is born PENDING the owner's sign-off (the AGENTS.md
  no-new-top-level-dirs rule) — V93.
- **Files:** `assets/icon.svg` (NEW, byte-identical, sha256 b3b50c6e…),
  `assets/README.md` (NEW, the human-authorship marker), `DEBTS-verification.md` (V93
  born), `PROGRESS-archive.md` (the seventh-pass entry moved verbatim — this file's
  compaction), this file.
- **Verified:** `bash scripts/rules.sh` — HARD RULES GREEN (grep-level). NO cargo/build/
  test command ran, on the OWNER'S explicit order for this round (nothing gets built and
  nothing gets tested; the diff carries no Rust/Cargo/web content, so the cargo gates
  have nothing to see); the verification stamp below keeps its 2026-12-03 state on
  purpose. Delivery: `bash scripts/deliver.sh origin/master` — both byte-compares MATCH,
  sizes + sha256 printed in the reply (base a44a133).
- **Owner-checks:** V93 born — approve the NEW top-level `assets/` directory and the
  `assets/README.md` wording (DEBTS-verification.md).
- **Commit title:** `Assets: the owner's hand-drawn icon SVG lands in assets/`

### 2026-12-05 — `Fix:` the no-op gesture rule — nothing written on the canvas records no history node (owner request)

- **What:** pencil/brush (and nearly every gesture tool) used to record a history node even
  when the gesture changed NOTHING — a stray click outside the canvas, a stroke entirely
  outside it. The rule is now the Fill tool's zero-written-bbox guard (2026-11-23)
  generalized: a gesture that writes NO pixel of the active layer records no node and no
  Tool Log row. The paint primitives report their writes honestly (`None` on a no-write
  rasterization): `draw_segment`'s pencil and `rasterize_smooth_pieces`'s pencil (per-plot
  write tracking — masked-out plots included), `StrokeWet::composite_region` (the region can
  still touch the mask's tight bounds with the ink entirely outside it),
  `rasterize_text` (out-of-bounds glyph pixels — which also fixes the garbage dirty rect
  the old bbox arithmetic produced for an anchor left of the canvas). The commits gate the
  node on the write: the freehand release via the new `App::stroke_painted` flag (set by the
  paint tails, reset with the gesture state), the Line/Shape/Curve commits and the Text
  commit inside their existing `if let Some(dirty)`, and the Select move's ZERO-OFFSET
  release (a plain click inside the selection — the lift stamps right back, so it used to
  record a byte-identical "Selection moved" node). Durable law: SPEC §3.5 step 3, §3.6
  first bullet, §3.13 Move; the `input.rs` header carries the rule. The MCP pencil stroke
  still records unconditionally — scripted strokes are deliberate commands and MCP is the
  owner-closed V8 tool.
- **Files:** `src/tools.rs` (draw_segment's pencil write tracking), `src/tools/smooth.rs`,
  `src/tools/wet.rs`, `src/text.rs`, `src/app.rs` (the `stroke_painted` field),
  `src/app/input.rs`, `src/app/preview/commit.rs`, `src/app/text_tool.rs` (+ its NEW
  `tests.rs`), `src/app/selection.rs`, the tests (`tools/tests/noop.rs` NEW topic,
  `app/input/tests.rs`, `app/preview/tests.rs`, `app/selection/tests.rs`,
  `app/text_tool/tests.rs` NEW, `app/camera/tests/touch_gesture_pass.rs` — the tap-release
  test marks the press dot's write), `SPEC.md`, `TIMING.md`, `DEBTS-verification.md`, this
  file.
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 34 s (443 tests on the
  `--features mcp` lane, 430 on the default lane, 1 ignored — was 427 mcp / 414 default).
  +16 tests: the 5-test `tools/tests/noop.rs` topic, 4 input, 3 preview, 1 selection,
  3 text_tool; 11 of them proven RED on the unfixed tree live, the 5 others pin the
  unchanged behavior. One existing trail-batching test relaxed: a chunk whose every plot is
  a dedupe duplicate now returns `None` legitimately (it writes nothing). No wasm check —
  the diff touches no web-facing code.
- **Owner-checks:** V94 born — the no-op gesture click-through on Windows/web
  (DEBTS-verification.md).
- **Commit title:** `Fix: the no-op gesture rule — nothing written on the canvas records no history node`


### 2026-12-04 — `Assets:` the folder is renamed to assets/made-without-ai/ (the owner's verbatim pick); four checks verified, V8 closed

- **What:** the owner picked the folder name himself — `assets/made-without-ai/`, applied
  VERBATIM as he typed it; the reply flags that "whithout" reads as a typo of "without" — a
  one-word rename to `made-without-ai` is ready on his word. Verified items land: V92 (crisp
  icons at fractional scaling), V91 (history tree's extended icon rows), V85 (BMP + pinch/
  rotation pass), V81 (span-scanline fill) — verified 2026-12-04 via chat, rows leave the open
  table for the Resolved list. V8 (MCP on Windows) is CLOSED by owner decision: he will neither
  check nor use it (MCP stays an agent-side development convenience). Housekeeping in the same
  edit: the already-verified rows that lingered in the open table (V67-V75, V26/V28/V29/V31,
  V33-V35, V37, V40) moved to the Resolved list with their recorded dates — V32 STAYS (its row's
  note: kept as an anchor row), V30 stays parked, V84/V80/V66/V46 stay open. The ask convention
  changed (owner decision): NO staleness flags or age commentary in asks — AGENTS.md "Debts"
  rule 2 amended in place.
- **Files:** `assets/made-without-ai/icon.svg` (renamed, untouched bytes),
  `DEBTS-verification.md` (V93 amended; V92/V91/V85/V81 + V8 + the lingering verified rows ->
  Resolved), `AGENTS.md` (Debts rule 2: no age flags in the ask), this file.
- **Verified:** `bash scripts/rules.sh` — HARD RULES GREEN (grep-level). NO cargo/build/test
  command ran — the owner's standing order for these rounds stands; the verification stamp keeps
  its 2026-12-03 state on purpose. Delivery: `bash scripts/deliver.sh a8582a4` — the base is the
  PRE-EDIT tree snapshot (= the round-2 delivered state; the owner still has NOT committed), both
  byte-compares MATCH, sizes + sha256 in the reply.
- **Owner-checks:** V93 (amended) — approve the final folder name (verbatim `made-without-ai`
  vs the corrected `made-without-ai`) + the no-README decision, and eyeball the shipped SVG once.
- **Commit title:** `Assets: the asset folder is renamed to made-without-ai, verified checks move to Resolved, V8 closed`

### 2026-12-04 — `Assets:` the icon drawing moves into assets/hand-drawn/ — the folder name carries the marker, the README is dropped

- **What:** the owner corrected the round-1 scope: only THE ICON is hand-made — the
  "everything under assets/ is owner-drawn" claim was the agent's invention, not his
  words. The drawing moves `assets/icon.svg` -> `assets/hand-drawn/icon.svg`
  (byte-identical, sha256 b3b50c6e…), and the round-1 `assets/README.md` is DELETED per
  the owner's preference: a folder NAMED hand-drawn carries the human-authorship marker
  itself — no prose needed next to the file. The durable record (what the asset is, who
  made it, when, the no-redraw rule) lives HERE and in V93 — PROGRESS.md being the
  git-history substitute. Name alternatives offered in chat: `human-made`, `human-drawn`,
  `owner-drawn`, `handmade`.
- **Files:** `assets/hand-drawn/icon.svg` (the moved, untouched drawing), `assets/README.md`
  (DELETED — superseded by the folder name), `DEBTS-verification.md` (V93 amended to the new
  path + the naming decision), `DEBTS-functional.md` (F22 moved to the Paid list — paid
  2026-11-23 but lingering open, rule 6), `PROBLEMS.md` (friction entry: round-1's truncated
  mandatory reads), `PROGRESS-archive.md` (the two oldest Log entries moved verbatim — this
  file's compaction), this file.
- **Verified:** `bash scripts/rules.sh` — HARD RULES GREEN (grep-level). NO cargo/build/test
  command ran — the owner's standing order for these rounds (nothing gets built or tested;
  the diff carries no Rust/Cargo/web content); the verification stamp keeps its 2026-12-03
  state on purpose. Delivery: `bash scripts/deliver.sh b0df7ce` — the base is the PRE-EDIT
  tree snapshot (write-tree + a throwaway commit; the owner has NOT committed round 1, so
  the patch stacks on his uncommitted tree byte-matching round-1's russet.zip); both
  byte-compares MATCH, sizes + sha256 in the reply.
- **Owner-checks:** V93 (amended) — approve the `assets/hand-drawn/` name + the no-README
  decision, and eyeball the shipped SVG once (DEBTS-verification.md).
- **Commit title:** `Assets: the icon drawing moves into assets/hand-drawn/, the README marker is dropped`

### 2026-12-03 — `Fix:` the icon quads snap to the physical pixel grid — the fractional-scale blur gone (owner request)

- **What:** egui's tessellator rounds TEXT and rect shapes to the physical pixel grid but
  passes IMAGE MESHES (`painter.image`) through VERBATIM (`tessellator.rs`: `Shape::Mesh`
  appends as-is) — the icon quads painted at layout-derived fractional points landed
  BETWEEN physical pixels and the LINEAR sampler blended neighboring texels into every
  edge; a fractional quad SIZE (24 pt × ppp 1.1 = 26.4 px over the 26 px raster)
  additionally resampled the whole picture: the reported blur. egui's own cure for SVG
  was studied in the installed 0.37 sources and adapted: `Image::paint_at` rounds the
  destination rect (`rect.round_to_pixels(ppp)`) and rasterizes at EXACTLY
  `(ppp × rect.size()).round()` pixels ("important for getting crisp SVGs"; the
  egui_extras SVG loader renders through resvg at precisely the requested pixel size).
  The atlas KEEPS its pre-rasterized `ensure` pass and adopts the contract: the new
  `tool_icons::paint_icon` snaps the quad's top-left to an integral PHYSICAL pixel and
  its size to the raster's own pixel count — one texel per pixel at any scale (bilinear
  at 1:1 is an identity), ≤0.75 px center drift. Both icon paint sites ride it (the
  buttons' `icon_button_state`, the tree's row painter); the canvas/checker quads are
  untouched (their zoom sampling machinery is deliberate, not an icon concern). The
  durable fact moved to `docs/agents/egui-quirks.md` (image meshes never rounded; plus
  the two headless-test traps found on the way: fresh areas paint nothing on the first
  pass, and `Area::fade_in` defaults ON — the mesh tint reads mid-fade gray).
- **Files:** `src/app/tool_icons.rs` (`paint_icon` + `snapped_icon_rect` + the module doc),
  `src/app/windows/settings_panel.rs`, `src/app/tree_window/paint.rs`, the tests
  (`tool_icons/tests/atlas.rs`, `windows/tests/icon_snap.rs` NEW topic,
  `windows/tests.rs`, `tree_window/paint/tests.rs`), `docs/agents/egui-quirks.md`,
  `DEBTS-verification.md`, this file.
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 30 s (427 tests — was 424,
  +3; `--features mcp` green). All three new tests proven RED on the unsnapped
  implementation (checked live, then the snap restored). The GUI probes on the same
  binary under Xvfb: `visual_driver.py` ALL SCENARIOS GREEN; `gui_tree_icon_check.sh`
  PROBE PASS (the 2026-11-21 and the 2026-12-03 windows); a 1.25× smoke
  (`WINIT_X11_SCALE_FACTOR=1.25 --atlas-test`) screenshot-inspected: crisp 1 px
  speckle rings, sharp emblems, no layout damage.
- **Owner-checks:** V92 born (the crispness on the owner's Windows at HIS scaling —
  DEBTS-verification.md).
- **Commit title:** `Fix: the icon quads snap to the physical pixel grid — the blur is gone`

### 2026-12-03 — `Feat:` the history tree's icon rows gain the fill, the shapes, the line and the text (owner request)

- **What:** the History Tree rows draw icons for the owner's five (on top of the 2026-11-21
  pencil/brush/eraser set — nothing else in the tree touched): the FILL, LINE and TEXT rows
  draw their TOOLS' emblems (already in the tree atlas), and each SHAPE row draws the DRAWN
  KIND's preview — the gray square for a rectangle commit, the gray circle for an ellipse.
  To tell the two apart a shape commit now RECORDS its kind: `ActionKind::Shape(ShapeKind)`
  (the resize/crop payload pattern; the label and the MCP dump keep the "shape" word). The
  tree atlas gains exactly two textures — the Shape panel's kind-button drawings
  (`ShapeIcon::Rectangle`/`Ellipse`) rasterized at `TREE_ICON_PT` in the same `ensure` pass
  (`TREE_SHAPE_ICONS`, `tree_shape_texture_id`); `row_icon` returns the new private
  `RowIcon` (Tool | Shape kind), the word stays the fallback.
- **Files:** `src/history_tree.rs`, `src/app/preview/commit.rs`, `src/app/tool_icons.rs`,
  `src/app/tree_window/paint.rs`, the tests (`paint/tests.rs`, `tool_icons/tests/atlas.rs`,
  `history_tree/tests.rs`, `layers/tests.rs`), `scripts/gui_tree_icon_check.sh` (the probe
  grew the five gestures: fill click, line drag, shape rect drag, the panel blob-scan +
  Ellipse kind click + ellipse drag, text type-and-Enter; + pixel windows for the liquid
  blue, the gray-160 previews and the ink strokes), `SPEC.md` §3.6 row format,
  `DEBTS-verification.md`, this file.
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN, 34 s (fmt; clippy -D warnings;
  424 tests green — was 423, +2 new -1 rewritten; `--features mcp` green). The GUI probe on
  the same binary under Xvfb: `bash scripts/gui_tree_icon_check.sh target/debug/russet` —
  PROBE PASS (rails/gold/pink as before; the new rows' fill_blue=19, gray160=100, ink64=326;
  the tree screenshot inspected by eye: all ten rows draw the right picture).
- **Owner-checks:** V91 born (the five rows' look — DEBTS-verification.md). In the SAME
  edit: V90, V89, V87, V86 closed as owner-verified in chat ("Я проверил V87, V89, V90, V86").
- **Commit title:** `Feat: the history tree's icon rows gain the fill, the shapes, the line and the text`


### 2026-12-02 — `Fix:` the fill icon's final pass — variant 2's can, variant 1's drop, the 1.5x band, the parallelism pinned (owner request)

- **What:** the owner's pick applied, no more clones: `draw_fill` calls
  `draw_fill_can(.., 10.0, 20.0)` — candidate 2's clockwise tilt (the axis
  55 deg off horizontal, the handle lean 20 deg, carried rigidly) — with
  candidate 1's textbook drop kept (his call: "there it is better"). The
  band grows the requested 1.5x: 2.9 -> 4.35, still centered (t
  3.625..7.975 about the axis midpoint 5.8), built by the new pure
  `label_band` helper. His skew suspicion re-checked twice: the NEW
  geometry test (NEW `src/app/tool_icons/draw/tools/tests.rs`) pins the
  band EXACTLY parallel to the lid and the base for any axis (both chords
  are the mouth edge translated along the axis; cross-products < 1e-4;
  square ends; centered midpoints; width exactly 4.35 — the durable fact's
  canonical home is the `label_band` doc), and the re-derived 96 px probes
  confirm the real placement. The 24 px button's perceived skew is
  rasterization AA on the raw color boundary — geometry carries none.
- **Files:** `src/app/tool_icons/draw/tools.rs` (final `draw_fill`,
  `label_band`, the `tests` child declaration), NEW
  `src/app/tool_icons/draw/tools/tests.rs` (+1 test),
  `src/app/tool_icons/tests/drawings.rs` (the fill probes re-derived).
- **Verified:** rules.sh HARD-green; `cargo fmt --check` clean; verify.sh
  ALL GATES GREEN (clippy -D warnings default + mcp + fill-bench, 421
  tests green) — 25 s hot; the icons_dump render (256 px + 24 px)
  eyeballed, the PNG sheet in the reply.
- **Owner-checks:** V89 born (the final look — his call); V88 resolved
  (the pick is made).
- **Commit title:** `Fix: the fill icon's final pass — variant 2's can, variant 1's drop, the 1.5x band, the parallelism pinned`

### 2026-12-03 — `Fix:` the fill icon's seventh pass — the two-tone label, the corner drop, the longer handle (owner request)

- **What:** the owner's three tweaks on the shipped final look, no clones:
  (1) the band's SHADOW half (the left one, over the dark metal facet)
  overpaints the new `FILL_LIQUID_SHADOW` — the light blue scaled by the
  facets' own ~0.80 ratio (95/168/220 -> 76/136/180) — the split seam on
  the axis line m -> base where the facets part, drawn OVER the full band
  so the seam's AA blends blue into blue (no facet hairline through);
  (2) the drop's hang point = the mouth's LEFT CORNER itself (the old
  pour chord's midpoint 1.25 along the lip / 0.3 past the rim is gone):
  left 1.20 and lower 0.47, the tip aimed "at the square's corner, at the
  outline's center" — the corner vertex IS the outline's centerline, so
  the tip tucks into the rim ink with no hairline gap by construction;
  the belly's left edge lands at x 1.02 (the fifth-pass oversized-belly
  guard re-pinned as an x-0.80 left-margin probe); (3) the bail handle
  7.5 -> 8.25 = 1.42x the can's radius (the root 2.6 and the lean 20 deg
  stay; the top ink reaches y ~1.05, still short of the top edge — the
  gap probe re-pinned at 0.90 and a new top-presence probe pins the
  growth). +2 geometry tests (`draw/tools/tests.rs`: the halves split
  GAP-FREE along the axis and tile the full band exactly; the hang point
  lands on the corner, left of and below the old anchor); the 96 px fill
  probe rewritten in place (the two-tone boxes + the total-split absence
  checks, the corner neck, the flank crossing at (5.9..6.1, 14.1..14.5)).
- **Files:** `src/app/tool_icons/draw/tools.rs` (the shadow half, the
  corner hang point, the handle length), `src/app/tool_icons/draw/tools/
  tests.rs` (+2), `src/app/tool_icons/tests/drawings.rs` (the fill
  probes re-derived; the test renamed for the two-tone band).
- **Verified:** rules.sh HARD-green; `cargo fmt --check` clean; verify.sh
  ALL GATES GREEN (clippy -D warnings default + mcp + fill-bench, 423
  tests green) — 92 s hot; the renders at 16/24/32/48/96/256 px eyeballed:
  the two-tone reads at the 24 px button, the drop pours out of the
  corner ink with no gap, the preview sheet in the reply.
- **Owner-checks:** V90 born (the seventh pass's look — his call).
- **Commit title:** `Fix: the fill icon's seventh pass — the two-tone label, the corner drop, the longer handle`

### 2026-12-02 — `Fix:` the fill icon's fifth pass — the square can, the label band, the longer handle, the classic drop (owner request; 3 candidates)

- **What:** the owner's fifth-pass requests (translated from his chat
  Russian): the bucket becomes a SQUARE — the side taken from the
  rectangle's SMALLER side (the 11.6 mouth edge; the axis half
  6.9 -> 5.8, the corners now (3.80,12)/(12,3.80)/(20.20,12)/(12,20.20));
  a label STRIPE on the can in the drop's color; the bail handle LONGER
  and its root a bit further from the lid; the current drop deleted
  TOGETHER WITH THE STREAM, replaced by a CLASSIC water drop hanging from
  where the stream started (the pour chord at the left lip, the tip
  tucked 0.3 past the rim), 1.5x the old size (belly 2.8 -> 4.2, neck
  2.55 -> 3.83), drawn over everything (no collision concern). Dev
  pipeline shortcut (owner authorization, THIS round only): the
  iterations ran on the ignored `icons_dump` raster test alone; the full
  gate once at the end. THREE candidates rendered for the owner's pick;
  this tree ships CANDIDATE 1 (the wide wrap band t 7.5-9.7 + the
  straight 10-degree handle 7.5 long rooted 2.6 down + the balanced
  drop); candidates 2 (double rings + arced bail + plumper drop) and 3
  (the half label panel on the light facet + the vertical handle + the
  slimmer drop) are parked as ready swap-ins in the agent workspace.
- **Files:** `src/app/tool_icons/draw/tools.rs` (`draw_fill` rewritten),
  `src/app/tool_icons/tests/drawings.rs` (the fill test rewritten in
  place: the square-corner probes, the band-on-both-facets and
  band-bounded-by-the-rim probes, the longer-handle root/span/top-gap
  probes, the drop neck/belly/over-the-flank z-order probes, the
  gone-stream emptiness probes; 96 px), `DEBTS-verification.md` (V88
  amended to the fifth pass), `TIMING.md`, `PROGRESS.md`.
- **Verified:** the three candidates iterated on REAL raster dumps (the
  ignored `icons_dump` test, 256 px + 24 px per candidate; the geometry
  pre-computed numerically — the square corners, the band/drop clearance
  4.7 vs r 4.2, every belly bottom above b1 y 20.20). FULL gate
  `bash scripts/verify.sh` ALL GREEN (92 s): rules.sh HARD-green, fmt
  clean, clippy `-D warnings` (default + mcp + fill-bench), 420 tests
  green (± `--features mcp`). No wasm check — pure drawing code, no
  web-facing path.
- **Owner-checks:** V88 amended (the icon's look, native or web — now
  judging the FIFTH pass: the square can + the band + the longer handle
  + the classic drop; plus the PICK among candidates 1/2/3). Open: V88,
  V87, V86, V85 (the 4 newest of 8 open).
- **Commit title:** `Fix: the fill icon's square can, label band, longer handle and classic drop`

### 2026-12-02 — `Fix:` the fill icon's fourth pass — the standalone teardrop back, the bail handle re-rooted on the wall (owner request)

- **What:** the owner's verdict on the third pass ("not good enough yet"):
  the drop was RUINED by fusing it with the jet — "like the previous
  iteration, only bigger; leave the stream up to the drop as is; a
  collision doesn't matter — draw the drop LAST and it covers the stream's
  flaws" — and the handle was made wrong — "it must not reach the can's
  top; it is too short — a touch longer than the can's radius (half the
  top/bottom edge's length); and it must be drawn over everything, because
  it attaches to the VISIBLE part of the wall". The redraw: the pour
  UNTOUCHED; the second-pass standalone teardrop back (the pointed top
  hanging from the jet's end, two tangent-joined quad tapers a side, the
  full circular belly arc, belly 2.8), filled AFTER the jet, its tip
  tucked 0.35 into the jet's end chord, its bottom (20.7) ABOVE the can's
  lowest corner (b1 y 20.98 — the new rule); the bail strip's root moved
  ONTO the wall (2.0 down the axis — a ~1.4 facet gap to the rim's ink),
  5.1 -> 6.2 long (radius 5.8 + 0.4), still 10 degrees up-and-right, drawn
  LAST over facets/rim/jet/drop. V88 amended (the fourth-pass look).
- **Files:** `src/app/tool_icons/draw/tools.rs` (`draw_fill` rewritten),
  `src/app/tool_icons/tests/drawings.rs` (the fill test rewritten in
  place: the drop/tip/belly/bottom-rule probes, the wall-root + the
  strip-over-facets z-order probes, the top-gap box re-aimed; 96 px),
  `DEBTS-verification.md` (V88 amended), `PROGRESS.md`.
- **Verified:** iterated on REAL raster dumps (256/24/16 px, light+dark,
  zoom crops of the handle root and the drop/corner clearance; the
  geometry pre-checked numerically — the tangents, the gaps, the bottom
  rule). FULL gate `bash scripts/verify.sh` ALL GREEN (25 s, hot):
  rules.sh HARD-green, fmt clean, clippy `-D warnings` (default + mcp +
  fill-bench), 420 tests green (± `--features mcp`). No wasm check —
  pure drawing code, no web-facing path.
- **Owner-checks:** V88 amended (the icon's look, native or web — now
  judging the FOURTH pass: the standalone big teardrop, the wall-rooted
  longer handle over everything). Open: V88, V87, V86, V85 (the 4 newest
  of 8 open).
- **Commit title:** `Fix: the fill icon's standalone teardrop and the wall-rooted bail handle`

### 2026-12-02 — `Fix:` the fill icon's third pass — the closed lid, the bail handle, the bigger can, the doubled drop (owner request)

- **What:** the owner's verdict on the second pass ("significantly better,
  but…", translated): the open lid must NOT be visible — no ellipse, the
  lid stroked like the bottom; the stream ~1.5x thinner; the drop 2x
  bigger; the can EVEN bigger (the corners almost touching the icon's
  edges, nothing clipped); plus a bail handle — a strip from the
  top-center rising up and a touch right at 5-15 degrees, its tip short
  of the very top (the little gap), the held-while-pouring pose. The
  redraw: the mouth disc and the paint surface GONE — all four edges
  stroked alike, a closed rotated rectangle
  (axis 10.0 -> 13.8, mouth 9.4 -> 11.6, corners symmetric about (12,12));
  the ink bail strip rises 5.1 at 10 degrees off vertical from the top
  edge's midpoint; the pour thins (chord 2.15 -> 1.4, fall 1.5 -> 0.9),
  crests the mouth edge just inside the LEFT lip (over the rim, the lip's
  corner and the flank's first stretch) and flows SEAMLESSLY into the
  doubled teardrop (belly 1.4 -> 2.8) — the drop's top IS the jet's end
  chord, overlapping the jet's bottom by 0.25 to kill the AA seam. Two
  winding-rule traps (the `f32::sin_cos` order; a crossed dive boundary)
  fixed and documented in the code.
- **Files:** `src/app/tool_icons/draw/tools.rs` (`draw_fill` rewritten),
  `src/app/tool_icons/tests/drawings.rs` (the fill test rewritten in
  place: the closed-lid, handle-strip and top-gap probes, the new
  corner/crest/jet/drop boxes, the emptiness probes; 96 px — the 0.9-unit
  jet's AA core never reaches the pure palette color at 48 px),
  `DEBTS-verification.md` (V88 amended), `PROGRESS.md`.
- **Verified:** the design iterated on REAL raster dumps (six rounds:
  256/24/16 px, light and dark, zoom crops; the junction pixel-probed
  continuous). FULL gate `bash scripts/verify.sh` ALL GREEN (26 s, hot) —
  rules.sh HARD-green, fmt clean, clippy `-D warnings` (default + mcp +
  fill-bench), 420 tests green (± `--features mcp`). No wasm check — pure
  drawing code, no web-facing path.
- **Owner-checks:** V88 amended (the icon's look, native or web — now
  judging the THIRD pass: the closed lid, the bail handle, the bigger can,
  the doubled drop). Open: V88, V87, V86, V85 (the 4 newest of 8 open).
- **Commit title:** `Fix: the fill icon's closed lid, bail handle, bigger can and doubled drop`

### 2026-12-02 — `Fix:` the fill icon's can grows, centers, and pours only a little — the hole on top, the rounded drop back (owner's second pass)

- **What:** the owner rejected the first pour redraw: "the paint can is too
  small, it looks like it was flipped over and ALL its paint pours out; on
  the classic icons the hole in the paint bucket is ON TOP and only a
  LITTLE pours out — that little can be the rounded drop you mentioned;
  and the can must sit EXACTLY at the icon's center" (translated). The
  redraw: the can's rectangle now spans axis 10.0, radius 4.7, its four
  corners symmetric about (12, 12) (the old corners sat up-right of
  center); the can LEANS LEFT — the mouth (ONE dark disc, rim ring + hole
  merged, the liquid surface visible inside, full to the brim) sits on its
  top-left; the pour is a THIN ribbon cresting the LEFT lip (the root
  chord starts ON the paint surface, crosses the rim 0.55 past the lip —
  the crest paints over the rim) and falls past the left flank into the
  well-rounded teardrop (quad tapers + a full belly arc — no straight
  facets, the standing "not angular up close" rule); the puddle and the
  first pass's base-side bail handle are GONE (the handle read as a ring
  punched into the base; the classic can carries none). The puddle's
  `ellipse_pts` primitive is removed (dead — the tilted mouth uses a local
  tilt-ellipse grid); the facets/ink/liquid palette is unchanged.
- **Files:** `src/app/tool_icons/draw/tools.rs` (`draw_fill` rewritten),
  `src/app/tool_icons/primitives.rs` (-`ellipse_pts` + its doc line),
  `src/app/tool_icons.rs` (the use line), `src/app/tool_icons/tests/drawings.rs`
  (the fill test rewritten in place: the four center-symmetric corner
  probes, the mouth/surface boxes, the crest/ribbon/drop boxes, the
  no-puddle and no-lower-right-paint emptiness probes),
  `DEBTS-verification.md` (V88 amended), `PROGRESS.md`.
- **Verified:** the design iterated on REAL raster dumps (five rounds,
  256 px design view + the real 24 px button + the 16 px tree row, light
  and dark button backgrounds, zoom crops of the mouth and the pour), the
  mouth rays pixel-probed to confirm the rim disc's coverage. FULL gate
  `bash scripts/verify.sh` ALL GREEN (27 s, hot) — rules.sh HARD-green,
  fmt clean, clippy `-D warnings` (default + mcp + fill-bench),
  `cargo test --profile gates` 420 green / `--features mcp` green (the
  fill test rewritten in place, the count unchanged). No wasm check —
  pure drawing code, no web-facing path.
- **Owner-checks:** V88 amended (the icon's look: the Tools window's Fill
  button and the History Tree's fill rows, native or web — now judging the
  SECOND pass: the big centered can, the hole on top, the little pour with
  the rounded drop). Open: V88, V87, V86, V85 (the 4 newest of 8 open).
- **Commit title:** `Fix: the fill icon's can grows, centers, and pours only a little (hole on top, rounded drop)`

### 2026-12-02 — `Fix:` the duplicate press pass no longer cancels the select gesture — rect/lasso/move selection works on the phone (owner's fifth report)

- **What:** the owner's phone report: rectangle and lasso selection did
  not work on web on a smartphone — no marquee, no lasso path, no
  selection ever appeared. Root cause, the same family one layer up
  from the fourth pass: the Select handler still received
  `dispatch_suppressed` as its `panning` parameter, and its first act
  on a suppressed pass is `cancel_select_gesture()` — so every tap's
  touchstart pass (the emulated press, marked `press_duplicate`)
  killed the region/move gesture the browser's real `pointerdown`
  pass had legitimately started one pass earlier, before the gesture
  could track a single move; the release had nothing to apply. The
  Wand worked throughout (it applies AT PRESS — pass one), which hid
  the breakage from the click-tool legs of the earlier fixes. The fix
  completes the fourth pass's split for the Select tool:
  `draw_canvas` passes `panning` (the REAL Space/middle pan and the
  touch session — a pending region drag is dropped, a lifted move is
  restored, exactly as before) and `dispatch_suppressed` separately;
  `handle_select_input` gates only its gesture-less press dispatch on
  the suppression (the Wand stays once-per-tap — the Fill rule),
  while the in-flight MoveDrag/RectDrag/LassoDrag arms run
  unsuppressed (they only track and commit). The two-finger takeover
  still cancels the select gesture — the poisoned session IS a real
  `panning`.
- **Files:** `src/app.rs` (the draw_canvas call site + the comment),
  `src/app/selection.rs` (the two-flag signature, the pan-gate
  comment, the suppression gate at the press routing),
  `src/app/camera/tests/touch_takeover_web.rs` (+5 staggered-pipeline
  tests: rect, lasso, move, the wand-once guard, the two-finger
  selects-nothing guard), `SPEC.md` (§3.4 fifth pass),
  `docs/agents/egui-quirks.md` (the fifth-pass quirk),
  `DEBTS-verification.md` (V87 born), `PROGRESS.md`, `TIMING.md`.
- **Verified:** RED-before-fix proven — the three drag tests were written
  FIRST and run on the still-unfixed tree, failing at exactly the
  "the duplicate press pass must not cancel …" asserts; then the fix
  landed and the FULL gate `bash scripts/verify.sh` ran ALL GREEN — rules.sh HARD-green, fmt clean, clippy `-D warnings` ×
  default/mcp/fill-bench, `cargo test --profile gates` 420 green
  (+5 of this round) / `--features mcp` 420 green. No WASM check —
  platform-neutral Rust (no `web/`, no cfg paths, no trunk config).
- **Owner-checks:** V87 born (the phone retest legs: the rect marquee,
  the lasso sweep, the selection move drag, the wand-once, the
  two-finger selects-nothing). Open: V87, V86, V85, V84 (the 4 newest
  of 7 open).
- **Commit title:** `Fix: the select tool gets the duplicate-press split — rect/lasso/move drags work on the phone`

### 2026-12-02 — `Feat:` the fill icon becomes the classic tilted paint-bucket pour (owner request)

- **What:** the owner's icon request: the Fill tool's glyph kept bothering
  him — the upright pail and the four-corner diamond drop were neither the
  classic look nor clean up close. The redraw follows the old Microsoft
  Paint / Paint.NET fill icons: the cylindrical pail TILTED 45 degrees
  (reading as a rotated rectangle, mouth toward the lower left, a floating
  bail handle over the base side), the paint POURING from the lip toward
  the LOWER LEFT — the right-to-left flow he asked for ("so users don't
  get the unpleasant feeling that something is wrong") — and landing in a
  puddle; the angular diamond drop is GONE (he left the droplet's fate
  open — "or don't use a droplet at all… I'll iterate on this result"; a
  rounded-teardrop variant is a prepared one-edit swap). The stream and
  the puddle are FLAT paint (no ink outline — the old liquid band's
  convention); the palette keeps the set's colors (the metal facets, the
  dark rim, the pipette's liquid blue, the shared ink). The puddle
  samples a new `ellipse_pts` point-grid helper in the primitives.
- **Files:** `src/app/tool_icons/draw/tools.rs` (`draw_fill` rewritten),
  `src/app/tool_icons/primitives.rs` (+`ellipse_pts`),
  `src/app/tool_icons.rs` (the use line), `src/app/tool_icons/tests/drawings.rs`
  (the fill test rewritten in place: the tilt's corner probes, the
  stream/puddle color boxes, the old drop's corner must stay EMPTY),
  `DEBTS-verification.md` (V88 born), `PROGRESS.md`.
- **Verified:** the design iterated on SVG contact sheets mirroring the
  icon primitives 1:1 (four rounds, judged at 256/24/16 px), then the real
  tiny-skia raster compared against the winning prototype — identical;
  the `FRAC_1_SQRT_2` clippy fix re-dumped byte-identical rasters. FULL
  gate `bash scripts/verify.sh` ALL GREEN (26 s, hot) — rules.sh
  HARD-green, fmt clean, clippy `-D warnings` (default + mcp +
  fill-bench), `cargo test --profile gates` 420 green / `--features mcp`
  green (the fill test rewritten in place, the count unchanged). No wasm
  check — pure drawing code, no web-facing path.
- **Owner-checks:** V88 born (the icon's look: the Tools window's Fill
  button and the History Tree's fill rows, native or web). Open: V88,
  V87, V86, V85 (the 4 newest of 8 open).
- **Commit title:** `Feat: the fill icon becomes the classic tilted paint-bucket pour (right-to-left, no angular drop)`

### 2026-12-02 — `Fix:` the duplicate press pass no longer resets the stroke — pencil/brush draw again on the phone (owner's fourth report)

- **What:** the owner's phone report: pencil/brush on web drew only a
  PHANTOM dot/circle at the touch start — the line never followed, no
  node was created; a LATER shape tool's node baked the phantoms in,
  and undo+redo (nothing else applied) wiped them. Root cause: the
  third pass's dedupe folded `press_duplicate` into `draw_canvas`'s
  `panning`, whose freehand gate RESETS an in-flight stroke — and the
  staggered web pipeline makes every tap TWO press passes: the real
  `pointerdown` pass (the legitimate dispatch — the stroke starts and
  paints its press dot) and the touchstart's emulated press pass
  (marked `press_duplicate`) — so the stroke died ONE PASS after it
  began, orphaning the already-painted dot on the layer with no node
  (no second finger → no takeover → no restore). The fix splits the
  concerns in `draw_canvas`: `panning = handle_pan || touch.session`
  (resets the stroke — the poison and a real pan) vs
  `dispatch_suppressed = panning || touch.press_duplicate` (skips only
  the pass's own dispatch — Fill/Eyedropper still fire once per tap).
  The bare press pass's stroke now survives the duplicate pass, follows
  the drag, commits ONE node (a lone pencil TAP = its 1-px dot node,
  desktop parity); the two-finger takeover and the poisoned-session
  suppression are unchanged. Also removed the dead
  `camera/tests/touch_pan.rs` (declared removed in the 2026-11-26
  raw-touch round, yet still tracked in the owner's tree).
- **Files:** `src/app.rs` (the draw_canvas split),
  `src/app/camera/tests/touch_takeover_web.rs` (+2 staggered-pipeline
  tests, the two-finger test gains the survival assert), `SPEC.md`
  (§3.4 fourth pass), `docs/agents/egui-quirks.md` (the new quirk + a
  stale touch_pan.rs pointer), `DEBTS-verification.md` (V86 amended),
  `PROGRESS.md`, `TIMING.md`; removed `src/app/camera/tests/touch_pan.rs`.
- **Verified:** RED-before-fix proven — the three duplicate-pass tests
  fail on the pre-fix `app.rs` (checkout, run, re-apply); then FULL
  gate `bash scripts/verify.sh` ALL GREEN 88 s cold — rules.sh
  HARD-green, fmt clean, clippy `-D warnings` × default/mcp/fill-bench,
  `cargo test --profile gates` 415 green (+2 of this round) /
  `--features mcp` 415 green. No WASM check — platform-neutral Rust
  (no `web/`, no cfg paths, no trunk config).
- **Owner-checks:** V86 amended (the fourth-pass legs: the pencil/brush
  lone-finger draw, the no-phantom shape — the phone retest). Open:
  V86, V85, V84, V81 (the 4 newest of 8 open).
- **Commit title:** `Fix: the web tap's duplicate press no longer resets the stroke — pencil/brush draw on the phone`

### 2026-11-26 — `Fix:` the takeover leaves NO node at all — the web tap's double press deduped (owner's third report)

- **What:** the owner's phone retest of the second-pass delivery ("nothing
  changed in my manual tests" — a node is still created even though undo
  runs, no node should happen at all, and the fill applies TWICE on a
  single finger's touch; translated from his Russian): the earlier rounds
  tested the WRONG pass shape — the REAL eframe-web pipeline staggers a
  tap (the browser's real `pointerdown` handler runs an app pass in its
  own `runner.logic()` call BEFORE any Touch event exists, then the
  touchstart's emulated press follows), so a stateless Fill fired on BOTH
  presses and the baseline (latched on the touch birth pass) sat one pass
  AFTER the fill's node — the revert could never cover it. Three fixes,
  all platform-free: (1) the takeover baseline is a ROLLING pre-tap latch
  (`App::touch_baseline`: layer + head + Tool Log length; latched at
  every quiet pass and every fresh bare press, always BEFORE the press's
  own dispatch); (2) the takeover DISCARDS the in-flight stroke (never
  commits — the old commit-then-undo left a tree fork, the "new node"
  itself), REMOVES the session's nodes back to the baseline
  (`remove_last`, not undo — the tree returns to its exact pre-tap shape)
  and restores the baseline snapshot, truncating the Tool Log
  (`ActionLog::truncate_to`); (3) the per-tap duplicate press never
  dispatches a tool (`TouchGesture::bare_press_seen` →
  `TouchGestureFrame::press_duplicate` — a press while a touch is down,
  after a bare press was seen; native winit's single-pass shape never
  trips it). The pipeline quirk is new in `docs/agents/egui-quirks.md`;
  `first_touch` (the old birth-pass latch's carrier) is gone with its
  convention, and `commit_stroke_gesture` lost its QUIET parameter (the
  takeover no longer commits).
- **Files:** `src/app/camera.rs` (+ tests: `touch_gesture.rs` rewritten —
  the dedupe machine set; NEW `tests/touch_takeover_web.rs` with the REAL
  staggered pipeline — the single tap fills once, the gesture leaves no
  node at all, the pre-baseline fill is removed; `touch_takeover.rs` and
  `touch_gesture_pass.rs` updated to the removal convention;
  `tests.rs` declares the new module), `src/app.rs`, `src/app/input.rs`,
  `src/history.rs`, `SPEC.md` (§3.4), `docs/agents/egui-quirks.md`,
  both `DEBTS-*.md` (V86 amended, F20), `PROGRESS.md`, `TIMING.md`.
- **Verified:** FULL gate `bash scripts/verify.sh` ALL GREEN (96 s) —
  rules.sh HARD-green, fmt clean, clippy `-D warnings` green (default +
  mcp + fill-bench), `cargo test --profile gates` 413 green (+1 ignored;
  +10 tests of this round) / `--features mcp` green on the same 413.
  PLUS the REAL-browser pass (Chromium, CDP trusted touch, a
  smartphone-sized context): the event order captured on-page —
  `pointerdown` BEFORE `touchstart` per tap, finger 2's `pointerdown`
  after finger 1's `touchstart` (the exact staggered shape the new tests
  model); the pinch zoomed the APP's own view (visualViewport stayed at
  scale 1 — no browser zoom took over); and two IDENTICAL gestures — one
  with, one without a prior lone tap — produced pixel-identical
  post-gesture screenshots: the takeover reverted every mark (the A/B
  diff is 0 pixels).
- **Owner-checks:** V86 amended (the third-pass legs: NO node at all, the
  single fill per tap — the phone retest). Open: V86, V85, V84, V81
  (the 4 newest of 8 open).
- **Commit title:** `Fix: the touch takeover removes its nodes instead of forking, and the web tap's double press is deduped`

### 2026-11-26 — `Fix:` the touch takeover rides the RAW touch stream — the second finger's own landing frame (owner's second report)

- **What:** the owner's phone retest of the takeover delivery: "Стало хуже —
  нужно учитывать, что
  пользователь не может в один и
  тот же кадр нажать сразу 2 пальца —
  один палец и второй касаются
  экрана в разное время" — the
  takeover and the session suppression were GATED on `multi_touch()`,
  whose engagement is backend-seeding business: on the phone (fingers in
  different frames, the gesture seeding late or never) the takeover
  misfired. The trigger now rides the RAW Touch stream: `TouchGesture`
  folds the live touch ids itself (`camera.rs::fold_touch_ids` — Start
  adds, End/Cancel removes; reconciled against `any_touches()` so a lost
  end cannot wedge the session), fires the takeover on the raw 1→2 id
  transition (`TouchGestureFrame::second_finger` — whichever frame the
  second finger lands in; a simultaneous landing births AND takes over in
  one pass), and POISONS the session until the raw set empties — the
  leftover finger paints nothing even with no gesture; `multi_touch()`
  stays ONLY the pan/zoom delta source (deltas + the zoom anchor
  unchanged). The orphaned `tests/touch_pan.rs` (dead since the
  TouchPan→TouchGesture rename — never declared as a module) is removed.
  New quirk in `docs/agents/egui-quirks.md` (the seeding dependence).
- **Files:** `src/app/camera.rs` (+ its `tests/`: `touch_gesture.rs`
  rewritten to the new machine, NEW no-gesture regressions,
  `touch_gesture_pass.rs` on `session_live`), `src/app.rs`,
  `src/app/input.rs`, `SPEC.md` (§3.4), `docs/agents/egui-quirks.md`,
  both `DEBTS-*.md` (V86/V84 amended, F20's web-slice text),
  `PROGRESS.md`, `TIMING.md`; removed `src/app/camera/tests/touch_pan.rs`.
- **Verified:** FULL gate `bash scripts/verify.sh` ALL GREEN — rules.sh
  HARD-green, fmt clean, clippy `-D warnings` × default/mcp/fill-bench,
  `cargo test --profile gates` 403 green / `--features mcp` 403 green
  (+1 ignored each; +4 tests of this round: the no-gesture takeover
  regression — RED on the gesture-gated implementation, proven by
  checkout, then green — the machine's staggered/simultaneous/cancel/
  reconcile set, and the fold's unit test). PLUS the real-browser pass:
  the web build re-driven by CDP trusted touch (the full pointer-event
  cascade incl. the sync `pointerdown` logic frames) — staggered pinch,
  marks revert, zoom+pan apply, and the plain one-finger draw still
  paints; pixel-diff oracles. No WASM lane needed (platform-neutral Rust).
- **Owner-checks:** V86 amended (the staggered + the
  gesture-never-engages legs — the phone retest). Open: V86, V85, V84,
  V81 (the 4 newest of 8 open).
- **Commit title:** `Fix: the touch takeover rides the raw touch stream, not the gesture (staggered second fingers revert too)`

### 2026-11-26 — `Feat:` the touch pinch zoom + the startup-latched smartphone rules + BMP in open and save — owner request

- **What:** three orders from the 2026-11-26 chat. (1) PINCH ZOOM rides the same
  two-finger gesture as the pan (a phone has no keyboard/wheel): `TouchPan`
  renamed `TouchGesture` (`camera.rs`); its frame now carries `zoom_factor` and
  `anchor` — the PREVIOUS frame's `center_pos` (tracked in the machine), the
  zoom anchoring there so the content follows the fingers EXACTLY
  (`App::handle_touch_gesture` applies the anchored zoom BEFORE the pan delta —
  the other order drifts); `set_zoom` re-uploads the canvas texture only when
  the crisp/smooth sampling family flips (once per whole-100% crossing, not
  once per pinch frame); degenerate factors (inf/NaN from a zero previous
  distance) are dropped. (2) The smartphone rules became STARTUP-latched
  (rotation must not show/hide a window): `app.rs::latch_smartphone_session`
  freezes the FIRST frame's viewport verdict for the session — the Tool Log
  window starts hidden with its View ▸ Tool Log item LIVE (the user's toggle is
  the only lever afterwards), and the FLUSH-0 first-open gaps read the frozen
  value (replacing the per-frame checks in windows/palette/layers/tree). (3)
  BMP in open AND save (F17's decision): the `bmp` feature flag on the PINNED
  image crate — zero new dependencies (Cargo.lock untouched); Open filters list
  `.bmp` (native + web), the Save dropdown gains "BMP image" with the
  locked-ON Lossless row and NO knob (uncompressed — nothing to tune), the
  codec writes 32-bit RGBA (the V4-header flavor, the one BMP form with alpha),
  the web Blob carries `image/bmp`, the MCP path export accepts `.bmp`.
- **Files:** `Cargo.toml`, `src/file_io.rs` (+ `codecs.rs`, `tests.rs` + NEW
  `tests/png_knob.rs`), `src/app/save_dialog.rs` (+ tests), `src/app/camera.rs`
  (+ RENAMED `tests/touch_pan.rs`→`touch_gesture.rs`, NEW
  `tests/touch_gesture_pass.rs` + `tests/drag_pan.rs`), `src/app.rs`,
  `src/app/{menu,tool_log,windows,palette_window,layers_window,tree_window}.rs`,
  `src/app/tests.rs`, `SPEC.md` (§1/§3.4/§3.7/§3.10/§3.11),
  `docs/agents/egui-quirks.md`, both `DEBTS-*.md` (V85 born, V84 amended;
  F20's zoom slice, F17's BMP paid), `TIMING.md`, `PROBLEMS.md`,
  `PROGRESS.md`.
- **Verified:** FULL gate `bash scripts/verify.sh` ALL GREEN, 22–30 s hot —
  rules.sh HARD-green, fmt clean, clippy `-D warnings` × default/mcp/fill-bench,
  `cargo test --profile gates` 398 green / `--features mcp` 398 green (+1
  ignored each; +6 tests); the WASM check clean; the driver green under Xvfb.
- **Owner-checks:** V85 born (the BMP pass + the amended phone web legs); V84
  amended (the pinch zoom and the Tool Log startup rules changed the click-through).
  Open: V85, V84, V81, V80 (the 4 newest of 7 open).
- **Commit title:** `Feat: touch pinch zoom + startup-latched smartphone rules; BMP in open and save`

### 2026-11-25 — `Feat:` the web multitouch pan + the smartphone compact rules (the F20 web slice); the mouse drag-pan restored — owner request

- **What:** three pieces. (1) The multitouch PAN (ordered "web, пока что только web", the
  egui path is platform-neutral so it rides wherever touches arrive): two-plus fingers pan
  by the AVERAGE movement of all touch points (`InputState::multi_touch().translation_delta`;
  `camera.rs::TouchPan` + `App::handle_touch_pan`) — one finger keeps painting, a second
  finger landing mid-stroke ENDS the stroke as its node first (`input.rs::commit_stroke_gesture`,
  extracted from the release path; the painted pixels stay, undoable), and the touch session
  stays pan-only until the frame NO finger is down (the leftover finger cannot resume
  painting); pinch does NOT zoom (scope). (2) The SMARTPHONE compact rules for a
  phone-width WEB viewport (600 pt gate, `main.rs::is_smartphone_viewport` — the platform
  branch stays in main.rs per the Repo-facts rule; `App::is_smartphone`): every floating
  window's first-open edge gap FLUSH 0 (`placement.rs::first_open_gap` /
  `layers_first_open_lift`, applied at all five first-open sites — Tools, Palette, Layers
  (the 1.75rem zoom-label lift folds to 0 too), History Tree + clones), and the Tool Log
  window + its View-menu item hidden on phones (the log itself keeps recording). No native
  Android build is planned (owner 2026-11-25). (3) A found-and-fixed REGRESSION:
  `self.pan += response.drag_delta()` was LOST in the 2026-11-13 app.rs split (e8eb5d1) —
  the middle-button and Space+LMB drag pans moved NOTHING since (the detection, cursor and
  stroke suppression survived); restored in `handle_pan`, pinned by a regression test. Two
  new egui quirks recorded in docs/agents/egui-quirks.md (the headless drag recipe — two
  warm-up passes, a movable area's root steals the press; the multi-touch seeding needs a
  prior pointer position).
- **Files:** `src/main.rs`, `src/app.rs`, `src/app/camera.rs` (+ `camera/tests.rs`, NEW
  `camera/tests/touch_pan.rs`), `src/app/input.rs`, `src/app/placement.rs` (+
  `placement/tests/first_open.rs`), `src/app/windows.rs`,
  `src/app/windows/palette_window.rs`, `src/app/layers_window.rs`,
  `src/app/tree_window.rs`, `src/app/tool_log.rs`, `src/app/menu.rs`, `SPEC.md` (§3.4 touch
  pan; §3.11 smartphone paragraph), `docs/agents/egui-quirks.md`,
  `DEBTS-verification.md` (V84 born; V83/V82/V79/V78/V77/V76 closed — owner-verified in
  chat this round), `DEBTS-functional.md` (F20's web slice PAID — trackpads/pen tablets
  remain open; F17 carries the BMP/WebP options note the owner asked for),
  `TIMING.md`, `PROGRESS.md`.
- **Verified:** FULL gate `bash scripts/verify.sh` ALL GREEN, 32 s hot — rules.sh
  HARD-green, fmt clean, clippy `-D warnings` × default/mcp/fill-bench,
  `cargo test --profile gates` 392 green / `--features mcp` 392 green (+1 ignored each;
  +9 tests of this round); the WASM check clean (39 s cold — cfg-wasm paths touched); the
  visual driver green through target/gates/russet under Xvfb (ALL scenarios).
- **Owner-checks:** V84 born (the web pass on a real phone + the desktop/native legs,
  incl. the restored drag pan). Open: V84, V81, V80, V66 (the 4 newest of 6 open).
- **Commit title:** `Feat: web multitouch pan + smartphone compact windows; restore the lost mouse drag-pan`

### 2026-11-25 — `Docs:` AGENTS.md compacted to the rulebook budget — 323 lines/64.8 KB → 182 lines/32 KB; every rule survives, the narratives moved to their canonical homes

- **What:** the docs-compaction round (the owner approved the skeleton up front). Rules kept,
  history stripped — each rule keeps itself + at most one rationale line; dates survive ONLY
  where the date is the rule's identity (the `scenarios/tests.rs` owner lock, the
  `history_tree.rs` split deferral, the `app.rs` guard exemption). The per-module facts of the
  "Repo facts" mega-bullets were verified ALREADY at home in the module doc comments
  (app.rs's map, input.rs, selection.rs, tool_icons.rs/draw.rs, tree_window/paint.rs,
  fill_bench.rs, placement.rs, flake.nix — gap-checked fact by fact) + three comment-only gap
  patches (input.rs's doc gained the global Esc / Ctrl+A / fill-click facts;
  selection.rs's `tolerance_from_percent` gained the ONE-slider-ONE-method fact; windows.rs's
  doc names the `select_panel` child). The "eframe/egui 0.37 API quirks" section moved VERBATIM
  — 26 bullets, byte-identical, diff-checked — into the new `docs/agents/egui-quirks.md`; the
  Reading routes gained the "UI / windows / egui work" row; `layers_window.rs`'s comment
  citation re-pointed. Deduplicated to ONE canonical statement each: the warm-target retirement
  (was 3 statements + a pointer), the CI description (was 2 — canonical in "Repo facts",
  "Commands" keeps a pointer), the delivery mechanics (canonical in "Delivery ritual"). New
  "Maintenance" section: the ~150–200-line budget, mirroring the log-entry budget.
- **Files:** `AGENTS.md`, `docs/agents/egui-quirks.md` (new), `TIMING.md` (the cold cargo-check
  row), `PROGRESS.md`, `src/app/input.rs`, `src/selection.rs`, `src/app/windows.rs`,
  `src/app/layers_window.rs` — the four .rs diffs are DOC-COMMENT-ONLY (every changed line a
  `//!`/`///` comment, diff-grep proven).
- **Verified:** the gate case, stated per AGENTS.md "Commands": NOT docs-only (Rust comments
  touched), but comment-only edits → `scripts/rules.sh` + `cargo check` is enough. `rules.sh`
  HARD GREEN (report-only notes unchanged — the over-guard files were over the limit before
  this round); `cargo check` clean (fresh sandbox: rustup + the pinned 1.99.1 toolchain
  installed first, 1m 26s — the TIMING.md row added); `cargo fmt --check` clean.
- **Owner-checks:** skim the mapping table in the chat reply (each trimmed/moved block → its
  new location) to confirm nothing was lost; skim `docs/agents/egui-quirks.md` (the verbatim
  move); the rules.sh over-guard report lines still await your split verdicts.
- **Commit title:** `Docs: compact AGENTS.md to the rulebook budget — egui quirks moved verbatim to docs/agents/egui-quirks.md, per-module facts live in module doc comments`


### 2026-11-25 — `Docs:` the English-only language whitelist promoted into AGENTS.md; the docs-only gate skip reconfirmed — owner request

- **What:** two owner requests. (1) Record in AGENTS.md that the language of the repository and
  the project is a whitelist whose only entry is ENGLISH: the new "Language" section (right
  after "Source of truth") carries the stamp's verbatim wording ("English-only repo-wide — a
  language WHITELIST …, not a script blacklist") and the full scope (docs, code comments,
  scripts, PROGRESS/DEBTS/PROBLEMS entries, commit titles, app strings). The rule had lived
  only as a line in the PROGRESS.md verification stamp (owner request 2026-11-18) and fell out
  during later stamp updates (restored 2026-11-24) — it now has a durable canonical home in
  AGENTS.md. (2) Record that documentation-only work does NOT require building or testing: the
  existing docs-only shortcut (owner request 2026-11-20) is reconfirmed with the owner's
  2026-11-25 wording in the Commands bullet.
- **Files:** `AGENTS.md` (the new "Language" section + the reconfirmation note in the docs-only
  Commands bullet), `PROGRESS.md` (snapshot row + this entry + the Log compaction),
  `PROGRESS-archive.md` (the two oldest Log entries moved there verbatim, newest first — the
  rules.sh Log-budget note). Nothing else touched.
- **Verified:** docs-only round (the diff touches only `.md` files) — the cargo gate SKIPPED per
  the rule, and per the owner's same-day instruction ("for now run no tests and no builds") NO
  cargo command ran at all; `scripts/rules.sh` HARD-green (grep-level, no toolchain); the
  delivery byte-compares green (`scripts/deliver.sh origin/master` — patched clean base =
  worktree = unpacked zip, all three byte-match).
- **Owner-checks:** none born. Open: V83, V82, V81, V80 (the 4 newest of 11 open).
- **Commit title:** `State the English-only repo language whitelist in AGENTS.md; reconfirm the docs-only gate skip`
### 2026-11-24 — `Docs:` the language whitelist restored in the stamp; the non-English text translated to English repo-wide — owner request

- **What:** the owner asked to translate everything not written in English (owner quotes
  included, meaning preserved) and to restore the English-only rule if lost. The rule WAS lost:
  the stamp's "English-only repo-wide — a language WHITELIST …" line (the 2026-11-18 rewording)
  had fallen out of the snapshot during later stamp updates — restored verbatim at the top of the
  stamp. Every Russian owner quote across the docs, the src doc comments and the probe scripts'
  comments is English now (the 2026-11-18 «» → "…" attribution style kept); the whole
  `benchmarks/RESEARCH-fill-optimization.md` document (171 lines) translated. Zero Cyrillic and
  zero non-English LETTERS repo-wide (script-checked). Kept on purpose: `Bézier` (the standard
  English math term) and the `grüße.png` Unicode test fixture in `save_dialog/tests.rs` (it
  exercises non-ASCII byte handling — translating it would distort the test); µ/α/math symbols
  are symbols, not language.
- **Files:** `PROGRESS.md` (snapshot row + stamp + entry), `AGENTS.md`, `SPEC.md`,
  `DEBTS-functional.md`, `DEBTS-verification.md`, `PROGRESS-archive.md`,
  `benchmarks/RESEARCH-fill-optimization.md`, `scripts/{gui_cut_fill,gui_line_panel,
  gui_wand_fill}_check.sh` (comments), 24 src files — comment-only edits inside .rs (every
  changed line is a comment line, diff-verified).
- **Verified:** the FULL gate anyway (scripts/ touched — beyond-.md diffs are not docs-only):
  rules.sh HARD-green, `cargo fmt --check` clean, `cargo check --all-features` green, clippy
  `-D warnings` green on --all-targets (default + mcp), `cargo test --profile gates` 370 green /
  `--features mcp` 383 green (+1 ignored each); the .rs edits are comment-only (the quick-loop
  `cargo check` alone would have sufficed); NO wasm check (no web-facing code touched); the
  zero-non-English re-scan after the round.
- **Owner-checks:** none born. Open: V83, V82, V81, V80 (the 4 newest of 11 open).
- **Commit title:** `Restore the English-only whitelist stamp and translate the repo's non-English text to English`

### 2026-11-24 — `Tooling:` the gates lane builds incrementally; the no-IC config splits into the owner's `gates-strict` (owner request in chat)

- **What:** owner order: "move incremental = false into a separate flag that I will run
  personally on my PC — for all the tests to stay green,
  incremental = true is enough". `[profile.gates]`
  now sets `incremental = true`: the lane's cold cost was never IC's to
  fix — IC caches only the workspace crate (~10–20 s of a build), the
  272 registry deps build non-incrementally regardless of the flag, and
  the 61 MB test-binary link is single-threaded either way; the flag
  only bought disk bloat (the measured warm-target zip: 1.2 GiB = the
  3.8 G `target/` MINUS the incremental dirs) and none of the speed the
  sandbox needed (the real sandbox fix is the persistent cache). The
  original no-IC config lives on as `[profile.gates-strict]` (the same
  opt-level 0 / no debuginfo, `incremental = false`) for the OWNER's
  personal final-verification runs; verify.sh and the sandbox warm-up
  stay on `gates`, CI stays untouched (the dev lane).
- **Files:** `Cargo.toml` (the split + the comments), `AGENTS.md`
  (Repo facts), `SPEC.md` §8 (the owner's strict-lane command),
  `PROGRESS.md`, `TIMING.md` (the flip's rebuild row).
- **Verified:** the flip invalidated ONLY the workspace crate's units —
  the dep graph stayed fresh (the post-flip check re-verified 1 unit,
  0.99 s); `scripts/verify.sh` ALL GATES GREEN in 110 s: rules
  HARD-green, fmt clean, clippy `-D warnings` on --all-targets
  ×{default, mcp, fill-bench}, `cargo test --profile gates` 370 green
  +1 ignored / `--features mcp` 383 green +1 ignored (0 failed);
  `inherits = "gates"` custom-profile inheritance verified against the
  pinned cargo 1.99.1 (`cargo metadata` clean). NO wasm check (no code
  change — a build-config edit; the wasm lane compiles the DEV profile,
  untouched).
- **Owner-checks:** the owner's personal `cargo test --profile
  gates-strict` on Windows; the next CI run after push.
- **Commit title:** `Let the gates lane build incrementally; split the no-incremental config into the owner's gates-strict profile`

### 2026-11-24 — `Fix:` Ctrl+A / Ctrl+S leave no panning tail — the WASD combo latch (owner request in chat: "Ctrl+A and Ctrl+S need a debounce of 100 ms or more so that when the user releases Ctrl first the pan does not move")

- **What:** owner bug report 2026-11-24: Ctrl+S / Ctrl+A with Ctrl
  RELEASED first (the letter still held) panned — the 2026-11-20
  suppression keys on the CURRENT modifier state, so the hold's tail
  panned again. The owner asked for a ≥100 ms debounce; the fix is the
  camera's combo latch `PanKeyLatch` (`app/camera.rs`, state on `App`):
  a letter whose PRESS event arrives under an accelerator (Ctrl/⌘/Alt —
  the suppression's own set) is pan-dead for that physical press until
  the letter's own RELEASE event — the suppression lives the whole
  remaining hold (strictly stronger than any time debounce, no point
  where the pan "escapes"), and a fresh bare press pans instantly. The
  latch scans the frame's RAW events (`i.raw.events` — nothing consumes
  them: `consume_key` clears `i.events` only, egui 0.37
  `count_and_consume_key`, verified against the installed 0.37.0
  source); every `Event::Key` carries its own modifier stamp (no
  cross-frame tracking); the update runs BEFORE the keyboard gate so
  releases are never missed while a text field holds the focus; repeats
  change nothing. Generic over W/A/S/D and Ctrl/⌘/Alt.
- **Files:** `src/app/camera.rs` (the latch + the filtered dir),
  `src/app.rs` (the `pan_key_latch` field), `src/app/camera/tests.rs`
  (split by topic per the 300-line guard: `mod latch;`), NEW
  `src/app/camera/tests/latch.rs` (4 pure + 2 integration tests through
  REAL `run_pass` frames in the app's frame order), `SPEC.md`
  §3.4 + §3.9 (two rows), `AGENTS.md` (module map), `TIMING.md`,
  `DEBTS-verification.md` (V83).
- **Verified:** regression discipline held: BOTH integration tests fail
  on the pre-fix code with the exact reported pan (latch filter toggled
  off for the probe — S tail panned to pan.y = −120, A tail to pan.x =
  +120) and pass with the fix. FULL GATE: `scripts/verify.sh` ALL GATES
  GREEN in 29 s (hot gates lane; fmt + clippy `-D warnings` on
  --all-targets ×{default, mcp, fill-bench} + `cargo test --profile
  gates --features mcp` 383 green +1 ignored). NO wasm check (no
  web-facing code touched); NO visual-driver run — no new UI surface,
  the driver cannot inject modifier key chords.
- **Owner-checks:** V83 born. Open: V83, V82, V81, V80, V79, V78, V77,
  V76, V66 (X11), V46 (X11); parked: V30, V8.
- **Commit title:** `Fix: Ctrl+A and Ctrl+S leave no panning tail — the WASD combo latch keeps a letter pressed under an accelerator pan-dead until its release`

> Budget: ≤ ~20 lines per entry, fixed fields (What / Files / Verified / Owner-checks /
> Commit title); durable facts move to their canonical home in the same edit (AGENTS.md
> "Git & progress log"). Entries older than the newest 3–5 are moved verbatim to
> PROGRESS-archive.md (compacted 2026-11-24: the 2026-11-23 `Docs:` dev-stays-slow
> entry moved). Open human checks live in DEBTS-verification.md — no entry is
> ever pinned in place by a pending check. Compaction history (which entry moved
> under which round's budget, 2026-11-18 → 2026-11-24) lives in
> PROGRESS-archive.md; the latest move: the 2026-11-23 "the fill/wand flood
> benchmark" Add entry (during the Ctrl+A round's budget — the file rode past
> ~200 lines; three entries stay in the Log). Earlier moves: the 2026-11-21
> "the History Tree's brush and eraser rows draw their icons like the pencil"
> Feat entry (during the settings round's budget).

### 2026-11-24 — `Feat:` Ctrl+A selects everything on the current layer — the global Select All, the Edit menu item and the shared gesture guard (owner request in chat: "Ctrl+A needs to select everything on the current layer")

- **What:** the §3.9 hotkey table gained `Ctrl+A`: one Rect region over the
  WHOLE canvas replaces the selection (`App::select_all` in `app/selection.rs`
  — the layers are always canvas-sized, so the full rect IS everything on the
  current layer; the copy/cut/move ops read the ACTIVE layer through the
  mask). A REPLACE (a fresh Select All heals subtract holes), the Tool Log
  records "Select all". The combo runs through the shared
  `canvas_gesture_active` guard (moved from `mouse_side.rs` to `app.rs` —
  pure code motion, both consumers use it now): no selection edit while a
  stroke/preview/select-drag/text-entry is pending (a MoveDrag's commit
  translates the selection it finds — replacing it mid-move would corrupt
  the commit). The Edit menu carries the always-enabled "Select All
  (Ctrl+A)" after Paste. SPEC §3.1/§3.9/§3.13, AGENTS.md module map updated.
- **Files:** `src/app/selection.rs` (+`select_all`), `src/app/input.rs` (the
  hotkey block), `src/app/menu.rs` (the Edit item), `src/app.rs` (the guard
  moved in), `src/app/mouse_side.rs` (the guard moved out), the two test
  files, `SPEC.md`, `AGENTS.md`, `SANDBOX.md` (the driver needs the mcp
  build), `TIMING.md`.
- **Verified:** ALL GATES GREEN in 30 s (hot gates lane; `cargo test
  --profile gates` 377 green (the mcp lane: the same 377, +5 tests this
  round); the visual driver ALL SCENARIOS GREEN (the mcp dev build under
  Xvfb — the driver speaks MCP over piped stdin, a plain binary hangs it). NO wasm
  check — no web-facing code touched (the wasm-check economy rule).
- **Owner-checks:** V82 born. Open: V82, V81, V80, V79, V78, V77, V76,
  V66 (X11), V46 (X11); parked: V30, V8.
- **Commit title:** `Feat: Ctrl+A selects the whole current layer — the global Select All replaces the selection, the Edit menu gains the always-enabled item, the gesture guard moves to App for both consumers`

### 2026-11-23 — `Perf:` the flood core becomes a span-scanline core with a raw-byte comparator; the fill paints straight from spans - pixel-for-pixel equal to the old BFS, translucent and transparent colors pinned by tests (owner request in chat: "we do 1+2+3+writing from the spans")

- **What:** the research plan implemented: `flood_pixels`' per-pixel BFS
  became `flood_spans` (one stack entry per horizontal RUN, runs grow past
  the parent span so nothing is orphaned, every tested pixel marked visited
  ONCE — rejected borders included), the comparator is per-channel lo/hi
  ranges over raw bytes (`FloodProbe`), the app path reads the layer via
  `tools::sample_bytes_of` — the EXACT bytes the old pick_color chain fed
  the comparator (opaque/transparent fast paths; the translucent rounding
  chain brute-forced equal in a dense sweep). The fill's write is
  span-driven (`App::paint_flood_spans`, the same src-over mix, the
  zero-bbox crash guard kept); the wand keeps the `Region::Wand` pixel
  contract, fed row-ordered by an O(n) column-radix flatten — the old
  `out.sort()` over up to millions of tuples is gone. The owner's alpha
  warning is pinned by tests: the transparent-hole flood, the
  alpha-in-tolerance gating, and the oracle (30 random grids × 4 seeds ×
  4 tolerances vs the naive BFS kept verbatim).
- **Numbers** (the same sandbox/canvases; `core=` marks the rewrite in the
  log headers): dev FullHD click 1.72 s → 0.34 s, 800×600 376 → 84 ms;
  release FullHD 238 → 13.1 ms, 800×600 50.1 → 3.08 ms — 12–21× release,
  3–6× dev; small fills unchanged.
- **Files:** `src/selection.rs` (FloodSpan/flood_spans/scan_row/
  FloodProbe/spans_to_sorted_pixels), `src/tools.rs` (sample_bytes_of),
  `src/app/input.rs` (the fill handler + paint_flood_spans), the three
  test files (+4 tests), `src/app/fill_bench.rs` (the new path),
  `benchmarks/` (the after-logs + the RESEARCH after-table).
- **Verified:** ALL GATES GREEN (359 tests; the fill-bench clippy stage
  caught a stale bench import — fixed); fresh dev+release bench logs.
- **Owner-checks:** V81 born. VERIFIED in chat: V69 (the atlas sheets).
  Open: V81, V80, V79, V78, V77, V76, V66 (X11), V46 (X11); parked: V30, V8.
- **Commit title:** `Perf: the fill/wand flood becomes a span-scanline core with a raw-byte comparator; the fill paints straight from spans; pixel-for-pixel equal to the old BFS, translucent and transparent colors pinned by tests`

### 2026-11-23 — `Docs:` the owner keeps dev slow on purpose (the early-warning sensor), rejects the dev opt-level relief; the optimization plan starts at the span rewrite - no code change (owner request in chat)

- **What:** the owner's follow-up decisions in chat. (1) The dev build is NOT
  to be made faster — ON PURPOSE: dev slowness is the early-warning sensor for
  algorithmic symptoms (it is exactly how the fill slowness was noticed), so
  research option 7 (`[profile.dev] opt-level = 1`) is REJECTED;
  `benchmarks/RESEARCH-fill-optimization.md` records the rejection and
  reorders the plan: the span/scanline rewrite + the packed-color comparator +
  marking unmatched pixels + span-driven writes (options 1+2+3+6) is the
  starting point, scratch buffers / the comparison cache after. (2) The owner
  asked for a plain-language explanation of the combined effect of 1+2+3+6 and
  for the benchmark's commit title (both delivered in chat; the title was
  already in the previous PROGRESS entry). No code changed in this round.
- **Files:** `benchmarks/RESEARCH-fill-optimization.md` (the rejection + the
  reordered plan), `AGENTS.md` (the dev-stays-slow directive).
- **Owner-checks:** none born (no code, no behavior). Open: V80, V79, V78,
  V77, V76, V66 (X11), V46 (X11); parked: V30, V8.
- **Commit title:** `Docs: the owner keeps dev slow on purpose (the early-warning sensor) and rejects the dev opt-level relief; the optimization plan starts at the span rewrite - no code change`

### 2026-11-23 — `Add:` the fill/wand flood benchmark (feature-gated, permission-locked) with dev+release logs and the optimization-options research - no algorithm change yet (owner request in chat)

- **What:** the owner reported dev-build fill slowness, asked for (1) the
  optimization OPTIONS first (no implementation), (2) nanosecond measurements
  in different cases, (3) a self-created log in the repo — the name from the
  date+time down to the seconds, digits only, with the dev/release mode IN
  the name and the sandbox specs inside, (4) the runs gated behind a special
  flag outside the normal tests, (5) a lock so the AGENT cannot run it
  without the owner's explicit permission. Delivered exactly that —
  `src/app/fill_bench.rs` compiles ONLY under the `fill-bench` feature (the
  mcp/diagnostics pattern), triggers on RUSSET_BENCH_FILL=1, refuses without
  RUSSET_BENCH_ALLOWED=1 (exit 2, the message names the rule), writes
  `benchmarks/fill_bench_<mode>_<YYYYMMDDHHMMSS>.log` (UTC, digits-only, the
  mode in the name) with the machine specs (CPU/cores/RAM/kernel/rustc/git
  HEAD) and min/median/mean/p95 nanosecond timings of the flood read
  (`flood_pixels` + the click's own `pick_color` sampler) and the fill write
  (the 1:1 mirror of `paint_flood_pixels`' src-over loop) over 10
  deterministic (fixed-xorshift) canvases.
- **Measurements** (this sandbox: 2 vCPU Xeon, 4 GB RAM; logs in
  `benchmarks/`): dev full_click mean 2.65 ms (64x64), 376 ms (800x600),
  1.72 s (1920x1080); release 248 µs / 50.1 ms / 238 ms — the gap ~7-10×;
  per-pixel flood read ~727 ns/px dev, ~100 ns/px release; the write is only
  ~7-8% of the click. The research file
  `benchmarks/RESEARCH-fill-optimization.md` (in the repo, for re-verification
  after any algorithm change) ranks the options: [profile.dev] opt-level=1 as
  the immediate dev relief; then span/scanline flood (Wikipedia 2-8×, lodev
  ~7×, imageproc and Krita use it) + a packed-u32 comparator without the
  per-probe demultiply + marking unmatched pixels visited + run-ordered
  output (no sort/dedup, direct span writes for the fill and the mask);
  scratch-buffer reuse and a per-color comparison cache after; rejected:
  rayon, SIMD-before-spans, 8-way. NO algorithm change implemented — waiting
  for the owner's explicit go.
- **Files:** `src/app/fill_bench.rs` (new), `src/app.rs` (the feature-gated
  mod), `src/main.rs` (the pre-GUI call), `Cargo.toml` (`fill-bench = []`),
  `scripts/verify.sh` (the clippy stage for the feature so it cannot rot),
  `benchmarks/` (3 logs + the research file).
- **Verified:** the refusal tested (RUSSET_BENCH_FILL=1 without the
  permission → exit 2, the message printed); the dev suite ran twice (the
  first log predates the rustc-lookup patch, rustc=unknown there), the
  release suite ran once; the numbers are in the research table; the gates
  run GREEN (the new clippy --features fill-bench stage included).
- **Owner-checks:** V80 born (the bench's human pass — the owner will run
  the release command on their machines and compare the logs). VERIFIED in
  chat: V69 (the atlas sheets). Open: V80, V79, V78, V77, V76, V66 (X11),
  V46 (X11); parked: V30, V8.
- **Commit title:** `Add: the fill/wand flood benchmark (feature-gated, permission-locked) with dev+release logs and the optimization-options research - no algorithm change yet`

### 2026-11-23 — `Fix:` the fill fires only inside an active selection - a click outside it floods nothing; the no-crash paths locked with tests (owner request in chat)

- **What:** with at least one pixel selected a fill click whose seed lies
  outside the selection is GATED before the flood: no pixels change, no
  history node (an undo after it still undoes the previous action). No
  selection = the fill fires anywhere, as before. The gate lives in
  `App::fill_click_inside_selection(clip, seed)` (the handler stops right
  after the seed is computed — the flood never even starts) and removes
  the mis-click path that fed the cut-hole crash; V78's zero written-bbox
  guard stays as the second layer.
- **Tests** (the owner asked to LOCK the no-crash behavior with tests):
  `a_fill_click_outside_an_active_selection_never_fires` (the gate rejects
  the outside seeds, accepts the inside ones, and a gated click leaves the
  canvas byte-identical with NO node) and
  `a_fill_without_a_selection_fires_anywhere`; the crash locks from the
  previous round stay green (`a_flood_entirely_outside_the_selection_
  paints_nothing_and_survives` — its comment now names both defense
  layers, the in-hole fill, the translucent blend space). The full-click
  "does it die" check stays in the GUI probe: the probe gained the
  OWNER'S CRASH CLICK — a fill click on the background outside the active
  selection with a process-alive check and the background-stays-white
  pixel assert.
- **Files:** `src/app/input.rs` (the gate helper + the handler guard +
  the doc split), `src/app/input/tests.rs` (+2), `scripts/gui_cut_fill_check.sh`
  (the outside-click step + the assert).
- **Verified:** 9 input tests green; FULL gate ALL GATES GREEN; the GUI
  probe PASS on the fixed binary (the cut emptied the blob, the fill
  inside the hole painted 5789 black, the fill click OUTSIDE the selection
  painted nothing and the process survived, the wand click on the hole
  survived); the shots LOOKED AT.
- **Owner-checks:** V79 born (the confinement's human pass). VERIFIED in
  chat: V69 (the atlas sheets). Open: V79, V78, V77, V76, V66 (X11),
  V46 (X11); parked: V30, V8.
- **Commit title:** `Fix: the fill fires only inside an active selection - a click outside it floods nothing; the no-crash paths locked with tests`

### 2026-11-23 — `Feat:` the flood threshold moves into the panels — ONE Tolerance slider (the Size block's look, in % for people) drives the wand AND the fill; F22 paid (owner request in chat)

- **What:** the flood tolerance stopped being a fixed const: `ToolState::
  flood_tolerance_pct` (0..=100, the startup 13 % — the percent form of the
  old 32/255), converted per channel by `selection.rs::tolerance_from_percent`
  (pct × 255 / 100; 13 % → 33). The panel block `tolerance_block_ui` mirrors
  the Size slider's look (a label row, a 0..=100 slider, the number box with
  a `%` suffix — the owner: "I would pick not %, but % is far easier for people to understand") and shows in TWO places: the Select panel while the WAND mode
  is active (between the mode row and the ops row) and the Fill panel
  (its first knob). ONE value drives BOTH tools (the flood is one shared
  method). `flood_pixels` takes the tolerance as a parameter now; the
  wand's `wand_region` and the fill's `handle_fill_input` convert at call
  time.
- **Files:** `src/tools.rs` (the field + the const + the doc),
  `src/selection.rs` (`tolerance_from_percent`, the `flood_pixels` signature),
  `src/app/input.rs` + `src/app/selection.rs` (the conversion at the call
  sites), `src/app/windows/settings_panel.rs` (`tolerance_block_ui` + the
  Fill arm), `src/app/windows/select_panel.rs` (the wand-only row),
  `src/selection/tests.rs` (+2: the 0 %/100 % flood gating, the mapping
  contract), `src/app/windows/tests/{select_panel,settings_panel}.rs`
  (+2: the wand-only presence, the Fill block's label/% suffix),
  `scripts/gui_wand_fill_check.sh` (the 100 % pour-over step + the assert).
- **Verified:** FULL gate ALL GATES GREEN (351 default / 364 mcp, clippy
  `-D warnings`, wasm, driver); the probe PASS on the same binary — the
  calibrated slider drag to the track's right sets 100 %, the next fill
  pours over the blob (the blob box holds 0 white pixels — the white slits
  flooded black), the wand panel shows the Tolerance row only in the wand
  mode; the shots LOOKED AT (the Fill panel's slider at 13 %, the wand
  panel's slider between the mode and ops rows).
- **Owner-checks:** V77 born (the slider's human pass). VERIFIED by the
  owner in chat the same day: V75, V74, V73, V72, V71, V70, V68, V67.
  Open: V77, V76, V69, V66 (X11), V46 (X11); parked: V30, V8. Debts:
  F22 PAID (the tolerance knob landed), F20, F18, F17, F16, F15, F14
  newest-first in the files.
- **Commit title:** `Feat: the flood threshold moves into the panels - ONE Tolerance slider (the Size block's look, in percent for people) drives the wand AND the fill - F22 paid`

### 2026-11-23 — `Fix:` the fill click on a cut hole killed the app — the all-masked flood overflowed the written-bbox arithmetic; the neighbor paths tested (owner bug report in chat)

- **What:** after a select + cut the hole displays WHITE (the canvas paints the
  background beneath transparent pixels), so a fill click aimed at the hole
  can land on the surrounding background; the selection stays active, the
  flood captures every background pixel, the mask skips ALL of them, and
  `paint_flood_pixels` computed the bbox from the untouched
  `i64::MIN/i64::MAX` sentinels — `i64::MIN - i64::MAX` overflowed →
  debug `cargo run` died. The fix: a zero written-bbox sentinel `(0,0,0,0)`
  + the caller's early return — no composite, no sync, NO history node
  (an undo after such a click undoes the CUT, not a phantom fill).
- **Neighbors tested** ("test the other possible bugs nearby"): the fill
  inside the hole paints (headless + GUI), the wand click on the hole
  selects (GUI), a translucent fill reaches transparent pixels — and the
  investigation LOCKED the blend's space: egui's `Color32` stores
  PREMULTIPLIED bytes (`from_rgba_unmultiplied(255,0,0,128)` gives
  `r() == 128`), so the per-pixel src-over already blends premultiplied and
  `from_rgba` can never reject a real color — a test pins it.
- **Files:** `src/app/input.rs` (the guard + the early return + the premul
  comment), `src/app/input/tests.rs` (+3: the in-hole fill paints, the
  all-outside flood survives with a zero bbox, the translucent-over-
  transparent lock), `scripts/gui_cut_fill_check.sh` (the new probe: the
  blob → rect select → the ops-row Cut → the fill inside the hole → the
  wand on the hole, the process-alive checks, the pixel asserts).
- **Verified:** the overflow repro `should_panic` → the fixed code passes;
  7 input tests + the FULL gate ALL GATES GREEN; the GUI probe PASS on the
  fixed binary (the cut emptied the blob — 0 black in the box, the fill
  inside the hole painted 5789 black, the wand click survived, the process
  alive through both crash points); the shots LOOKED AT.
- **Owner-checks:** V78 born (the fix's human pass). VERIFIED in chat:
  V69 (the atlas sheets). Open: V78, V77, V76, V66 (X11), V46 (X11);
  parked: V30, V8.
- **Commit title:** `Fix: the fill click on a cut hole killed the app - the all-masked flood overflowed the written-bbox arithmetic; the neighbor paths tested`

### 2026-11-23 — `Feat:` the magic wand selects like Paint.NET, the Fill tool pours through the SAME flood core (the icon LAST in the Tools grid), Esc deselects from any tool (owner request in chat)

- **What:** three orders in one round. (1) The MAGIC WAND: Select gained a
  third sub-mode (`SelectMode::Wand`) — a click floods the clicked color
  band on the ACTIVE LAYER through the new shared `selection.rs::flood_pixels`
  (4-neighborhood BFS against the SEED's color, per-channel tolerance
  `FLOOD_TOLERANCE` = 32) and selects the reached pixels EXACTLY as a
  `Region::Wand` (sorted pixel list; ants/ops/translate/clip ride the
  existing mask machinery for free); it applies AT press, Shift/Alt still
  add/subtract, a press inside the selection re-wands. (2) The FILL tool
  (`Tool::Fill`, hotkey F, `--tool fill`): a click floods the same core and
  paints the reached pixels src-over with the frozen primary (LMB) or
  secondary (RMB), the selection confines it, one click = one
  `ActionKind::Fill` node ("fill" tree row with its color chip); the icon
  (a metal pail + a falling drop, the pipette's blue) joins the Tools grid
  LAST ("make the fill icon the very last one so the tool order in the
  Tools window is not disturbed"). (3) ESC deselects GLOBALLY
  ("make the Esc button clear the selection") — the guards skip the
  key while a select gesture/preview/Text entry is pending, so every local
  consumer keeps its Esc.
- **Files:** `src/selection.rs` (`Region::Wand` in all five match sites +
  `flood_pixels` + `FLOOD_TOLERANCE`), `src/selection/tests.rs` (+4 tests:
  the band flood, the seed-reference rule, the off-grid seed, the wand
  region lifecycle), `src/tools.rs` (Fill + Wand + the unreachable stroke
  arms), `src/app/input.rs` (F hotkey, the global Esc, `handle_fill_input`
  + `paint_flood_pixels`), `src/app.rs` (the dispatch arm),
  `src/app/selection.rs` (the wand routing + `wand_region` + the module
  doc), `src/app/windows/select_panel.rs` (the wand row),
  `src/app/windows.rs` (the button's mode mark), `src/history_tree.rs`
  (ActionKind::Fill + the "fill" label), `src/app/tool_icons.rs` (TOOLS[9],
  label "Fill (F)", SelectIcon::Wand, SELECT_ICONS[7], the atlas field/try_from
  sizes), `src/app/tool_icons/draw/tools.rs` (draw_fill) +
  `draw/panels.rs` (draw_select_wand) + the drawings tests (+2),
  `src/app/launch.rs` + `src/main.rs` (`--tool fill` + USAGE) + the sync
  test, `src/app/mcp/tools/queries.rs` (the tool_name arm), the probe
  `scripts/gui_wand_fill_check.sh` (new), SANDBOX.md trap 13, TIMING.md.
- **Verified:** FULL gate ALL GATES GREEN 20 s (346 default / 359 mcp,
  clippy `-D warnings`, wasm, driver); the visual driver exit 0; the NEW
  probe PASS on the same binary: six→eleven pencil strokes, F + one click
  floods the white canvas BLACK (white 370561 → 60, the Tool Log "Fill",
  the tree's fill row with its chip), Ctrl+Z restores, V + two Select-button
  clicks reach the Wand mode (the panel row's wand mark active), one wand
  click selects the background — the ants repaint the blob's contour
  (1408 changed pixels vs the baseline), Esc drops it (0 changed). The
  shots LOOKED AT: the 9-button grid with the bucket LAST, the wand mark
  in the mode row, the ants. Probe findings recorded: the xdotool bundle
  needs libxtst6+libxi6 (SANDBOX.md trap 13); a press+release in ONE frame
  never applies a Rect/Lasso drag (an xdotool instant click) — the wand is
  immune by design (press-time apply); three button clicks wrap the mode
  cycle back to Rect (V pre-activates).
- **Owner-checks:** V76 born (the wand/fill/Esc human pass). Open: V76,
  V75, V74, V73, V72, V71, V70, V69, V68, V67, V66 (X11), V46 (X11);
  parked: V30, V8. Debts: F22 born (the flood tolerance is a fixed const —
  Paint.NET's slider is NOT implemented; a knob lands only on the owner's
  word), F20, F18, F17, F16, F15, F14 newest-first in the files.
- **Commit title:** `Feat: the magic wand selects a flooded color band (Paint.NET-style, Region::Wand) - the Fill tool pours through the same flood core with its icon LAST in the Tools grid - Esc deselects from any tool`

### 2026-11-23 — `Fix:` translucent brush strokes no longer darken at the joints — brush/eraser paint through a wet stroke layer (owner bug report in chat)

- **What:** the owner's report: with a semi-transparent brush color the
  joint circles turn less transparent ("a translucent color lays segment over segment and at the
  segment joints the circle becomes less transparent"). Root cause: each frame stroked its smooth pieces onto the
  layer directly — the next frame's start cap (and the press dot) sat on
  the previous frame's end cap, and premultiplied source-over is not
  idempotent, so the alpha stacked at every overlap (measured: 61/255 per
  channel darker at the joint). Fix: brush/eraser gestures paint through
  the WET STROKE LAYER `tools/wet.rs::StrokeWet` — the whole gesture's
  coverage accumulates in a canvas-sized full-alpha scratch (opaque
  source-over = a coverage union), and the layer is recomposited per
  changed region from the gesture-start base with the stroke's alpha
  applied ONCE (the eraser destination-outs by the coverage once — no
  more over-erase at self-overlaps either); idempotent, history/undo
  untouched, the selection clip rides the composite. The tool + color
  freeze at stroke start (one gesture = one node = one tool; a mid-drag
  hotkey switch no longer re-rasterizes with the new tool). Pencil
  unchanged (its trail dedupe stays the translucency guard). SPEC §3.5
  rewritten for all of it.
- **Files:** `src/tools/wet.rs` (+`wet/tests.rs`, 5 tests), `src/tools.rs`,
  `src/app.rs` (`stroke_wet`/`stroke_tool`), `src/app/input.rs` (the wet
  paths, the freezes, the resets), `src/selection.rs`
  (`tight_bounds` → `pub(crate)`), `src/tools/smooth.rs` (docs),
  `scripts/gui_wet_joint_check.sh` (new probe).
- **Verified:** FULL gate ALL GATES GREEN (the stamp — 311 default / 324
  mcp, +6 tests; the app-level regression ran RED on the old path first —
  joint (71,78,86) vs body (132,137,142) — then GREEN); the visual driver
  exit 0; the wet-joint probe PASS (a translucent-red drag: 276 row
  pixels ALL one color, deviation 0); no wasm check (no web-facing paths).
- **Owner-checks:** V72 born (Windows `cargo run`: a translucent brush
  stroke is uniform — joints and the press dot match the body; the eraser
  as before; one node per gesture; a selection still confines). Open:
  V72, V71, V70, V69 (the 4 newest); parked: V30, V8. Debts: F20, F18,
  F17, F16 newest-first in the files.
- **Commit title:** `Fix: translucent brush strokes no longer darken at the joints - brush/eraser paint through a wet stroke layer (StrokeWet)`

- **Owner-checks:** V71 born (brush/eraser icons, the 6 pt chip gap, the
  chipless eraser row). Open: V71, V70, V69, V68, V67, V66 (X11);
  parked: V30, V8. Debts: F20, F18, F17, F16 newest-first in the files.
- **Commit title:** `Feat: the History Tree's brush and eraser rows draw their icons like the pencil - the eraser row drops its color chip and the icon rows pull the chip closer`


### 2026-11-21 — `Feat:` the History Tree's brush and eraser rows draw their icons like the pencil — the eraser row drops its color chip and the icon rows pull the chip closer (owner request in chat)

- **What:** three follow-ups on the tree's row format. (1) The icon-row
  set grows to the three PAINTING tools: `row_icon` maps Brush and
  Eraser too ("like pencil, let's have brush and eraser in the history tree too") — the tree atlas already rasters one icon per `Tool`, so no
  pipeline change. (2) The eraser row paints NO color chip — it erases,
  it does not paint ("for some reason the eraser has a color in the history
  tree — that must not be"): the swatch condition moved into a pure
  `row_swatch` (Start, resize and now Eraser are chipless; the painting
  tools keep theirs), and chipless rows stop reserving chip room in the
  content width. (3) Icon rows pull the chip in to `ICON_CHIP_GAP` = 6 pt
  after the emblem ("so there is a bit less space between the icon and the
  color" — word rows keep `LABEL_GAP` 10). Measured on the probe shot:
  the gap 10 → 6 px, the eraser row chipless, the pitch still 17 px.
- **Files:** `src/app/tree_window/paint.rs` (`row_icon` + the new
  `row_swatch` + `ICON_CHIP_GAP`, the content-width reservation, the
  swatch block, the doc comments), `src/app/tree_window.rs` (the module
  doc), `src/app/tree_window/paint/tests.rs` (the icon-set test renamed
  and extended + the new `the_eraser_row_paints_no_swatch`), the probe
  script (brush + eraser strokes via the B/E hotkeys, the eraser stroke
  crossing the first pencil line, the pink-emblem assertion, the header).
- **Verified:** FULL gate ALL GATES GREEN (the stamp — 305 default / 318
  mcp, +1 test: the chip policy is a code-level fact; clippy `-D
  warnings` clean); the wasm `cargo check` green; the visual driver
  exit 0; the tree probe PASS (gold 40 = pencil+brush emblems, pink 9 =
  the eraser's pink body — a hue nothing else in the scan region has);
  the flagged screenshot LOOKED AT (brush row: icon + chip in tight; the
  eraser row: the pink emblem and NO chip; the chip border measured at
  exactly 6 columns after the icon picture in all three chip rows).


### 2026-11-21 — `Fix:` the History Tree rows sit back-to-back — the icon gap is exactly 0.0625rem; the pencil emblem nudges left-down (owner request in chat)

- **What:** two refinements on top of the size pass. (1) The vertical gap
  between two consecutive row icons is EXACTLY 0.0625rem (= 1 pt; the
  repo's rem convention, `ICON_PT`/`FIRST_OPEN_GAP`): the rows now sit
  BACK-TO-BACK — `row_height = max(text line, TREE_ICON_PT +
  TREE_ICON_GAP)` in `tree_window.rs` (new `TREE_ICON_GAP` const) and
  `paint.rs` cancels egui's default inter-row spacing after every row
  allocation (`ui.add_space(-item_spacing.y)`) — the row height IS the
  pitch, measured 23 → 17 px at ppp 1. (2) The pencil emblem moves a
  touch "left-down" relative to the icon's center: `PENCIL_NUDGE`
  (-1, +1 design pt of the 24 pt emblem space) applied AFTER
  `icon_transform` through the new `primitives.rs::nudged_icon_transform`
  (the shift lands in the transform's translation column) — the direction
  is screen-FIXED (the -45° rotation cannot turn it) and scales with the
  raster; the dump confirms: 24 px insets 4/1/1/4 → 3/2/2/3.
- **Files:** `src/app/tree_window.rs` (the `TREE_ICON_GAP` const + the
  row-height rule), `src/app/tree_window/paint.rs` (the spacing cancel),
  `src/app/tool_icons/draw.rs` (`PENCIL_NUDGE`),
  `src/app/tool_icons/primitives.rs` (`nudged_icon_transform`),
  `src/app/tool_icons/draw/tools.rs` (the pencil dispatcher), the
  tool_icons re-export; SPEC §3.6, AGENTS.md (the tool_icons clause),
  the `TREE_ICON_PT` doc.
- **Verified:** FULL gate ALL GATES GREEN (the stamp — 304 default / 317
  mcp, clippy `-D warnings` clean, no new tests: the geometry rides the
  consts and the probe); the wasm `cargo check` green; the visual driver
  exit 0; the tree probe PASS with `--atlas-test`; the flagged screenshot
  LOOKED AT (the two rings 1 px apart, nothing clipped, the pencil
  off-center as ordered); the measured pitch 17 px and the 24/16 px dump
  insets confirm both changes.
- **Owner-checks:** V70 AMENDED (the refinements fold into the same
  open check). Open: V70, V69, V68, V67, V66, V46 (X11); parked: V30,
  V8. Debts: F20, F18, F17, F16 newest-first in the files.
- **Commit title:** `Fix: the History Tree rows sit back-to-back - the icon gap is exactly 0.0625rem; the pencil emblem nudges a touch left-down`

### 2026-11-21 — `Fix:` the History Tree row icons grow 12 → 16 pt and the row grows to fit them (owner request in chat)

- **What:** the `--atlas-test` rings made the row icons' size readable and
  the owner judged the first 12 pt emblems "too small — there is still quite a lot of free space there". Measured at ppp 1: the row is 15 px
  tall, the opaque backdrop 13, the icon 12 — fitting a bigger icon INTO
  the unchanged row buys only +1 pt, so the row grows WITH the icon:
  `TREE_ICON_PT` 12 → 16 and `row_height =
  max(text line, TREE_ICON_PT + 4 pt)` in `tree_window.rs` — one height
  for every row (the rails' pitch, the dots, the hit rects and the scroll
  fallback all divide it; measured pitch 18 → 23 px). The emblem is now
  the row's tallest element; the swatch (row_height − 4) keeps matching
  it; the backdrop still has its 1 px margins and the ring sits inside.
- **Files:** `src/app/tool_icons.rs` (the constant + its doc),
  `src/app/tree_window.rs` (the row-height floor + the import),
  `src/app/tree_window/paint.rs` (the `row_icon` doc), the atlas tests'
  comment, the dump test's third size (pinned 12 → rides
  `TREE_ICON_PT`), `scripts/gui_tree_icon_check.sh` (extra launch args
  pass through + the header), SPEC §3.6 + §3.12 (the example numbers),
  AGENTS.md (the tool_icons clause).
- **Verified:** FULL gate ALL GATES GREEN (the stamp — 304 default / 317
  mcp, no new tests: the row-size test and the texture counts ride the
  constant); the wasm `cargo check` green; the visual driver exit 0; the
  tree probe PASS (the warm-gold emblem pixels 18 → 42 — 2.3× more ink on
  screen); the flagged before/after screenshots LOOKED AT (12 pt in an
  18 px pitch vs 16 pt in a 23 px pitch — the ring inside the backdrop);
  the 16 px dump measured (pencil 2/1/1/2, Text 2/4/2/3 — ~80% filled).
- **Owner-checks:** V70 born (Windows `cargo run` + `--atlas-test`: the
  pencil rows show the bigger emblem filling its picture, the rows are
  taller and everything stays aligned on BOTH themes). Open: V70, V69,
  V68, V67, V66, V46 (X11); parked: V30, V8. Debts: F20, F18, F17, F16
  newest-first in the files.
- **Commit title:** `Fix: the History Tree row icons grow 12 -> 16 pt and the row grows to fit them (the atlas-test rings showed the room)`

### 2026-11-21 — `Feat:` the `--atlas-test` flag — a static 1 px black-and-white speckle ring on the outer edge of every icon-atlas picture (owner request in chat)

- **What:** the owner observes that the icons are drawn with a gap between
  the picture's edge and the emblem and wants to SEE that edge before
  deciding the next step. The new boolean launch flag `--atlas-test`
  (SPEC §3.12) turns on a diagnostic in the icon pipeline: every atlas
  raster's outermost pixel ring is repainted with a STATIC black-and-white
  speckle — exactly one PHYSICAL pixel thick at any scale (the ring lives
  in the raster, so neither `pixels_per_point` nor the icon size can
  stretch it) and animation-free (a per-pixel coordinate hash replays
  byte-identically on every rebuild). It covers all five icon sets AND the
  pipette cursor's source raster, and it paints OVER the emblem on purpose.
- **Files:** `src/app/tool_icons.rs` (`paint_debug_border`, the
  `ensure(…, debug_border)` parameter applied at the five raster loops),
  `src/app/launch.rs` (the flag: parse arm, field, `apply_to`, module doc),
  `src/app.rs` (the `atlas_test` field + the `ensure` call), `src/main.rs`
  (the `--help` text), SPEC §3.12 (the flag bullet), tests
  (`tool_icons/tests/atlas.rs`: the 6 `ensure` call sites +1 speckle-ring
  test).
- **Verified:** FULL gate ALL GATES GREEN (the stamp — 304 default / 317
  mcp); the wasm `cargo check` green; the visual driver exit 0 (the flag
  off = zero behavior change); the new shot script
  `scripts/gui_atlas_test_shot.sh` PASS with the flag on (364 adjacent
  pure-black/pure-white pixel pairs on screen — the ring's signature; the
  plain UI has none); the flagged screenshot LOOKED AT (the rings read on
  the Tools grid). Measured for the owner's decision: the 24 pt emblems
  leave 2–7 px of empty edge per side (the pencil 4/1/1/4 — the rotated
  drawing's bounding box), the 12 pt tree icons ≤3 px.
- **Owner-checks:** V69 born (Windows: `cargo run -- --atlas-test` — every
  icon picture carries the 1 px speckle ring, the emblem's inset is
  readable on the real screen scale; the cursor ring too). Open: V69, V68,
  V67, V66, V46 (X11); parked: V30, V8. Debts: F20, F18, F17, F16
  newest-first in the files.
- **Commit title:** `Feat: the --atlas-test flag paints a static 1 px black-and-white speckle ring on the outer edge of every icon-atlas picture (the inset diagnostic)`

### 2026-11-23 — `Feat:` eframe `persistence` compiled in, BOTH save channels deliberately off — nothing is saved (owner request in chat)

- What: the owner asked to enable the framework's persistence while saving as
  little as possible and to verify what it actually writes. eframe 0.37's
  `persistence` cargo feature is ON (Cargo.toml) so the storage plumbing exists
  ahead of a real settings decision (SPEC §6 keeps "saving application settings"
  out of scope); the two automatic save channels are OFF: `NativeOptions::
  persist_window = false` (main.rs — the OS window keeps its 1200×800 builder
  default every launch) and `App::persist_egui_memory() -> false` + an explicit
  empty `App::save` (app.rs — the future home of the first persisted setting,
  e.g. the Mouse4/5 opt-in). Nothing calls `epi::set_value`, so the storage's
  dirty flag stays false and eframe's 30-s autosave + the exit save write
  NOTHING. The measured out-of-the-box content this config avoids (feature on,
  defaults elsewhere, 35-s headless session with a stroke): `app.ron` 5 115 bytes
  — the key `"window"` (OS-window geometry + scale factor) + the key `"egui"`
  (the WHOLE egui Memory: every floating-window position/pivot/z-order, collapse
  states, per-widget resize/scroll state, the theme preference, the input
  options). The feature's one unavoidable side effect: the startup-created data
  FOLDER (`~/.local/share/russet` / `%APPDATA%\Russet\data`) — empty by design;
  the web lane writes nothing to localStorage (its only writes ride the same two
  switches — eframe web source).
- Files: Cargo.toml (+`persistence`; the lock gains `ron`/`enumn`/`typeid`),
  Cargo.lock, src/main.rs, src/app.rs (+2 trait methods, `#[cfg(test)] mod
  tests;`), NEW src/app/tests.rs (2 pinned tests: save_writes_nothing over a
  recording Storage double, persist_egui_memory_is_off), src/app/mouse_side.rs
  (doc now points at the wired-but-idle storage), SPEC.md §1 (persistence-policy
  paragraph + the feature list), AGENTS.md (the `default_pos` quirk line),
  DEBTS-verification.md (V74).
- Verified: `bash scripts/verify.sh` ALL GATES GREEN in 148 s (fmt, rules,
  clippy ×2, test ×2 — 325 default / 338 mcp, +2); wasm check green (Cargo.toml
  touched — the wasm lane compiles eframe/persistence too); the storage probes
  headless under Xvfb: with the opt-outs two 35-s sessions (strokes drawn) left
  the data dir EMPTY and the restart screenshot shows the default layout
  unchanged.
- Owner-checks: V74 (Windows: the data folder exists EMPTY, restart restores
  nothing; web: no `egui_memory_ron` in localStorage).
- **Commit title:** `Feat: compile eframe persistence with both save channels off; persist_window false, persist_egui_memory false and an empty App::save keep app.ron unwritten`

### 2026-11-23 — `Feat:` only the Mouse4/Mouse5 choice persists + the Settings window opens from a new menu-bar menu (owner request in chat)

- **What:** two orders in one round: "only the Mouse4/Mouse5 choice should persist" and a Settings item in the top panel opening a window with
  the settings described, ONE dropdown, three options (ask / use / don't use — the meaning his, the wording ours).
  (1) The session-only `Option<Choice>` became the THREE-way persisted
  `MouseSideMode` (Ask = the startup default / Always / Never): the
  modal's Yes/No now settle the choice PERMANENTLY, the ✕ still decides
  nothing, and the Settings dropdown re-opens the question at any time
  (leaving Ask closes an open modal; a settled choice logs to the Tool
  Log). (2) The new **Settings** menu (§3.1: after Theme, before Help —
  Help stays LAST) carries one item "Settings…" opening the Settings
  window (§3.14, NEW `app/settings_window.rs`, the About-window pattern:
  centered on every open, ✕ + Close close it) — the strong setting
  label, the ComboBox (Ask every session / Use for Undo / Redo / Don't
  use) and the CURRENT choice's live description + "The choice is saved
  between sessions." (3) The storage (§1 policy): `App::save` writes
  EXACTLY ONE key `settings/mouse_side_buttons` = the plain string
  "always"/"never" (NO serde — eframe does not re-export it; the
  zero-dependency hand encoding); Ask REMOVES the key and only when
  present (eframe's `remove_string` dirties the file unconditionally
  while `set_string` dirties only on a value change), so an undecided
  user keeps a byte-empty storage — NO app.ron at all; the automatic
  channels stay OFF; a missing/corrupt value loads as Ask; the 30-s
  autosave fires from a FRAME (an idle app never saves) and the exit
  save always runs on a graceful quit.
- **Files:** `src/app/mouse_side.rs` (+ its tests split by topic into
  `tests/{machine,persistence,app_routing}.rs` — the 300-line guard),
  NEW `src/app/settings_window.rs` (+ `tests/`), `src/app.rs` (the field,
  the frame-flow call, `App::save` persist, `new_with` storage load),
  `src/app/menu.rs`, `src/app/tests.rs`, `Cargo.toml` (comment),
  SPEC §1/§3.1/§3.9/§3.14, AGENTS.md (the persistence quirk + the module
  map), NEW `scripts/gui_settings_check.sh`.
- **Verified:** FULL gate ALL GATES GREEN in 24 s (fmt, rules, clippy ×2,
  test ×2 — 340 default / 353 mcp, +15 tests); the visual driver ALL
  SCENARIOS GREEN (15 checks, the mcp binary); the storage probe
  `gui_settings_check.sh` PASS (six headless sessions: A Yes → exactly
  one key "always" via BOTH the autosave and the exit save; B restart
  undoes without re-asking; C No → "never"; D both buttons inert on
  Never; E an untouched AND an unanswered-killed session write NOTHING;
  F the Settings window opens); NO wasm check — no web-facing code
  touched (the AGENTS.md economy rule). The dropdown's own popup could
  not be driven by synthetic xdotool clicks (the palette's popup opens
  fine on the SAME binary) — its change path is pinned by the headless
  tests and rides V75.
- **Owner-checks:** V75 born (Windows `cargo run`: the first Mouse4 press
  asks, Yes/No persist across restarts, the Settings menu opens the
  window, the dropdown's three choices switch live, the Tool Log lines;
  web: one localStorage entry after a choice, none without). V73 amended
  (the choice persists now — the restart-resets clause replaced).
- **Commit title:** `Feat: the Mouse4/Mouse5 choice persists as the ONE saved setting (a plain string key that Ask removes for a zero-write default) and the Settings menu opens the settings window with the three-choice dropdown`

### 2026-11-23 — `Feat:` Mouse4/Mouse5 undo/redo behind a first-press opt-in modal (owner request in chat)

- **What:** the owner's order: "It was suggested to me to add undo and redo on Mouse4 and
  Mouse5… do it like the others, BUT on the first press … ask the user
  through a modal". The side buttons — winit `Back`/`Forward` →
  egui `PointerButton::Extra1`/`Extra2` — follow the browser back/forward
  mapping (Mouse4 = Undo, Mouse5 = Redo, the Ctrl+Z/Ctrl+Y twin). The FIRST
  side press never acts: it opens the centered "Mouse Side Buttons" modal
  (the shared dialog helpers); **Yes** enables for the session, **No**
  disables, the ✕ decides nothing (the next press asks again — the
  session-only choice lives in `App` and dies with the process, SPEC §6
  keeps settings-saving out of scope; the framework's eframe
  `persistence` route for the future is described in the chat reply, not
  wired). Presses are consumed unconditionally and inert while the modal
  is open, while declined, and during an active canvas gesture (stroke /
  Line-Shape preview / Select region+move / Text entry — an undo
  mid-gesture would corrupt the pending node); exhausted stacks are
  silent no-ops (the redo-keys convention); the answer lands in the Tool
  Log. SPEC §3.9 row added.
- **Files:** `src/app/mouse_side.rs` (+`mouse_side/tests.rs`, 12 tests —
  the pure state machine + the real press handler over the real history),
  `src/app.rs` (module, field, init, the two frame-flow hooks),
  `src/app/preview.rs` + `src/app/selection.rs` (`is_active` guards),
  `scripts/gui_mouse_side_check.sh` (new probe), SPEC §3.9.
- **Verified:** FULL gate ALL GATES GREEN (the stamp — 323 default / 336
  mcp, +12 tests); no wasm check (no web-facing paths); the new probe
  PASS end-to-end under Xvfb: stroke painted → first Mouse4 press opened
  the modal AND left the canvas alone → Yes click enabled → Mouse4 undid
  the stroke → Mouse5 redid it.
- **Owner-checks:** V73 (the real-mouse pass on Windows, incl. the ✕
  re-ask behavior).
- **Commit title:** `Feat: Mouse4/Mouse5 undo/redo opt-in - the first side press opens a yes/no modal, the session-only choice routes Mouse4 to undo and Mouse5 to redo, presses stay inert while unanswered, declined or mid-gesture`

### 2026-11-21 — `Refactor:` file_io.rs split under the ~500-line guard — the codecs move out (owner order in chat)

- **What:** pure code motion, no behavior change: the pixel/byte codecs —
  `pixmap_from_image`, `png_compression_type`, `demultiplied_rgba`,
  `encode_png`, `encode_png_with_compression`, `encode_jpeg_with_quality`
  plus the two encoder defaults (`DEFAULT_JPEG_QUALITY`,
  `DEFAULT_PNG_COMPRESSION`) — moved VERBATIM into the new
  `src/file_io/codecs.rs` (the F21 round's approved proposal). The root
  keeps the task/types/dialog glue (`FileTask`/`FileOutcome`,
  `SaveFormat`/`SaveOptions`, the `native`/`web` mods) and re-exports what
  bin code consumes (`app.rs`'s dialog-prefill consts, the MCP snapshot
  tool's `encode_png` — feature-gated like the `save_image_to` re-export);
  the tests import from the owning module. Sizes: file_io.rs 606 → 495,
  codecs.rs 134.
- **Files:** new `src/file_io/codecs.rs`; `src/file_io.rs` (the block out,
  the re-exports in, one stale comment fixed — the
  `FOLDER_PICKING_SUPPORTED` doc still claimed the web stub "returns
  `None`" from the pre-F21 shape); `src/file_io/tests.rs` (the import now
  names `super::codecs`).
- **Verified:** FULL gate ALL GATES GREEN (the stamp — the counts unchanged
  at 299 default / 312 mcp); the wasm `cargo check` green. No driver run —
  no behavior change (pure code motion).
- **Owner-checks:** none born. Open: V67, V66, V46 (X11); parked: V30, V8.
  Debts: F20, F18, F17, F16 newest-first in the files.
- **Commit title:** `Refactor: file_io.rs split under the 500-line guard — the PNG/JPEG codecs and the encoder defaults move verbatim to file_io/codecs.rs (the root keeps the task/types/dialog glue and re-exports what bin code consumes)`

### 2026-11-21 — `Fix:` the native dialogs no longer freeze the window — F21, variant A (owner pick in chat)

- **What:** the File ▸ Open picker (with its decode) and the Save dialog's
  folder pick — the Browse… button AND the Save-click fallback — run on a
  WORKER THREAD now: the blocking portal round-trip left the UI thread
  (GNOME no longer dims the window / offers Force Quit), the window keeps
  painting while a chooser is open, and the image decode no longer stalls
  the frame. ONE shared slot `App::file_task: Option<file_io::FileTask>`
  (BOTH platforms — the web `AsyncFileDialog` rides it too; `WebTask`/
  `WebOutcome` folded into `FileTask`/`FileOutcome`) polled per frame
  (`document::poll_file_task`). The slot doubles as the SINGLE-DIALOG
  GUARD (owner's pick of the two options: "we do not open a new one"): while a
  chooser is open the Open… item and Browse… GRAY and a second request is
  rejected; the Save-click fallback CONTINUES BY ITSELF when its pick
  answers (`save_after_folder_pick` — the pre-F21 one-click save; a
  cancelled pick keeps the dialog open). No task in flight = zero
  machinery (one option check per frame, no threads/timers; a quit with a
  chooser open just drops the detached worker; a worker that dies without
  a verdict resolves the slot with an error instead of wedging it).
- **Files:** `src/file_io.rs` (the `FileTask`/`FileOutcome` handle, the
  spawn glue, the unified web slots), `src/app.rs` (the slot + the
  unconditional poll call), `src/app/document.rs` (the routing + the
  guards), `src/app/save_dialog.rs` (the grayed Browse…), `src/app/menu.rs`
  (the grayed Open…), SPEC §3.7 + §3.10, AGENTS.md (the File-I/O fact),
  +4 tests (`file_io/tests.rs::file_task`).
- **Verified:** FULL gate ALL GATES GREEN (the stamp — 299 default / 312
  mcp); the wasm `cargo check` green; the visual driver ALL SCENARIOS
  GREEN. V67 born (Windows + GNOME: no freeze, the guard, the
  auto-continue, web unchanged).
- **Owner-checks:** V67 born. Open: V67, V66, V46 (X11); parked: V30, V8.
  Debts: F21 PAID (this task); F20, F18, F17, F16 stay open (the files
  carry the full list).
- **Commit title:** `Fix: the native file dialogs run on a worker thread — the portal pick and the image decode leave the UI loop (F21); one polled FileTask slot guards double dialogs and the Save fallback continues after its pick`

### 2026-11-21 — `Feat:` the History Tree rows show the pencil's icon and lose the node id (owner request in chat)

- **What:** two changes to the History Tree rows (owner request
  2026-11-21): (1) EVERY row stops appending the node id — "pencil 7"
  became "pencil", "start 1" "start" (the reading order is the id's
  context; the dot's hover already carries the node); (2) the PENCIL row
  draws the TOOL'S ICON instead of the word — the same emblem the Tools
  window's button shows, from a SECOND, row-sized atlas: `TREE_ICON_PT`
  12 pt ("the size of a capital letter or a bit bigger" — the Body font's
  capital is ~9 pt), rasterized in the same `ensure` pass and key as the
  button icons, a native small raster instead of a downscaled 24 pt
  texture. New tools join the icon rows ONE AT A TIME (the owner's "for now we'll do it only for pencil" — `row_icon` maps only the Pencil).
  Side catch (exposed by the digit removal, fixed in the same edit): the
  crop row used to read "crop {id} crop …" — `CropInfo::summary` opens
  with its own kind word — and without the id the doubling became visible;
  the row now prints the summary alone.
- **Files:** `src/app/tool_icons.rs` (the small atlas: `TREE_ICON_PT`, the
  `tree_icons` set, `tree_texture_id`), `src/app/tree_window/paint.rs` (the
  pure `row_label`/`row_icon` + the textured quad in the row, id-free
  labels) with its new test child `paint/tests.rs` (+3),
  `src/app/tool_icons/tests/atlas.rs` (+1, the counts 25 → 33 / 24 → 32,
  the id-distinct chain, the dump's 12 px pass), doc updates:
  SPEC §3.6 (the row-format bullet + the resize example), AGENTS.md (the
  tool_icons clause + the texture-count fact), the module docs of
  `tree_window.rs` / `history_tree.rs`.
- **Verified:** FULL gate ALL GATES GREEN (the stamp — 303 default / 316
  mcp); the wasm `cargo check` green; the visual driver exit 0; the new
  probe `scripts/gui_tree_icon_check.sh` PROBE PASS (two pencil drags, the
  rails' blue + the icon's warm-gold on the right side); the 12 px icon
  dump and the tree screenshots LOOKED AT (the icons legible at the row
  size, no digits anywhere).
- **Owner-checks:** V68 born (Windows: the pencil rows show the icon at a
  readable size, no digits in any row, the crop summary unchanged).
  Open: V68, V67, V66, V46 (X11); parked: V30, V8. Debts: F20, F18, F17,
  F16 newest-first in the files.
- **Commit title:** `Feat: the History Tree rows drop the node id and the pencil row draws the tool's icon from a new 12 pt row-sized atlas (the crop row loses its doubled kind word)`

### 2026-11-21 — `Refactor:` the five over-guard files split under the 500-line guard — pure code motion (owner order in chat)

- **What:** the owner picked the split list this round (tool_icons/draw.rs,
  app/preview.rs, app/windows.rs, tools.rs, tool_icons.rs; selection.rs +
  app/selection.rs explicitly DEFERRED, history_tree.rs stays owner-deferred):
  `tools.rs` → `tools/shapes.rs` (the polyline/shape rasterizers + the
  outline-placement math); `tool_icons.rs` → `tool_icons/primitives.rs` (the
  shared draw primitives); `tool_icons/draw.rs` → `draw/tools.rs` +
  `draw/panels.rs` (the per-tool drawings / the panel sets, the shared emblem
  geometry stayed in the root); `app/windows.rs` → `windows/settings_panel.rs`
  (the magnetized panel, the icon buttons, the per-tool UIs, SIZE_SLIDER_W);
  `app/preview.rs` → `preview/geometry.rs` + `preview/commit.rs` +
  `preview/overlay.rs` (the pure math / the commits / the live overlay).
  Every item moved VERBATIM (`scripts/split_russet.py`, one stage per file);
  visibility follows the consumers (`pub(crate)`/`pub(super)`/
  `pub(in crate::app::tool_icons)` for the icon dispatchers); the tests
  import moved items from the OWNING module (the "move the test, not the
  visibility" convention — re-exports consumed only by tests are clippy-flagged
  dead weight, PROBLEMS.md ×2). No behavior change by construction.
- **Files:** 8 new files (above), 5 rewritten roots, 4 test-import fixes
  (`tools/tests.rs`, `windows/tests/{common,settings_panel,size_block}.rs`,
  `app/preview/tests.rs`), PROBLEMS.md via `log_problem.sh`.
- **Verified:** FULL gate ALL GATES GREEN (the stamp — 295 default / 308 mcp,
  the counts UNCHANGED — pure motion); clippy `-D warnings` clean on
  --all-targets; no visual driver (no behavior change by construction — the
  308 tests cover the moved units at their new paths).
- **Owner-checks:** the owner's batch recorded this round: V65/V64/V63/
  V62(keep the checkbox)/V61/V60/V59/V58/V57/V56/V53 verified, V46 — the
  Wayland leg (the X11 leg remains); F19 paid (the AccessKit trim), F12 paid
  (the scroll pan stays; F20 born — the touch/tablet surfaces, parked), F10
  paid. Open: V66, V46 (X11); F21 born (the native-dialog freeze — the owner
  picks the fix variant next round).
- **Commit title:** `Refactor: split the five over-guard files — tools/shapes, tool_icons/primitives, draw tools+panels, windows/settings_panel, preview geometry/commit/overlay (pure code motion)`

### 2026-11-21 — `Feat:` an active selection confines every painting tool to its region (owner request in chat)

- **What:** the classic paint-app rule: with a selection active, the
  freehand strokes, the Line/Curve drags, the Shape drags and the Text
  commit paint ONLY inside it (the Eyedropper still reads anywhere, Select
  edits the selection itself). The mask snapshots at each gesture's start
  (`App::selection_clip`; freehand `stroke_clip`, the drags carry it in
  `PreviewState`, Text at commit — the MCP pencil stroke clips the same).
  The pencil filters its plots; the thick strokes rasterize onto a
  transparent bbox scratch (`tools.rs::paint_clipped`) and transfer via
  `selection.rs::stamp_masked` / `erase_masked_by` (the eraser marks its
  footprint — the scratch's alpha IS the erase strength, AA ±1 rounding);
  the text rasterizer skips masked glyph pixels; outside pixels stay
  byte-identical; no selection = the unchanged direct path. The live
  vector previews clip to the selection's cached bounds.
- **Files:** `src/selection.rs` (the transfer helpers), `src/tools.rs` +
  `src/tools/smooth.rs` + `src/text.rs` (the clip param ×5), `src/app.rs`,
  `src/app/input.rs`, `src/app/preview.rs`, `src/app/text_tool.rs`,
  `src/app/selection.rs` (the snapshot + the wiring), `src/app/mcp/tools/
  edits.rs` (the MCP stroke clips), SPEC §3.5 (the canonical "Selection
  clipping" block) + §3.13, SANDBOX.md pitfall 12, the probe
  `scripts/gui_selection_clip.sh`, +13 tests.
- **Verified:** FULL gate ALL GATES GREEN (see the stamp — 295 default /
  308 mcp); the visual driver ALL SCENARIOS GREEN; the probe PROBE PASS
  (the crossing stroke's red stops at x=728 / edge 730, the endpoint 850);
  the wasm `cargo check` green (the target installed into the sandbox
  first). INCIDENT (pitfall 12): a mechanical patch redo used `git
  checkout --` and silently reverted the UNCOMMITTED diameter/guides tests
  to HEAD (282 → 276 caught by the count); restored verbatim from the
  previous round's delivery zip.
- **Owner-checks:** V66 born (Windows + web: draw across a selection with
  each tool — nothing outside it changes; erasing stays inside; text
  commits clipped; no selection = unchanged behavior). Open: V66, V65,
  V64, V63; parked: V30, V8. Debts open: F19, F18, F17, F16.
- **Commit title:** `Feat: an active selection confines every painting tool to its region — the mask snapshots at gesture start, strokes/lines/shapes/text transfer only masked pixels, the MCP stroke obeys the same clip`

### 2026-11-21 — `Fix:` the Outline-placement radios' icons read as the outline — thicker segments running past the icon's edge (owner request in chat)

- **What:** the owner's redraw recipe for the Shape panel's three
  OUTLINE-PLACEMENT icons (outside / centered / inside): the click dot
  stays exactly as it was ("leave the dot as it is"), the
  horizontal/vertical segments become ~2.5× thicker (`OUTLINE_BAND_W` 2.6 →
  6.5 — "2-3 times thicker") and each segment's FAR end now leaves the
  24-pt icon space (`OUTLINE_BAND_LEN` 11 → 17; the bitmap crop = the
  segment visibly IS the outline line continuing beyond the corner
  window). The modes still differ ONLY by where the bands sit relative to
  the dot.
- **Files:** `src/app/tool_icons/draw.rs` (the two constants + the
  composition doc), `src/app/tool_icons/tests/shape_panel.rs` (the probe
  strips/box recomputed for the new band edges), SPEC §3.2 (the placement
  icons' sentence).
- **Verified:** FULL gate ALL GATES GREEN (see the stamp — 282 default /
  295 mcp); the visual driver ALL SCENARIOS GREEN; the icons LOOKED AT on
  the dump (`--ignored icons_dump`) at 256 px and at the real 24 px button
  size — all three distinct, the bands run past the edge, the dot legible
  on band, fill and background alike. No wasm check — no web-facing code
  (the economy rule).
- **Owner-checks:** V65 born (Windows + web: the three radios read as
  outside / centered / inside at a glance; the dot untouched). Open: V65,
  V64, V63, V62; parked: V30, V8. Debts open: F19, F18, F17, F16.
- **Commit title:** `Fix: the Shape panel's Outline-placement radio icons — the segments ~2.5x thicker with their far ends running past the icon's edge so they read as the outline; the click dot untouched`

### 2026-11-21 — `Fix:` the Tools window's button order — the Eyedropper ↔ Select, the Text ↔ Line (owner request in chat)

- **What:** the owner's reorder: the grid's row 2 becomes Eraser +
  Eyedropper (the color-picking pipette reads paint-adjacent), row 3
  Select + Text, row 4 Shape + Line. One array (`TOOLS`) drives the grid,
  the atlas and the icon lookup — the two swaps move the buttons without
  touching anything else; the hotkeys and the tooltips travel with their
  tools.
- **Files:** `src/app/tool_icons.rs` (the `TOOLS` array + its doc), the new
  `src/app/tool_icons/tests/order.rs` (+1 test pinning the layout), SPEC
  §3.8 (the Select row's placement sentence).
- **Verified:** FULL gate ALL GATES GREEN (see the stamp — 282 default /
  295 mcp). The visual probe and the MCP driver were SKIPPED — the owner
  waived them for this round ("a simple little task… do not verify visually and do not use mcp"); the on-screen layout is pinned by the
  order test (the grid fills row-major over `TOOLS`). No wasm check — no
  web-facing code (the economy rule).
- **Owner-checks:** V64 born (Windows + web: the grid reads
  Eraser+Eyedropper, Select+Text, Shape+Line; every hotkey still matches
  its button). Open: V64, V63, V62, V61; parked: V30, V8.
  Debts open: F19, F18, F17, F16.
- **Commit title:** `Fix: the Tools window's button order — the Eyedropper swapped with the Select, the Text with the Line (the TOOLS array drives the grid row-major; hotkeys and tooltips unchanged)`

### 2026-11-21 — `Feat:` the diameter drag previews WHAT IT MEASURES — a dashed chord and the center dot (owner picked idea #3 from the chat)

- **What:** while a diameter-circle gesture is LIVE (Ellipse kind, Shift
  held, the panel's checkbox ON), the overlay draws on top of the shape: a
  thin DASHED chord between the two drag points (the gesture's outline
  color — falling back to the fill for Fill-only gestures) and a small
  white dot with a dark ring at the segment's midpoint (the circle's
  center; the polyline vertex-handle marker style — visible on any canvas
  color). Overlay-only: the commit rasterizes just the ellipse and the
  guides die with the gesture; the flag rides the gesture (Line and the
  Rectangle kind never guide).
- **Files:** `src/app/preview.rs` (the pure `diameter_guides` + the live
  overlay call), `src/app/preview/tests.rs` (+2 tests), SPEC §3.2 (the
  guides sentence), the probe `scripts/gui_diameter_check.sh` (+ the
  MID-DRAG screenshots).
- **Verified:** FULL gate ALL GATES GREEN (see the stamp — 281 default /
  294 mcp); the visual driver ALL SCENARIOS GREEN; the probe PROBE PASS
  with the new mid-drag checks (chord dashes at t=0.25/0.75 of the drag
  segment and the dot's ring at the midpoint with the box ON; no chord red
  and no dot leak with the box OFF; the final-ring measurements
  unchanged). No wasm check — no web-facing code (the economy rule).
- **Owner-checks:** V63 born (Windows + web: the guides visible during a
  diameter drag, gone at release, absent when the checkbox is off or the
  kind is Rectangle/Line). Open: V63, V62, V61, V60; parked: V30, V8.
  Debts open: F19, F18, F17, F16.
- **Commit title:** `Feat: the diameter-circle Shift drag previews WHAT IT MEASURES — a thin dashed chord between the two drag points and a center dot at the segment's midpoint (overlay-only; the commit still rasterizes just the ellipse)`

### 2026-11-21 — `Feat:` the TESTING diameter-circle Shift rule for the Shape tool's Ellipse kind (owner request in chat)

- **What:** with the Ellipse kind selected, a Shift drag no longer pulls the
  free corner onto the proportional circle — the press and release points lie
  ON the circle and the segment between them is its DIAMETER (the center is
  the segment's midpoint). Behind a TESTING checkbox: the Shape panel's FOURTH
  group — the plain `Diameter circle (Shift)` checkbox (startup ON) — shown
  for the ELLIPSE kind only (the owner: nobody should have to read the toggle
  through the rectangle; no dead controls — the row does not exist for the
  Rectangle kind). The flag rides the gesture refreshed live (a mid-drag
  Shift/checkbox flip re-shapes the next frame's preview); the overlay preview
  and the commit rasterize the same bounding square (the pure
  `app/preview.rs::diameter_rect`). The rectangle's Shift rule and the plain
  Shift-less ellipse are untouched (the ellipse itself stays as it was).
- **Files:** `src/tools.rs` (the `shape_diameter_circle` state), `src/app
  /preview.rs` (the rule + the live flag + the commit/overlay geometry),
  `src/app/windows.rs` (the Ellipse-only checkbox row), `src/app/preview
  /tests.rs` (+5 tests), `src/app/windows/tests/settings_panel.rs` (+1 test),
  SPEC §3.2 + §3.9, the new probe `scripts/gui_diameter_check.sh`, SANDBOX.md
  pitfall 11 (raw-Xvfb key events need `xdotool windowfocus` — no WM → no
  input focus; found by this round's probe), PROBLEMS.md (the raw entry).
- **Verified:** FULL gate ALL GATES GREEN (see the stamp — 279 default / 292
  mcp); the visual driver ALL SCENARIOS GREEN under Xvfb through the gates
  binary; the diameter probe PROBE PASS (the checkbox appears only for the
  Ellipse kind; ON: ring center = the drag midpoint, both points on the ring,
  the center unpainted; OFF: the old corner-anchored square). No wasm check —
  no web-facing code (the economy rule).
- **Owner-checks:** V62 born (Windows + web: the checkbox shows only with the
  Ellipse kind; Shift-drag = the circle through the two points; unchecking
  restores the old corner-anchored circle; the rectangle keeps its Shift
  rule; when the verdict lands the checkbox goes away). Open: V62, V61, V60,
  V59; parked: V30, V8. Debts open: F19, F18, F17, F16.
- **Commit title:** `Feat: the Shape tool's Ellipse kind draws the Shift circle THROUGH the two drag points (the segment is its diameter) behind a testing Diameter-circle checkbox shown only for the Ellipse kind`

### 2026-11-20 — `Fix:` the V60 pass — the off-canvas move clips the selection to the canvas — owner bug report; AccessKit/trim audit recorded, nothing changed

- **What:** (1) the owner's V60 bug: dragging a selection PARTIALLY off the
  canvas and then moving it back toward the center RESTORED the full
  region shape over pixels that no longer exist. Root cause: the derived
  views (mask, bounds, ants) were always canvas-clamped, but the OP LIST
  was not — `contains` (the move hit test) and `translate` work on the
  ops, so the next move healed the full shape. Fix: the move commit now
  CLIPS the selection to the canvas (`Selection::clip_to_canvas` — rect
  regions intersect, lasso polygons run a Sutherland–Hodgman clip against
  the canvas rect, fully-outside regions drop, an empty result
  deselects) + 5 tests (the domain clip: the rect shrink, the fully-off
  None, the lasso cut with new crossing vertices; the app level: the
  owner's exact scenario — the clipped shape rides along AND the healed
  corner is not selectable — and a fully-off move deselecting while the
  move node still records). (2) The owner's AccessKit question answered
  READ-ONLY (measured: ≈310 of 761 normal dep edges, ~40% of the graph —
  the zbus/AT-SPI D-Bus bridge; the disable switch is a one-line feature
  removal; what breaks = only screen readers) and the whole trim-candidate
  audit recorded as DEBTS-functional F19 — NOTHING changed per the owner's
  "for now we are thinking".
- **Files:** `selection.rs` (+3 tests: `clipped_to`, the SH helpers,
  `clip_to_canvas`), `app/selection.rs` (the commit wiring), SPEC §3.13
  (the move row's clip rule), DEBTS-functional F19.
- **Verified:** FULL gate ALL GATES GREEN (see the stamp); the visual
  driver + the select probe PASS. No wasm check — no web-facing code (the
  economy rule).
- **Owner-checks:** V61 born (Windows + web: a move partially off-canvas
  shrinks the selection to what survived; the second move keeps the
  clipped shape; a fully-off move deselects). Open: V61, V60, V59, V58;
  parked: V30, V8. Debts open: F19 (the AccessKit/trim decision — the
  owner's), F18, F17, F16, F15.
- **Commit title:** `Fix: the move commit clips the selection to the canvas (rects intersect, lassos Sutherland–Hodgman-clipped) so a partially off-canvas drag no longer heals its old shape; the AccessKit/trim audit parked as F19`

### 2026-11-20 — `Fix:` the V59 pass — clipboard_shortcuts OFF, the overlay move drag, the pan-on-Ctrl+S guard, the real blot — owner bug report

- **What:** the owner's V59 findings: (1) the egui-winit `clipboard_shortcuts`
  conversion is DISABLED (`NativeOptions::clipboard_shortcuts = false`,
  owner: "I disagree with this library's developers") — Ctrl+C/X/V now
  arrive as plain Key events and `consume_key` sees them again; the dedicated
  `Event::Copy/Cut/Paste` stay consumed as the WEB fallback (the browser's
  copy/cut/paste DOM events are the only channel there) with a one-op guard
  (a web frame can carry the same gesture twice — 2 tests); (2) Ctrl+S /
  Ctrl+Shift+S also PANNED on S (the pan reads `key_down` — the pressed
  state — and the save's consume_key does not lift it): an accelerator
  modifier (Ctrl/⌘/Alt) now suppresses the W/A/S/D pan, Shift stays allowed
  (+ test); (3) the move drag REDESIGNED (owner: "a separate element from the canvas... visible past the
  canvas bounds... on release"): the layer is
  written exactly TWICE — the erase at the lift, the stamp at the release —
  the drag rides a FOREGROUND overlay (the floating pixels as a GPU texture
  + the ants, whole-viewport clip, visible past the canvas bounds; the old
  per-frame restore/erase/stamp painted unclear artifacts) (+ 3 tests: the
  no-write-until-release, the live overlay texture, the past-the-bounds
  geometry); (4) the lasso icon is now a real blot: five lobes (9.3–7.2)
  interleaved with five deep waists (5.0–6.2), picked from rendered
  candidates (the second take read as an upside-down pear).
- **Files:** `main.rs`, `app/input.rs` (+ tests), `app/camera.rs` (+ tests),
  `app/selection.rs` (+ tests), `app/tool_icons/draw.rs`, SPEC §3.9 (the
  combo row + the pan row) and §3.13 (the move row).
- **Verified:** FULL gate ALL GATES GREEN (see the stamp); the visual driver
  + the select probe PASS; the blot verified on the cropped screenshot. No
  wasm check — no web-facing code (the economy rule).
- **Owner-checks:** V60 born (Windows + web: the combos fire ONCE and pan
  does not run on Ctrl+S; a clean overlay drag visible past the canvas; the
  blot reads as a blot). Open: V60, V59, V58, V57; parked: V30, V8.
  Debts open: F18, F17, F16, F15. NOTE: `app/selection.rs` (611) and
  `app/tool_icons/draw.rs` (798) grew past the 500-guard — the standing
  split proposal, at task end as the rules ask.
- **Commit title:** `Fix: clipboard_shortcuts off (the combos arrive as Key events), the move drag rides a foreground overlay (no canvas writes until release), Ctrl+S no longer pans, the lasso icon is a five-lobe blot`

### 2026-11-20 — `Fix:` the V58 pass — the move-drag ghost, the dead Ctrl+C/X/V combos, the lasso blot — owner bug report

- **What:** the owner's V58 findings: (1) dragging a selection PRINTED A
  GHOST every frame — `redraw_moved` restored only the ORIGIN rect, so the
  previous frame's stamp survived; the restore now covers origin ∪ last
  frame ∪ new position (the full-layer backup covers all three) + a
  regression test (two redraws — the intermediate stamp must vanish);
  (2) Ctrl+C/X/V did NOTHING — egui-winit's `clipboard_shortcuts` (ON by
  default) converts the combos into DEDICATED `Event::Copy/Cut/Paste` and
  swallows the Key events, so `consume_key` could never match (issue
  #3653; the conversion matches the PHYSICAL keys — the combos now also
  work on non-Latin layouts); the handler consumes the dedicated events
  (the wants-keyboard guard keeps a focused Text-tool field its OS-text
  semantics) + 2 headless tests (the events drive the ops; a bare Key
  event does NOT); (3) the lasso icon read as a CIRCLE — redrawn as an
  irregular round blot (six anchors with varying radii, C1-smoothed
  through the midpoints, the same dashes).
- **Files:** `app/input.rs` (+ tests), `app/selection.rs` (+ tests),
  `app/tool_icons/draw.rs`, SPEC §3.9 (the combo-mechanism row).
- **Verified:** FULL gate ALL GATES GREEN (see the stamp). No wasm check —
  no web-facing code (the economy rule).
- **Owner-checks:** V59 born (Windows + web: a clean drag-move, working
  combos, the blot mark). Open: V59, V58, V57, V56; parked: V30, V8.
  Debts open: F18, F17, F16, F15.
- **Commit title:** `Fix: the move drag leaves no per-frame ghosts (the restore covers the last stamp), Ctrl+C/X/V consume egui-winit's dedicated Copy/Cut/Paste events (consume_key never sees the combos), the lasso icon is an irregular blot`

### 2026-11-20 — `Docs:` PROBLEMS.md — the write-only agent-friction log — owner request

- **What:** the owner asked for a file where EVERY problem the LLM agent runs
  into is recorded, prepended at the very top each time, write-only until HE
  says to read it (then a review of what to improve). Born: `PROBLEMS.md` —
  the rules header, an ABSTRACT entry template (fields are guidance, style
  may vary; content carries the meaning) and the Log with the first real
  entry: `sandbox_check.sh --warm` reported a warm-up that never ran (rustup
  missing, `cargo: command not found`, yet "[yes] … verify.sh is hot" printed).
  The same edit adds the AGENTS.md section "Agent-friction log — PROBLEMS.md"
  (write-only rule: never read/dedup/act/clean; prepend on the spot; bookkeeping,
  never a task; durable facts still move to their canonical homes) + one line in
  "Source of truth". The second entry (same session): egui `Rect` has no
  `min_x/max_x` fields — the `left()/right()/top()/bottom()` methods, now an
  AGENTS.md API-quirks line.
- **Files:** `PROBLEMS.md` (new), `AGENTS.md`; PROGRESS (snapshot row + this
  entry + stamp).
- **Verified:** part of the round's FULL gate (see the panel-spacing entry
  below — the diff touches `.md` + `.rs`, so the docs-only shortcut does NOT
  apply; rules.sh HARD green covers the doc side).
- **Owner-checks:** none new — the owner reads PROBLEMS.md whenever HE decides
  to (no V; the file's purpose is the review itself). Open: V54, V53, V46;
  parked: V30, V8. Debts open: F17, F16, F15.
- **Commit title:** `Add PROBLEMS.md — the write-only agent-friction log (entries prepended raw, never read until the owner says so) + the AGENTS.md rule`

### 2026-11-20 — `Feat:` the Shape panel's spacing pass — owner request

- **What:** the owner's two spacing rules for the magnetized Shape panel:
  the buttons' HORIZONTAL gap must be EXACTLY the gap between the elements
  in the Tools window, and VERTICALLY the rows sit "a bit further" — a bit
  further apart. Done: `shape_settings_ui` sets `item_spacing.x =
  TOOL_GRID_GAP` (6 pt — the Tools grid's own gap; egui's default 8 pt
  applied before) so all three rows inherit it, and `SHAPE_GROUP_GAP`
  6 → 9 (the rows separate by 12 pt = the 3-pt item spacing + the gap, a
  step above the 6-pt horizontal one). No other behavior touched — the
  Line/Text/Size panels keep egui's defaults.
- **Files:** `src/app/windows.rs` (the two constants + the fn doc), tests:
  `windows/tests/settings_panel.rs` (+1 gap-measuring test over the real
  rects: 2/3/3 buttons, in-row gaps == `TOOL_GRID_GAP`, row gaps == 3 +
  `SHAPE_GROUP_GAP` > the horizontal one); SPEC §3.2 (the spacing facts),
  PROGRESS (snapshot + entry + stamp; the icon-buttons entry moved to the
  archive under this round's budget).
- **Verified:** FULL gate ALL GATES GREEN 73 s: fmt clean, rules HARD green,
  clippy `-D warnings` green (default + mcp), `cargo test --profile gates`
  240 green both lanes (+1 ignored; +1 net test); NO wasm check (no
  web-facing code — the economy rule); the visual driver ALL SCENARIOS
  GREEN under Xvfb; PLUS the GUI probe (the probe scripts kept OUT of the
  repo): the real binary's screenshot PIXEL-MEASURED — every panel square
  28 px, in-row gaps 6 px == the Tools grid's own measured 6 px on the SAME
  shot, the rows 12 px apart.
- **Owner-checks:** V54 born (the Windows + Web pass: the panel's buttons
  horizontal gap reads the same as the Tools window's grid gap, the three
  groups read further apart vertically; nothing else moved). Open: V54,
  V53, V46; parked: V30, V8. Debts open: F17, F16, F15.
- **Commit title:** `Shape panel: the buttons sit exactly the Tools window's grid gap apart horizontally, the rows a step further apart vertically`


### 2026-11-20 — `Feat:` the Shape panel's MODE radio over the tool's icon — owner request

- **What:** the owner verified V51 and asked to make the MODE row better: the
  two toggles should NOT repeat the selected shape — they should use the
  Shape TOOL's icon — and become THREE choices, "a radio". Done exactly so: a
  new `tools.rs::ShapePaint` (Fill / Outline / FillOutline — the former
  `shape_fill`/`shape_outline` bools retired; the hidden "both on" state a
  second click used to reach is now the explicit third radio choice), the
  panel's MODE row is three `icon_button` radios over it, and the three MODE
  icons draw the TOOL EMBLEM (`draw.rs::EMBLEM_RECT` + `emblem_circle()`, one
  geometry with `draw_shape`): solid ink (Fill), rim only (Outline;
  pixel-for-pixel the tool's button, test-asserted), the gray
  `SHAPE_PREVIEW_FILL` under the rim (Fill+Outline). Tooltips carry the old
  words + "Fill + Outline"; the icons are kind-INDEPENDENT again (the atlas
  key is pixels-per-point ALONE — `ensure` lost the kind argument); the
  wells/commit logic needed NO change (`rasterize_shape` always supported
  fill+stroke; the color rules take the radio's `fills()`/`outlines()`).
- **Files:** `src/tools.rs` (ShapePaint + ToolState.shape_paint),
  `src/app/tool_icons.rs` (ShapeIcon::FillOutline, 5 icons, the f32 key),
  `src/app/tool_icons/draw.rs` (the emblem consts + draw_paint_mode),
  `src/app/windows.rs` (the radio row; the toggled_* helpers retired),
  `src/app/preview.rs` + `colors.rs` (the call site + docs), `src/app.rs`
  (the ensure call), tests: tool_icons/{tests,atlas,shape_panel}.rs +
  windows/tests/settings_panel.rs + tools/tests.rs + preview/tests.rs
  (+4 net), SPEC §3.2, AGENTS (the module map + the texture-count quirk),
  TIMING (4 rows), DEBTS-verification (V51 + V48 closed, V52 born),
  PROGRESS (snapshot + entry + stamp; the slider-captions entry moved to
  PROGRESS-archive.md).
- **Verified:** FULL gate ALL GATES GREEN 12 s hot: fmt clean, rules HARD
  green (the OVER-GUARD note is the owner-deferred history_tree.rs 569),
  clippy `-D warnings` green (default + mcp), `cargo test --profile gates`
  218 default / 231 mcp green (+1 ignored each; +4 tests); NO wasm check
  (the diff touches no web-facing code — the economy rule); the visual
  driver ALL SCENARIOS GREEN under Xvfb; PLUS the GUI probe screenshots:
  the three-radio panel, the "Fill + Outline" tooltip, a Fill+Outline
  rectangle (red fill + black rim) drawn through the real binary, and the
  256 px design sheet of all five icons.
- **Owner-checks:** V52 born (the Windows + Web pass: the three radios on
  the tool's icon, exactly one active, the tooltips, a Fill+Outline shape
  painting both wells; the kind switch must NOT touch the MODE row). V51
  closed verified in chat ("Checked V51") and V48 too ("checked V48").
  Open: V52, V46; parked: V30, V8. Debts open: F17, F16, F15.
- **Commit title:** `Shape panel: the Fill/Outline toggles become a three-way radio over the Shape tool's icon (solid Fill, hollow Outline, gray-under-the-rim Fill+Outline, the old words as tooltips, the atlas kind-independent again)`


### 2026-11-20 — `Feat:` the Shape tool's outline placement radio (outside / centered / inside) — owner request

- **What:** the owner approved V52 and ordered a THIRD Shape-panel group: three
  outline placements over the drag's two mouse points — OUTSIDE (the outline
  fully beyond them: its inner edge = the shape's boundary), CENTERED (the
  classic straddle — the old look, the startup default) and INSIDE (fully
  within them: its outer edge = the boundary). New `tools.rs::ShapeOutline` +
  `ToolState.shape_outline` (default Center); `rasterize_shape` strokes a path
  SHIFTED half a stroke width outward/inward (the pure `outline_stroke_bounds`,
  the inward shift clamped for thinner-than-stroke shapes), the dirty rect
  covers the Outside reach, the fill always stays exactly the two points; the
  gesture CARRIES the placement like its colors (a mid-drag switch cannot
  change the release); the preview matches every mode (the rect: egui's
  Outside/Middle/Inside stroke kind; the ellipse: radii shifted by the same
  half screen-stroke width). The panel's THIRD row (after another group gap):
  three icon radios whose icons ALWAYS draw a SQUARE's corner — the gray fill
  quadrant (where the shape is), the click dot (white core + ink ring) and two
  ink segments along the outline's lines in the mode's position
  (`draw.rs::draw_outline_mode`); tooltips "Outline outside" / "Outline
  centered" / "Outline inside". The Shape-panel icon set is EIGHT now.
- **Files:** `tools.rs`, `app/preview.rs`, `app/windows.rs`,
  `app/tool_icons.rs` (8 icons), `app/tool_icons/draw.rs` (+draw_outline_mode);
  tests: tools/tests.rs (+5), tool_icons/{tests,shape_panel,atlas}.rs,
  windows/tests/settings_panel.rs (+1 + bounds); SPEC §3.2, TIMING (+2 rows),
  DEBTS-verification (V52 closed, V53 born), PROGRESS (stamp + entry + the
  save-dialog-layout entry and the 2026-11-19 snapshot extras moved to the
  archive).
- **Verified:** FULL gate ALL GATES GREEN 18 s hot: fmt clean, rules HARD
  green, clippy `-D warnings` green (default + mcp), `cargo test --profile
  gates` 239 green BOTH lanes (+1 ignored; +5 net tests); NO wasm check (the
  diff touches no web-facing code — the economy rule); the visual driver ALL
  SCENARIOS GREEN under Xvfb; PLUS the GUI probe through the real binary
  (xdotool + ffmpeg): the three-group panel, all three tooltips, three
  rectangles one per mode — PIXEL-MEASURED on the screenshots: Inside's outer
  edge == the drag bounds (350..550), Outside's band = the bounds ± 8
  (642..858), Center straddles ± 4 (346..554); the 256 px + 24 px icon sheets.
- **Owner-checks:** V53 born (the Windows + Web pass: the third row's three
  corner radios — always a square's corner, the gray fill, the click dot, the
  bands; the startup default Centered; a shape drawn in each mode — Outside
  grows the footprint, Inside stays within the drag; the kind switch must not
  affect the row). Open: V53, V46; parked: V30, V8. Debts open: F17, F16, F15.
- **Commit title:** `Shape tool: the outline placement becomes a second three-way radio (outside the two points / straddling them as before / inside them), the corner icons show the click dot and the outline bands against the gray fill, the panel's groups separated by distance`

### 2026-11-20 — `Feat:` the Shape panel's icon buttons — owner request

- **What:** the owner reviewed V50 ("far better now") and reshaped the Shape
  tool's settings panel: the word radio and the Fill/Outline checkboxes became ICON
  BUTTONS in the Tools-window button style. The KIND row = two buttons — square /
  circle drawn as neutral previews (mid-gray fill + the fixed ink rim) selecting
  Rectangle / Ellipse; after a group gap (`SHAPE_GROUP_GAP`, the
  distance-separates-meaning principle) the MODE row = two toggles — Fill (the
  current kind SOLID in the fixed ink) and Outline (HOLLOW) — whose icons preview
  the CURRENT kind: the atlas key is (pixels-per-point, kind) and a kind switch
  re-rasterizes (egui's `load_texture_cached` dedupes identical content — only the
  two toggles' pixels re-upload). Hovering shows EXACTLY the old words; the
  at-least-one-mode invariant lives in pure `toggled_fill`/`toggled_outline`; the
  shared `icon_button` fn now draws the Tools grid's buttons AND the panel's.
- **Files:** `src/app/tool_icons.rs` (ShapeIcon + shape_icon_label +
  shape_texture_id; the Atlas key + `shape_icons`), `src/app/tool_icons/draw.rs`
  (rasterize_shape_icon + the two drawings + SHAPE_PREVIEW_FILL),
  `src/app/windows.rs` (icon_button extracted; shape_settings_ui + the toggles),
  `src/app.rs` (the ensure call passes the kind), `src/tools.rs` (ShapeKind +Debug),
  `src/app/tool_icons/tests.rs` split by topic per Tests rule 7 (94 + drawings 199
  + atlas 244 + shape_panel 104; +5 tests), `src/app/windows/tests/settings_panel.rs`
  (+2), SPEC §3.2 (the panel bullets), TIMING (2 rows), DEBTS-verification (V50
  closed verified, V51 born), PROGRESS (snapshot + entry + stamp).
- **Verified:** FULL gate ALL GATES GREEN 16 s hot: fmt clean, rules HARD green
  (the OVER-GUARD note is the owner-deferred history_tree.rs 569 again), clippy
  `-D warnings` green (default + mcp), `cargo test --profile gates` 227 / 227 green
  (+1 ignored each; +5 tests); NO wasm check (the diff touches no web-facing code —
  the economy rule); the visual driver ALL SCENARIOS GREEN under Xvfb + the GUI
  click-through with screenshots: the rectangle state, the Ellipse click turning
  the toggles round, the "Rectangle" tooltip, an ellipse drawn on canvas.
- **Owner-checks:** V51 born (the Windows + Web pass: the four buttons, the
  tooltips, the kind switch re-rounding the toggles, drawing from the panel state).
  V50 closed verified in chat (the owner: "checked how the Save window looks — far better now"). Open: V51, V48, V46; parked: V30, V8. Debts open: F17,
  F16, F15.
- **Commit title:** `Shape panel: the Kind radio and the Fill/Outline checkboxes become Tools-style icon buttons (gray square/circle previews, solid/hollow toggles previewing the current kind, the old words as tooltips)`

### 2026-11-20 — `Feat:` the Save dialog's slider meaning captions — owner request

- **What:** the owner looked at the V48 dialog and asked to tell the user what
  the slider's numbers MEAN ("even I wasn't quite sure"). Under EACH knob the
  dialog now shows a live caption + a fixed trade-off line: PNG —
  "<level> — stored raw / light packing / balanced packing / tight packing: …"
  + "The picture is identical at every level — the slider only trades file
  size against save speed."; JPEG — "<quality> — near-perfect picture / high
  quality / medium quality / low quality: …" + "Lower = a smaller file, but
  the picture loses more detail." The captions are pure bucket helpers
  (`png_compression_hint` / `jpeg_quality_hint`), loop-tested over EVERY stop
  (each of 0..=9 / 1..=100 names its own number); the two headless render
  tests over the REAL dialog assert the default captions + tails. No encoding
  change — pixels and bytes are exactly what V48 saved.
- **Files:** `src/app/save_dialog.rs` (the two helpers + the two tails + the
  caption rows), `src/app/save_dialog/tests.rs` (+2 tests, 2 extended),
  SPEC §3.7, DEBTS-verification (V49 born), PROGRESS (snapshot + entry +
  stamp; the docs-only + V45/V46 entries moved to PROGRESS-archive.md).
- **Verified:** FULL gate ALL GATES GREEN 16 s hot: fmt clean, rules HARD
  green, clippy `-D warnings` green (default + mcp), `cargo test --profile
  gates` 220 default / 220 mcp green (+1 ignored each; +2 tests); `cargo
  check --target wasm32-unknown-unknown` green (the dialog compiles into the
  web build); the visual driver ALL SCENARIOS GREEN under Xvfb (the gates+mcp
  binary). No TIMING rows — every command ran under a minute.
- **Owner-checks:** V49 born (the Windows + Web pass: drag each slider — the
  caption tracks the number and names its effect; the wording must be clear
  to a fresh user). Open: V49, V48, V46; parked: V30, V8. Debts open: F17,
  F16, F15.
- **Commit title:** `Save dialog: a live caption under each slider explains the current number (PNG level = packing effort: file size vs save speed, pixels identical at every level; JPEG quality = look vs file size) + the fixed trade-off tails`

### 2026-11-20 — `Feat:` the Save dialog's Compression slider + the Lossless row — owner request

- **What:** the owner asked for a save-time compression slider and THE most
  important checkbox — the lossless guarantee (PNG first; JPEG "if possible").
  The pinned image 0.25.10 PNG encoder exposes the REAL deflate scale
  (`CompressionType::Level`: 0 = store, 1..=9 = exact effort) — the PNG row's
  "Compression" slider 0..=9 (default 6 = flate2's balanced middle) has NO
  placebo stops: every stop is a distinct setting, file size + encode time
  trade, pixels never (the round-trip test decodes 0/6/9 byte-identical; the
  pre-slider fdeflate "Fast" settings live on only in the MCP/path export).
  The "Lossless" checkbox is the owner's guarantee — deliberately a per-format
  LOCKED DISPLAY, not a toggle (a toggle would be a placebo on both formats):
  PNG locks it ON ("always — PNG is lossless"), JPEG locks it OFF ("never —
  JPEG is always lossy" — the standard's lossless mode is neither writable by
  the pinned encoder nor decodable by mainstream browsers); JPEG keeps its
  Quality slider. A new `SaveOptions` (format + jpeg_quality + png_compression,
  both clamped in `commit_save_dialog`) carries the choices through the native
  save AND the web download unchanged.
- **Files:** `src/file_io.rs` (SaveOptions + DEFAULT_PNG_COMPRESSION +
  png_compression_type + encode_png_with_compression; encode_png keeps the
  legacy settings), `src/file_io/tests.rs` (+4), `src/app/save_dialog.rs` (the
  per-format knob match + the Lossless row), `src/app/save_dialog/tests.rs`
  (+2 headless render tests over the REAL `App::save_dialog`), `src/app.rs`
  (save_png_compression field), `src/app/document.rs` (the SaveOptions glue),
  SPEC §3.7, TIMING (3 rows), DEBTS-verification (V47 closed verified, V48
  born), PROGRESS (snapshot + entry + stamp; the pencil entry moved to
  PROGRESS-archive.md).
- **Verified:** FULL gate ALL GATES GREEN 186 s cold (the fresh sandbox — the
  gates lane's dep graph compiled inside it), then 13 s hot after the test
  additions: fmt clean, rules HARD green, clippy `-D warnings` green (default
  + mcp), `cargo test --profile gates` 218 default / 218 mcp green (+1 ignored
  each; +6 tests); `cargo check --target wasm32-unknown-unknown` green
  (web-facing); the visual driver ALL SCENARIOS GREEN under Xvfb.
- **Owner-checks:** V48 born (the Windows + Web pass: the slider changes the
  file size but not the pixels; the Lossless row's two locked states; both
  formats land with the composed names). V47 closed verified in chat (the
  direct-download pass). Open: V48, V46; parked: V30, V8. Debts open: F17,
  F16, F15.
- **Commit title:** `Save dialog: a PNG Compression slider 0..=9 (the encoder's real deflate stops, pixels never change) + the per-format Lossless row (locked on for PNG, locked off for JPEG) carried by SaveOptions through native and web`
### 2026-11-20 — Docs: the docs-only gate exemption into AGENTS.md — owner request

- **What:** rules only, zero code: the owner asked to record that a task touching ONLY the
  documentation (a `.md`-only diff) runs NO tests and NO builds — the full gate repeatedly ran
  over such diffs. AGENTS.md "Commands": the old "docs/comment-only edits: `cargo check` is
  enough" bullet is REWRITTEN — a docs-only round's done-gate is `scripts/rules.sh` ALONE
  (grep-level, no cargo; still validates the PROGRESS.md budgets) plus the delivery
  byte-compares; NO `verify.sh`, NO `cargo check`/fmt/clippy/test, NO wasm check, NO new
  tests; anything beyond `.md` (Rust, `scripts/`, `Cargo.toml`/lock, flake, CI, `web/`) runs
  the full gate as before, and comment-only edits INSIDE `.rs` files keep the `cargo check`
  quick loop. Pointers added in the Done-gate bullet and Tests rule 4.
- **Files:** `AGENTS.md` (the docs-only bullet rewritten + 2 pointers), PROGRESS.md
  (snapshot row + this entry).
- **Verified:** docs-only per the new rule — `scripts/rules.sh` HARD green (no cargo runs),
  the deliver.sh byte-compares green.
- **Owner-checks:** none born. Open: V46; parked: V30, V8. Debts open: F17, F16, F15.
- **Commit title:** `AGENTS.md: docs-only rounds skip the cargo gate (rules.sh + delivery byte-compares suffice; builds/tests stay for any non-.md diff)`

### 2026-11-20 — `Fix:` the web save's rfd fallback window — the direct Blob download — owner request

- **What:** on web the "Save Image" dialog's confirm handed the composed name + format +
  quality to `rfd::AsyncFileDialog::save_file()` — and rfd 0.15.4's wasm backend pops its
  own DOM fallback ("click here to download your file", Ok/Cancel — the owner's screenshot)
  BEFORE writing the bytes. Replaced by the DIRECT download: `file_io.rs::web::download_image`
  encodes the pixmap, wraps it in a Blob of the format's MIME type (new
  `SaveFormat::mime_type`), creates an object URL, one synthetic click on a DETACHED
  `<a download>` anchor carrying the composed name, the URL revoked on a 10 s grace timer
  (a one-shot forgotten Closure); the browser owns where the file lands (§3.10), there is
  nothing to cancel — the task always resolves to a saved image or the "Error" popup, and
  rfd stays only on the OPEN path. js-sys + wasm-bindgen reached through
  wasm-bindgen-futures' PUBLIC re-exports (`pub use js_sys; pub use wasm_bindgen;`) — zero
  manifest additions; the web-sys line gains the 8 feature gates the DOM path needs. The
  defect class is browser-only: the headless regression guard is the MIME-mapping test,
  the look pass is V47.
- **Files:** `src/file_io.rs` (SaveFormat::mime_type + web::download_image;
  save_image_as rewritten), `Cargo.toml` (the web-sys feature gates + the why-comment),
  `src/file_io/tests.rs` (+1 test), SPEC §3.7, TIMING (2 rows), DEBTS-verification
  (V47 born), PROGRESS (snapshot + entry + stamp; the smooth-strokes entry moved to
  PROGRESS-archive.md).
- **Verified:** FULL gate ALL GATES GREEN 114 s cold (fresh sandbox, toolchain re-installed)
  — fmt clean, rules HARD green, clippy `-D warnings` green (default + mcp),
  `cargo test --profile gates` 212 default / 212 mcp green (+1 ignored each; +1 test);
  `cargo check --target wasm32-unknown-unknown` green (the wasm economy rule — a
  web-facing change); the visual driver ALL SCENARIOS GREEN under Xvfb. NOTE: the wasm
  clippy/test lane has a PRE-EXISTING failure (launch/tests.rs imports the native-only
  `crate::USAGE`) — untouched this round; the repo's wasm bar is the cargo check.
- **Owner-checks:** V47 born (the browser pass: Save/Save As download the image
  IMMEDIATELY — no fallback window; both formats + the JPEG quality land with the
  composed names; title/dirty state update as before; Open still opens the picker).
  Open: V47, V46 (X11/Wayland), V30 (parked), V8 (parked); debts F17, F16, F15.
- **Commit title:** `Web save downloads directly: the Save dialog's bytes go straight to the browser as a Blob over an object URL + one synthetic anchor click (rfd's "click here to download your file" fallback window is gone; the URL revokes on a grace timer; js-sys rides the wasm-bindgen-futures re-exports)`

### 2026-11-20 — Docs: V45 verified (Windows + Web); the smooth-stroke X11/Wayland pass opens V46 — owner request

- **What:** bookkeeping only, zero code: the owner verified the pencil drifting-pen pass
  in chat in BOTH Windows and the Web build — V45 closed verified in DEBTS-verification.md;
  his remaining platform leg (the same smooth-stroke checklist on Linux, X11 AND Wayland,
  the flake's native lanes) born as V46 in the same edit. The chat also answered,
  informationally, the per-tool coverage of the smooth-stroke work: the V44 curve
  smoothing feeds ALL THREE freehand tools; the V45 drifting-pen stability fix is
  PENCIL-ONLY — `rasterize_smooth_pieces` branches on `Tool::Pencil`, while the brush and
  eraser stroke ONE continuous tiny-skia path per frame (`trail`/`pin` ignored there), so
  the per-run-restart defect class (double-covered columns, holes) cannot exist on them.
- **Files:** DEBTS-verification.md (V46 born; V45 → Resolved), PROGRESS.md (snapshot row
  + this entry; the flake entry moved to PROGRESS-archive.md — the Log budget).
- **Verified:** docs-only — the Rust tree stays byte-identical to the owner-verified V45
  delivery; `rules.sh` HARD green + `cargo fmt --check` clean before and after; the
  deliver.sh byte-compares green.
- **Owner-checks:** V45 verified in chat (Windows + Web). Open: V46; parked: V30, V8.
  Debts open: F17, F16, F15.
- **Commit title:** `Debts: V45 verified (Windows + Web); the smooth-stroke X11/Wayland pass opens V46`

### 2026-11-19 — `Feat:` smooth freehand strokes — owner request

- **What:** the fast-stroke polygon look is gone on ALL THREE freehand tools (owner:
  "when you move the mouse fast you get a jagged line" — pencil, brush and eraser alike).
  The gesture now feeds EVERY coalesced `Event::PointerMoved` of the frame (the old code
  kept only `latest_pos` — one point per frame) into a midpoint-quadratic smoothing
  window — NEW `tools/smooth.rs`: the first point emits the straight filler
  `start → mid(start, p)`, every next point the quad
  `mid(prev2, prev1) → (control prev1) → mid(prev1, p)` (C1-continuous, never overshoots),
  release closes with `mid(prev1, p) → p`. Brush/eraser stroke the frame's pieces as ONE
  tiny-skia path (no per-segment cap seams; the horizontal/vertical zero-bounds epsilon
  nudge carried over from `rasterize_polyline`); the pencil keeps its 1 px Bresenham
  trail — quads flatten to ~1 px steps (≤ 64 per piece) and consecutive duplicate pixels
  are DEDUPED (`stroke_last_pixel` lives on the gesture — a translucent color must not
  double-blend at the subdivision/frame joints). Pieces rasterize in ONE batch per frame
  (one composite + one `set_partial` per frame); the gesture paints with the color
  captured at stroke start — a mid-gesture well swap no longer recolors the remainder
  (matches the single-color history node). `draw_segment` stays for the press dot + MCP
  paths; SPEC §3.5 rewritten in the same edit.
- **Files:** NEW `src/tools/smooth.rs` (301) + `smooth/tests.rs` split by Tests rule 7
  into `tests/window.rs` (7 tests) + `tests/raster.rs` (8), `src/tools.rs` (the child
  module + re-exports), `src/app/input.rs` (+ NEW `input/tests.rs`, 2 tests — the
  pointer-move stream helper), `src/app.rs` (`last_pos` → `stroke_smooth` +
  `stroke_last_pixel`), SPEC §3.5, DEBTS-verification.md (V44 born; V43's row restored
  + closed, V42/V41 closed), TIMING (2 cold rows), PROGRESS (snapshot + entry + stamp
  + compaction).
- **Verified:** FULL hot gate ALL GATES GREEN 14 s — fmt clean, rules HARD green,
  clippy `-D warnings` green (default + mcp), `cargo test --profile gates` 209 default /
  209 mcp green (+1 ignored each; +17 tests); visual driver ALL SCENARIOS GREEN under
  Xvfb through the gates+mcp binary.
- **Owner-checks:** V44 born (the Windows feel pass: fast strokes smooth on all three
  tools, the pencil stays 1 px with staircase diagonals, translucent colors behave,
  undo still one node per gesture). Closed by the owner's word in chat: V43, V42, V41
  (V43's DEBTS row had never landed — the flake round's bookkeeping gap; restored +
  closed). Open: V44, V30 (parked), V8 (parked); debts F17 (the format-set decision),
  F16, F15.
- **Commit title:** `Smooth freehand strokes: every coalesced pointer move feeds the midpoint-quadratic window (new tools/smooth.rs); brush/eraser stroke one C1 path per frame with a batched dirty rect; the pencil keeps its 1 px Bresenham trail along the smoothed centerline`

### 2026-11-19 — `Feat:` the flake drives the trunk lanes — owner request

- **What:** the owner asked for `nix build` / `nix run` around `trunk build`, `trunk serve`
  and `trunk build --release`. Mapping: `nix run .#web-serve` → `trunk serve`;
  `nix run .#web-build` → `trunk build`; `nix run .#web-build-release` →
  `trunk build --release`; `nix run` (no attribute) KEEPS the native release app (owner
  decision same day: "easier on the brain" — the default stays native, the web apps are
  explicit); `nix build` / `.#russet-dev` unchanged. The web commands live as APPS, not
  packages, deliberately: apps execute OUTSIDE the nix sandbox, so trunk self-manages its
  tools — the wasm-bindgen 0.2.130 matching OUR Cargo.lock and its pinned wasm-opt
  download on first use (`~/.cache/trunk`), exactly like a manual run; a sandboxed
  `nix build` of the site would need a fixed-output dist/ hash per commit. Trunk itself:
  the repo pins 0.22.1 (SPEC §8 — web/index.html's wasm-opt workaround depends on it)
  while nixpkgs carries 0.21.14, so the flake BUILDS trunk 0.22.1 from the crates.io
  source: fetchurl of the .crate, the shipped Cargo.lock vendored hash-free
  (`cargoLock.lockFile` — the same mechanism the native packages use). Default features =
  update_check + rustls (openssl-* never compile — the unused native-tls permutation;
  rustls/ring needs only a C compiler). nixpkgs rustc ships the wasm32 std by default
  (verified in rustc.nix) — no extra toolchain input. `nix develop` gains the pinned trunk.
- **Files:** `flake.nix` (the webLane helper + apps + devShell + header), `README.md`,
  `SPEC.md` (§8), `AGENTS.md` (the flake fact), PROGRESS (snapshot + entry).
- **Verified:** both fetchurl hashes computed from the REAL downloads (hashes and the
  nixpkgs checks live in flake.nix); no nix binary in this sandbox (`nix build` /
  `nix run` are V43), so the owner probes caught FOUR real defects, each fixed same
  day: (1) a dup-`russet` app (my default-revert) — flake failed to evaluate; alias
  dropped; the balance check now also hard-fails on duplicate attrset keys (proven
  on the defective tree); (2) zstd-sys panicked in the trunk build: nixpkgs'
  cargo-setup-hook exports ZSTD_SYS_USE_PKG_CONFIG=1 for EVERY buildRustPackage
  (hook :120, rev f4a03c0) — build.rs probes the system libzstd, absent from the
  sandbox; fixed with pkg-config + zstd inputs; the next probe CONFIRMED it: trunk
  built and started serving; (3) `linker cc not found` — cargo compiles HOST
  build-scripts first and a bare NixOS shell has no linker; fixed with stdenv.cc in
  binPath (next probe: the whole dep graph compiled); (4) the final wasm link asked
  for a PATH `lld` — no repo file does that (no .cargo/config.toml exists), so it is
  the owner's cargo environment (most plausibly ~/.cargo/config.toml from the
  manual era); fixed with pkgs.lld in binPath + the devShell — honored, not
  overridden; FULL hot gate ALL GATES GREEN 8 s (179 default / 192 mcp, +1 ignored
  each) — nix/docs only, the counts unchanged.
- **Owner-checks:** V43 born (on NixOS: `nix run .#web-serve` serves the web dev server;
  `nix run .#web-build` / `.#web-build-release` write ./dist; plain `nix run` still
  starts the native app; the FIRST web run downloads trunk's tools — a one-time delay;
  its probes caught the four defects above — the re-probe is the real pass; the update
  notice advertised trunk 0.22.2 — the SPEC §8 pin stands).
  Open: V43, V42, V41, V30 (parked), V8 (parked); debt F17 (the format-set decision).
- **Commit title:** `Flake: the trunk lanes as nix apps (pinned trunk 0.22.1 built from the crates.io source; nix run .#web-serve / web-build / web-build-release; nix run keeps the native app)`

### 2026-11-19 — `Fix:` the bytecode-cache leak into the delivery artifacts — owner request

- **What:** the owner re-caught `scripts/__pycache__/mcp_smoke.cpython-312.pyc` inside the
  delivered russet.zip — the SECOND time (2026-11-18 was the first, and that round's
  snapshot row CLAIMS ".gitignore keeps `__pycache__`/`*.pyc` out of the artifacts" while
  HEAD's .gitignore carried only /target /dist /result — the entries never landed in the
  owner's tree, deliver.sh's comment drifted from reality, and the leak reopened on the
  first new import). Fixed at all three layers: (1) `.gitignore` NOW really carries
  `__pycache__/` + `*.pyc` — deliver.sh's stage mirrors the ignore rules, so this alone
  cleans both artifacts; (2) `scripts/visual_driver.py` sets `sys.dont_write_bytecode = True`
  before `from mcp_smoke import Russet` — the owner's own driver runs stop writing the cache
  into the worktree (the source of every stray pyc); (3) `scripts/deliver.sh` gains TWO hard
  guards — the staged tree (find for `__pycache__`/`*.pyc`) and the patch (a
  `^diff --git a/…(__pycache__|\.pyc)` header grep, immune to source-comment mentions) — any
  bytecode cache FAILS the delivery with EXIT=1. The workspace probe that re-triggered the
  leak this round got the same `dont_write_bytecode` line.
- **Files:** `.gitignore`, `scripts/deliver.sh`, `scripts/visual_driver.py`, PROGRESS
  (snapshot + entry + stamp).
- **Verified:** the guard tested BOTH ways — a stray pyc with the ignore entries
  temporarily removed → `deliver.sh: Python bytecode cache in the stage` EXIT=1; the
  entries restored → the delivery runs clean and the guard stays silent; `unzip -l` and a
  patch grep = ZERO pycache entries in the final artifacts; FULL hot gate ALL GATES GREEN
  8 s (179 default / 192 mcp, +1 ignored each) — no Rust touched, the counts unchanged.
- **Owner-checks:** none born. Open: V42, V41, V30 (parked), V8 (parked); debt F17 (the
  format-set decision).
- **Commit title:** `Delivery hygiene: close the pyc leak for good (.gitignore entries finally land; the driver stops writing bytecode; deliver.sh hard-fails on any cache)`

### 2026-11-19 — `Feat:` the "Save Image" dialog — Save and Save As converge — owner request

- **What:** BOTH File ▸ Save (Ctrl+S) and File ▸ Save As (Ctrl+Shift+S) now open ONE in-app
  "Save Image" dialog (owner request 2026-11-19: the png/jpg settings + the file name in the
  window, and THE FORMAT CHOICE must live there) — the OS save dialog is gone, Save no longer
  writes silently to the current path. Contents: the file name field (prefilled from the
  display name minus its image extension), the PNG image / JPEG image radio (prefilled from
  the current path's extension, else the display name's, else PNG), a JPEG Quality slider
  1..=100 (default 90 — the old hardcoded value; kept across opens; JPEG only), the live
  "Saving as: name.ext" preview, and — NATIVE only — a Folder row (prefilled from the
  document's own folder; Browse… = the native folder picker; hidden on web — the browser owns
  the download location). With no folder known the Save click opens the picker and a
  cancelled pick KEEPS the dialog open (observed live in the sandbox probe). Name rules
  (`save_dialog.rs::compose_file_name`): separators + the Windows-forbidden characters
  stripped, a typed extension matching the format survives (canonicalized .jpeg → .jpg), a
  conflicting image extension is replaced, a non-image one stays, empty → "Untitled".
  Success: `dirty = false`, `display_name` = the saved name, (native) `current_path` updated;
  an error is the Error popup and the dialog STAYS OPEN. file_io.rs: pub `SaveFormat`
  (+extension/label/from_extension), `encode_jpeg_with_quality` (clamped 1..=100),
  `pick_save_folder`, the dialog save `save_image_as(pixmap, dir, name, format, quality)`;
  the MCP `export_png` keeps `save_image_to` (extension decides — now feature-mcp-gated, its
  only consumer). NEW debt F17 (owner ask): consider other file formats for open and save.
- **Files:** NEW `src/app/save_dialog.rs` + `save_dialog/tests.rs` (6 tests);
  `src/file_io.rs` (+3 tests), `src/app.rs` (fields + frame hook + module map),
  `src/app/document.rs` (the save glue: `prefill_save_from_path` + `commit_save_dialog`),
  `src/app/menu.rs` / `input.rs` (no-arg call sites), SPEC §3.7/§3.10, AGENTS.md (module
  map), DEBTS-functional.md (F17 born), DEBTS-verification.md (V42 born), PROGRESS
  (snapshot + entry + stamp + compaction), TIMING (2 cold rows).
- **Verified:** FULL hot gate ALL GATES GREEN 14 s — fmt clean, rules HARD green, clippy
  `-D warnings` green (default + mcp), `cargo test --profile gates` 179 default / 192 mcp
  green (+1 ignored each; +9 tests); `cargo check --target wasm32-unknown-unknown` green
  (file_io.rs is web-facing); GUI probes under Xvfb: the dialog opens from BOTH menu items,
  radio/quality/preview behave live, the cancel-keeps-open path observed, the write core
  proven through the gates+mcp binary (MCP export_png → PNG + JPEG files PIL-decoded),
  visual driver ALL SCENARIOS GREEN.
- **Owner-checks:** V42 born (the Windows save pass: the dialog on Ctrl+S / Ctrl+Shift+S,
  the radio + quality, Browse… = the native folder dialog, both formats saved). Open: V42,
  V41, V30 (parked), V8 (parked); NEW debt F17 (which other formats).
- **Commit title:** `Save Image dialog: Save and Save As converge on the in-app window (PNG/JPEG radio, quality, folder row); F17 debt: consider more file formats`

### 2026-11-19 — `Fix:` the Tools header strip fits the window — variant A2 — owner request

- **What:** the owner picked "variant A2" among the measured header-width options: the title
  strip's HORIZONTAL padding is zeroed — `tools_window_builder` feeds `Window::title_frame`
  with egui's default window frame whose `inner_margin.left/right` are 0
  (`app/windows.rs::tools_title_frame`) — so the both-buttons strip paints EXACTLY the
  window's width instead of ~11 pt past it and the ✕ no longer lands half outside. BOTH
  buttons kept (the ask); the VERTICAL padding stays, so the strip's height, fill and rounded
  corners are unchanged (variant A, `Margin::ZERO`, additionally shrank the strip vertically
  and shifted the first-open position — NOT picked). Also closed V38 + V36 in chat and carried
  the probe fix below.
- **Files:** `src/app/windows.rs` (tools_title_frame + the builder + the `TOOL_GRID_GAP`
  const extracted), `windows/tests.rs` (+1 regression test: the strip's `__title_click`
  drag strip spans collapse-icon-right .. close-icon-left, so the ▼/✕ atoms' outer edges
  `(click ± (heading_h + icon_width)/2)` must stay within the window — verified to FAIL
  pre-fix), `scripts/gui_collapse_check.sh` (locate_strip_icon now takes the first ≥10-row
  non-canvas run at x=8 — the idle X11 crosshair cursor's ~6-row crossing fooled it into
  clicking the cursor's own position; probe bug, not an app bug), `SPEC.md` §3.2,
  `AGENTS.md` (quirk extended: the chosen fix + the test's atom math),
  `DEBTS-verification.md` (V38 + V36 verified, V39 born), PROGRESS (compaction: the
  icons-v3 + language-rule entries → archive; snapshot + entry + stamp), TIMING (2
  build rows).
- **Verified:** FULL hot gate ALL GATES GREEN 14 s (163 default / 176 mcp, +1 ignored
  each); the pre-fix regression check (red with the title_frame line removed, green with
  it); Xvfb strip probe: window 9..82 / strip 9..82 flush, ▼ 14..23 and ✕ 67..77 fully
  inside (`download/tools_header_A2_fixed.png`); visual driver ALL SCENARIOS GREEN;
  gui_collapse_check EXIT=0 (expanded→collapsed→re-expanded).
- **Owner-checks:** V39 born (the header pass on Windows). Open: V39, V30 (parked),
  V8 (parked).
- **Commit title:** `Tools window: the title strip fits the window (zeroed strip side padding, variant A2)`

### 2026-11-19 — `Feat:` the hex field eats pasted junk + the windows.rs palette split — owner request

- **What:** two asks, one round. (1) LENIENT HEX (V41): `launch.rs::parse_hex_components`
  strips EVERY non-hex-digit character (an optional `0x`/`0X` prefix first — the owner: "keep
  only what means color") and reads the DIGIT COUNT: 3 `RGB` (doubled), 4 `RGBA` (doubled),
  5 `RGBAA` (shorthand RGB + a FULL alpha byte), 6 `RRGGBB`, 7 `RRGGBBA` (full RGB + a DOUBLED
  alpha digit), 8 `RRGGBBAA`; <3 or >8 digits is invalid. The 5-vs-7 RGB-count asymmetry is
  the owner's deliberate design (SPEC §3.3). A live-typed longer entry passes THROUGH
  alpha-carrying prefixes (`FF7F0` inside `FF7F00`) — a NEW per-well SEED alpha (snapshotted
  with the text on popup open / outside changes) holds the short forms' fallback at the
  session-start alpha, so a prefix cannot leak its alpha (+1 regression test;
  `hex_edited_color(fallback_alpha, text)` carries the seed). The launch flags inherit the
  same leniency (one primitive, no drift; a missing alpha stays opaque; the old "12345 →
  invalid" garbage case became a valid `RGBAA` form). (2) THE SPLIT (owner-approved):
  `app/windows.rs` was 571, over the 500 guard — the palette half (the window, the wells with
  the picker popup, the hex helpers) moved VERBATIM to the child `windows/palette_window.rs`;
  the color-well tests moved with the code to `palette_window/tests.rs` (Tests rule 2 — the
  parent cannot re-import items nothing uses). Same shape as the `tool_icons`/`draw` split.
- **Files:** `src/app/launch.rs` (+ tests: +1, the garbage set re-based), `src/app/windows.rs`
  (571 → 351; `pub(super)` → `pub(in crate::app)` — the only non-verbatim line), NEW
  `windows/palette_window.rs` (287) + `palette_window/tests.rs` (6 tests), `windows/tests.rs`
  (color_well → the child), `src/app.rs` (module map), `SPEC.md` (§3.3 + §3.12; the §3.3
  "§5.1" mis-link fixed — no such section), `AGENTS.md` (module map + hex quirk),
  `DEBTS-verification.md` (V40 verified, V41 born), PROGRESS (snapshot + entry + stamp +
  compaction). TIMING: no rows — every command ran under a minute.
- **Verified:** FULL hot gate ALL GATES GREEN 9 s — 170 default / 183 mcp green (+1 ignored
  each; +2 tests, the moved 5 rewritten in place); the visual driver ALL SCENARIOS GREEN under
  Xvfb through the gates binary. No wasm lane: not a web-facing change (the session rule).
- **Owner-checks:** V41 born (the lenient hex pass on Windows). V40 verified in chat. Open:
  V41, V30 (parked), V8 (parked).
- **Commit title:** `Palette hex field: junk-tolerant parsing + the digit-count forms (seed alpha); Split app/windows.rs: the Palette window to the child palette_window.rs (pure code motion)`

### 2026-11-19 — `Feat:` the color wells edit alpha + a hex field under the picker — owner request

- **What:** the owner asked for alpha in the custom-color picker and, bonus, a hex field
  ("hex is needed too often"). `windows.rs::color_swell_button`: `Alpha::Opaque` →
  `Alpha::OnlyBlend` — egui's alpha slider + the A DragValue appear, and egui stops forcing
  the stored alpha to 1.0 (which silently erased an Eyedropper-picked translucent pixel on
  the first popup open); the pipeline composites alpha end-to-end already. NEW: a "Hex" row
  under the picker — displays `#RRGGBBAA`, parses the launch-flag syntax (`#RGB` doubled,
  `#RRGGBB`, `#RRGGBBAA`, `#`/spaces optional): 8 digits SET the alpha, a short form KEEPS
  the well's current alpha; the raw text lives in egui's per-well `IdTypeMap` (a frame-rebuilt
  string would fight the caret), re-seeded on popup open / outside changes, canonicalized on
  blur; invalid text applies nothing. One shared primitive `launch.rs::parse_hex_components`
  (the old `parse_color` core extracted) feeds BOTH the flags and the field — the syntax
  cannot drift; launch behavior unchanged (a missing alpha stays opaque). egui's premultiplied
  `Color32` storage can nudge a translucent channel ±1 — an app-wide property, now noted in
  the tests + the AGENTS quirk.
- **Files:** `src/app/windows.rs` (the popup + `hex_edited_color`/`format_color_hex`; 571
  lines — OVER the 500 guard: a palette-window split PROPOSED at task end, owner-gated),
  `src/app/launch.rs` (the extraction + docstring), NEW `src/app/windows/tests/{common,
  settings_panel,tools_strip,color_well}.rs` (the suite split by topic, Tests rule 7 — the
  old tests.rs sat at 292 lines) + 5 color-well tests, `SPEC.md` §3.3, `AGENTS.md` (+1 quirk:
  egui 0.37 has NO hex entry in the picker anywhere; the split's test path fixed),
  `DEBTS-verification.md` (V40 born), PROGRESS (snapshot + entry + stamp + compaction),
  TIMING (2 rows).
- **Verified:** FULL hot gate ALL GATES GREEN 8 s — 168 default / 181 mcp green (+1 ignored
  each; +5 color-well tests, the moved ones byte-identical); the visual driver ALL SCENARIOS
  GREEN (15 checks) under Xvfb through the gates binary. No wasm lane: not a web-facing
  change (the session rule).
- **Owner-checks:** V40 born (the palette alpha + hex pass on Windows). Open: V40, V30
  (parked), V8 (parked).
- **Commit title:** `Palette: the color picker edits alpha (OnlyBlend) + a #RRGGBBAA hex field under it`

### 2026-11-19 — `Refactor:` tool_icons.rs split — the icon drawings to the child draw module — owner-approved

- **What:** the file-guard debt paid for `app/tool_icons.rs` (673 lines after the 2026-11-18
  icon rounds; proposed twice, and the owner approved it at the V39 check: "do the split of
  app/tool_icons.rs"). PURE code motion, zero behavior change: the SEVEN ICON DRAWINGS — the
  per-tool `draw_*` fns with their fixed color specs, `TOOL_ANGLE`, `PIPETTE_TIP` and the
  `rasterize_tool_icon` dispatcher — moved VERBATIM to the child module `app/tool_icons/draw.rs`
  (400 lines), which imports the parent's shared primitives (`fill`/`stroke`/`arc_pts`/
  `quad_pts`/`icon_transform`/`OUTLINE_W`); the parent (308 lines) keeps the atlas/cursor
  pipeline and the shared primitives and imports the dispatcher (`use self::draw::{…}`) — every
  `tool_icons::` path stays (app.rs/windows.rs untouched) and the tests' `super::` imports are
  unchanged byte-for-byte (the parent's private bindings resolve them). Same shape as the
  `tree_window`/`paint` child. No owner check born (the panels-split precedent: pure code
  motion is proven by the unchanged suite + the gates).
- **Files:** `src/app/tool_icons.rs` (673 → 308), NEW `src/app/tool_icons/draw.rs` (400),
  `src/app.rs` (the module map's `tool_icons` entry added, with the child mention),
  `AGENTS.md` (the module-list entry updated), `DEBTS-verification.md` (V39 verified + moved
  to Resolved; two resolved-entry owner quotes translated to English per the language
  whitelist), PROGRESS (snapshot + entry + stamp + the icons-v4 entry → archive).
- **Verified:** FULL hot gate ALL GATES GREEN 14 s — rules HARD green (the tool_icons
  OVER-GUARD note retired; only the owner-deferred history_tree.rs 569 remains), fmt clean,
  clippy `-D warnings` green (default + mcp), `cargo test --profile gates` 163 default /
  176 mcp green (+1 ignored each) — the counts UNCHANGED from the pre-split tree, the
  pure-code-motion proof. No wasm lane: not a web-facing change (the session rule).
- **Owner-checks:** none born. Open: V30 (parked), V8 (parked).
- **Commit title:** `Split app/tool_icons.rs: the icon drawings move to the child tool_icons/draw.rs (pure code motion)`


### 2026-11-19 — `Fix:` the settings panel hides while the Tools window is collapsed — owner request

- **What:** two asks. (1) IMPLEMENTED: when the Tools window is collapsed to its title bar
  (the strip's ▼ button or a double-click), the magnetized settings panel now hides with it
  and returns the frame the window is expanded again — the guard is the pure
  `app/windows.rs::settings_panel_shown(tools_body_shown, tool)` fed with `Window::show`'s
  `response.inner.is_some()` (egui reports `inner: None` exactly while the collapsing body is
  closed; the collapse state is stored every frame under `area_id.with("collapsing")`), so the
  ✕ and View ▸ Tools are unaffected. (2) PROPOSED, not implemented: the header-width options
  (the strip paints 85.4 pt wide vs the 76-pt window — the ✕ lands half outside; root cause:
  `title_ui`'s zero-width advance in auto-sized windows — AGENTS quirks) — the owner picks.
- **Files:** `src/app/windows.rs` (the guard + the builder extracted as `tools_window_builder`),
  `windows/tests.rs` (+1 collapse regression test: the pure decision both ways + the egui
  semantic pinned on the real builder, expanded vs seeded-collapsed), `scripts/gui_collapse_check.sh`
  (NEW click probe: PIL-locates the strip icons, asserts panel present→absent→present),
  `SPEC.md` §3.2, `AGENTS.md` (+2 quirks: the title-strip overflow mechanics + collapse
  semantics incl. the pivot re-anchor on size change), `DEBTS-verification.md` (V38 born),
  PROGRESS (compaction: the icons-v2 entry → archive; snapshot + entry + stamp), TIMING
  (cold warm-up row; the table trimmed to 5).
- **Verified:** FULL hot gate ALL GATES GREEN 9 s (162 default / 175 mcp, +1 ignored each);
  `gui_collapse_check.sh` EXIT=0 under Xvfb (clicks at PIL-located positions); the bare
  `cargo test --features mcp` STDIN trap fired once (hang, no damage — verify.sh's
  `exec </dev/null` shield is mandatory for that lane).
- **Owner-checks:** V38 born (the collapse pass on Windows). Open: V38, V36 (v5 re-check
  pending), V30 (parked), V8 (parked).
- **Commit title:** `Tools window: hide the magnetized settings panel while collapsed`


### 2026-11-18 — `Fix:` Tools window v5: the bar is back, only the label hidden — owner pass

- **What:** the owner corrected the v4 window change: the whole bar had vanished while only
  the title TEXT had to go. Fix: the title is an EMPTY STRING — `title_ui` builds the bar
  (button atoms + drag strip) regardless of the text (`window.rs`), so the bar renders
  unchanged minus the label; the Id stays EXPLICIT (`tools_window_id()` — egui derives it
  from the title, an empty one included; `Window::id` doc: "Required if the title changes,
  or is shared with another window"); the ✕ is back via the restored `.open` plumbing
  (plus View ▸ Tools). AGENTS quirk rewritten (the empty-title recipe; the
  `title_bar(false)` semantics kept as general knowledge); SPEC §3.2 updated. Also carried
  from the interrupted round: `__pycache__/` + `*.pyc` into .gitignore (the owner deletes
  the stray mcp_smoke.pyc by hand for now, but the next artifact must not re-add it; the
  cache leaks from visual_driver.py's `from mcp_smoke import Russet`).
- **Files:** `src/app/windows.rs` (empty title, open plumbing), `SPEC.md` (§3.2),
  `AGENTS.md` (quirk v5), `.gitignore`, `DEBTS-verification.md` (V36 → v5), `PROGRESS.md`
  (compaction: the Tooling entry → archive; snapshot + entry + stamp).
- **Verified:** FULL hot gate ALL GATES GREEN 15 s (161 default / 174 mcp); headless visual
  driver ALL SCENARIOS GREEN; gui_magnet_check EXIT=0 (the geometry re-measured with the
  bar back); the fresh zip carries ZERO `__pycache__` entries (grep -c = 0).
- **Owner-checks:** V36 → "v3 approved; v4 bar over-removed, v5 label-only delivered —
  re-check pending". Open: V36, V30 (parked), V8 (parked).
- **Commit title:** `Tools window: keep the title bar, hide only the label (empty title + explicit id)`


### 2026-11-18 — `Fix:` icons v4 (eraser rim, dimmed buttons, fixed ink) + title-bar-less Tools — owner pass

- **What:** the owner APPROVED the v3 pass ("much better now") and ordered four
  leftovers: (1) the ERASER's outline joined the set's style — dark plum (92,52,66)
  instead of the light pink that blended with the faces; (2) the tool buttons' REST/HOVER
  fills dimmed A STEP (−14/channel: gray 230 → 216 rest, 220 → 206 hover — the full
  light-theme button contrasted hard against BOTH themes' window backgrounds; the
  selection fill keeps the bright blue); (3) the MONO icons' ink FIXED — `TOOL_INK`
  gray 64 (the light theme's text gray 80, a bit darker), no white/black flip on theme
  switch → the icons are FULLY theme-independent → the atlas key dropped to just
  `pixels_per_point` (the theme re-raster died with its reason; the atlas test reworked:
  a theme switch uploads only egui's theme-dependent font atlas, never our 7 — AGENTS
  quirk); (4) the Tools window has NO TITLE BAR (`title_bar(false)` — the header was
  wider than the tiny window): egui derives the Id from the title even with the bar
  hidden (the explicit `tools_window_id()` keeps the identity — AGENTS quirk),
  `WindowDrag::TitleBar` falls back to Anywhere (still draggable), the ✕ is gone →
  View ▸ Tools closes.
- **Files:** `src/app/tool_icons.rs` (TOOL_INK, eraser rims, key/ensure), 
  `tool_icons/tests.rs` (atlas test reworked, mono-ink test, eraser-rim asserts),
  `src/app/windows.rs` (dim + title_bar(false)), `SPEC.md` (§3.2), `AGENTS.md` (+2
  quirks), `DEBTS-verification.md` (V37 verified; V36 → v4), `PROGRESS.md` (compaction:
  the icon-redraw entry → PROGRESS-archive.md; snapshot + entry + stamp).
- **Verified:** the eraser iterated on the dump contact sheet (reads as the set);
  FULL hot gate below (161 default / 174 mcp); headless visual driver ALL SCENARIOS
  GREEN (regression).
- **Owner-checks:** V37 verified (owner approved the look). V36 → "v3 approved; v4
  polish delivered — re-check pending". Open: V36, V30 (parked), V8 (parked).
- **Commit title:** `Icons v4: eraser rim in the set, dimmed buttons, fixed mono ink (theme-independent atlas), title-bar-less Tools`

### 2026-11-18 — `Fix:` icons v3 (light-theme buttons, dark rim, cylinder glass) + Theme-button v2 — owner pass

- **What:** the owner CHECKED V36 + V37 (chat) with refinements: (1) ICONS v3 — the v2
  theme-aware light rim REVERTED to the ONE dark rim in both themes, and the tool buttons
  carry the LIGHT-theme background in the dark theme instead (`windows.rs::tool_button`
  picks resting/hover/selected fills from `egui::Visuals::light()` — one drawing reads
  well everywhere, the owner's stated goal); the pipette's glass is a full CYLINDER with
  a cone ONLY at the tip and the collar ring got wider (still "a bit like a needle"
  before); (2) THEME-BUTTON v2 — the button reads just "Theme" (no ": Dark" suffix — the
  picked theme is visible by opening it), the System radio is plainly "System" (no
  "(follow the OS)"), and the button sits BETWEEN View and Help — Help ALWAYS last;
  the now-unused `theme_label()` is gone. SPEC §3.1/§3.2 updated; DEBTS V36/V37 carry
  the refined asks (first pass done, re-check pending).
- **Files:** `src/app/tool_icons.rs` (rim revert + pipette cylinder/wider collar),
  `tool_icons/tests.rs` (the rim test now asserts the DARK rim with BOTH raster colors
  + no light rim), `src/app/windows.rs` (light-theme button fills), `src/app/menu.rs`
  (Theme before Help, plain labels), `src/app.rs` (`theme_label` removed), `SPEC.md`
  (§3.1, §3.2), `DEBTS-verification.md` (V36/V37 updated), PROGRESS (snapshot + entry
  + stamp).
- **Verified:** the pipette was iterated on a dump contact sheet (cylinder + wider
  collar read clean at 24 px on BOTH the dark and light rows); the rim test covers the
  revert (dark rim with WHITE and BLACK raster); FULL hot gate below; visual driver
  ALL SCENARIOS GREEN (regression).
- **Owner-checks:** V36 + V37 updated to "refinements delivered; re-check pending".
  Open: V37, V36, V30 (parked), V8 (parked).
- **Commit title:** `Icons v3: light-theme button background + one dark rim, cylinder glass, wider collar; Theme button before Help`
### 2026-11-18 — `Docs:` the language rule reworded — an English whitelist, not a script blacklist — owner request

- **What:** the owner asked to reword the stamp's language rule: "Zero Cyrillic repo-wide" read as
  hostile toward people whose writing systems use Cyrillic. The rule is now a WHITELIST: English is
  the only language written in the repo (comments, docs, commit titles) — nothing is "banned",
  English is simply what is used. One line in the stamp; no other rule text referenced the old
  wording (grep: PROGRESS.md only; AGENTS.md's separate "user-facing strings are hardcoded English"
  product rule is untouched).
- **Files:** `PROGRESS.md` (stamp line; compaction: the icon-dump entry → archive; snapshot + this
  entry + quote).
- **Verified:** no src/ change — the hot gate below re-run for the ritual (161 default / 174 mcp);
  the delivery rebuilt (byte-compares MATCH), the zip carries the new stamp.
- **Owner-checks:** open: V36, V30 (parked), V8 (parked).
- **Commit title:** `Reword the language rule as an English-only whitelist (stamp)`

### 2026-11-18 — `Tooling:` verify.sh hardened — stdin shield, stage timers, cold-lane hint — owner request

- **What:** the owner (2026-11-18: "make verify.sh good — you work with this file") ordered the
  done-gate reworked. Three changes, NO lane/semantics change (the rules → fmt → clippy → test →
  mcp-clippy → mcp-test chain is identical): (1) `exec </dev/null` closes stdin for the WHOLE run —
  SANDBOX.md trap 10 (mcp test binaries' stdin reader hangs the cargo ↔ test-binary teardown on a
  recycled sandbox's open pipe/pty even after green tests) is fixed AT THE SOURCE; the
  `verify.sh < /dev/null` habit is dead (a BARE `cargo test --features mcp` outside the gate still
  needs the manual pipe). (2) Every stage prints its own seconds and the total — TIMING.md rows are
  copied from the output now, not re-measured. (3) A cold-lane hint prints when `target/gates` is
  absent. The mcp pair stays UNCONDITIONAL on purpose: the whole hot gate is ~15 s, zip-delivered
  sandboxes usually have no git, and the done-gate must never depend on change-detection guesses.
- **Files:** `scripts/verify.sh`, `SANDBOX.md` (trap 10 rewritten: fixed at the source),
  `TIMING.md` (cold row), `PROGRESS.md` (compaction: the F14 + quotes rounds moved to
  PROGRESS-archive.md; snapshot row + this entry + stamp).
- **Verified:** the NEW script's first live run = the FULL gate on a fully COLD lane, end to end:
  rules 0 s, fmt 0 s, clippy 84 s, test 156 green (98 s), mcp clippy 3 s, mcp test 168 green
  (6 s — the stdin reader EOF'd instantly, no hang: first live proof of the shield), ALL GATES
  GREEN 191 s total. This also gate-verifies the 2026-11-18 dev-profile change end to end (the
  morning round had skipped the full gate as a config-only change). The PROGRESS compaction and
  this entry are md-only edits AFTER the gate run — rules.sh re-run at delivery covers them.
- **Owner-checks:** none born. Open: V34 (the unoptimized-dev pass), V33 (About), V30 (parked), V8 (parked).
- **Commit title:** `Harden verify.sh: exec </dev/null stdin shield, per-stage timers, cold-lane hint`

### 2026-11-18 — `Build:` dev profile fully unoptimized (opt-level 0, no debuginfo, no dep overrides) — owner request

- **What:** the owner (2026-11-18) retired the PARTIAL dev optimization: development now happens
  entirely inside the agent sandbox, so `[profile.dev]` exists only to compile fast and to run the
  app for visual checks — UI lag is accepted (owner: "it's dev — it's fine if it lags"; he judges
  the build-speed-vs-checking trade-off himself → V34). `[profile.dev]` is now `opt-level = 0` +
  `debug = false`, and the `[profile.dev.package."*"] opt-level = 2` dependency override is GONE —
  the crate AND every dependency compile unoptimized. The former policy ("dependencies optimized
  ONCE and taken from cache — the UI stays responsive") dated from the owner's-machine era and made
  the one-time optimized dep compile the dominant cold cost on 2-core sandboxes. `[profile.gates]`
  is functionally unchanged — its explicit opt-level/debug/incremental overrides simply mirror dev's
  new defaults now. The flake's `russet-dev` ALREADY built in the unoptimized `gates` lane (owner
  request 2026-11-16) — nothing to remove there. CI's native job keeps the (now unoptimized) dev
  profile untouched and gets faster automatically.
- **Files:** `Cargo.toml`, `SPEC.md` (§1 profile block + the "About build speed" note), `AGENTS.md`
  (Repo facts toolchain bullet; done-gate + CI bullets wording), `TIMING.md` (first cold row under
  the new policy), `DEBTS-verification.md` (V34 born), `PROGRESS.md` (snapshot row + entry + stamp).
- **Verified:** config-only round, no src/ change — `scripts/rules.sh` HARD-green, `cargo fmt
  --check` clean, `cargo check` green on the NEW dev profile (fresh sandbox, cold, time'd exactly:
  1m31s vs 3m51s the same morning under the old optimized deps — TIMING.md). The gates test lane is
  untouched by construction (every changed dev key is explicitly overridden in `[profile.gates]`),
  so clippy/test results are unaffected; the full verify.sh was not re-run for this round.
- **Owner-checks:** V34 born (the unoptimized-dev visual pass on Windows + the build-speed judgment).
- **Commit title:** `Make the dev lane fully unoptimized (opt-level 0, no debuginfo, no dep overrides); sync SPEC §1 and AGENTS.md`

### 2026-11-18 — `Feat:` About window names Rust + links the GitHub repo — owner request

- **What:** the "About Russet" window gained (owner request 2026-11-18): (1) the language — the
  description line now reads "A tiny bitmap paint program written in Rust with egui/eframe."
  (was "built with egui/eframe."); (2) a GitHub repository hyperlink "GitHub: George-Noise/russet"
  → `https://github.com/George-Noise/russet`, via `ui.hyperlink_to` — opens the system browser on
  native (eframe's `links` feature, already enabled) and `window.open` on web; no new dependency.
  The window's CONTENT moved into the free `about_window_content` (no `App` state) so the new
  headless-egui content tests render the REAL body; placement, Close button and the dialog
  plumbing untouched. New egui quirk recorded in AGENTS.md: a window's first `run_pass` paints
  only `Shape::Noop` — content shapes exist from pass 2 on.
- **Files:** `src/app/dialogs.rs` (ABOUT_* constants + `about_window_content` + `about_dialog`),
  `src/app/dialogs/tests.rs` (+2 content tests), `SPEC.md` (§3.1 Help bullet + §7 checklist item
  20), `AGENTS.md` (1 quirk), `DEBTS-verification.md` (V33 born), `TIMING.md` (2 rows),
  `PROGRESS.md` (snapshot row + this entry).
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN — 145 default / 157 mcp (fmt, clippy
  `-D warnings`, rules.sh HARD-green; the history_tree.rs OVER GUARD is the owner-deferred item);
  `cargo check --target wasm32-unknown-unknown` green; headless `visual_driver.py` 3/3 scenarios
  green (15 checks) after the change; scripted real-binary About pass 4/4 under Xvfb (Help menu →
  About opens → the hyperlink renders in link color → Close hides it; evidence frame for the
  owner in the chat download dir).
- **Owner-checks:** V33 born (the About-window pass on Windows / browser) — verified 2026-11-18
  via chat (owner checked on NixOS and Windows).
- **Commit title:** `About window: "written in Rust" line + GitHub repo hyperlink`

### 2026-11-18 — `Feat:` tool icon buttons (cached tiny-skia atlas) + two-column Tools grid — owner request

- **What:** the owner (2026-11-18) ordered the Tools window onto ICON buttons: 1.5rem (24 pt)
  icons, some COLORED, colored/monochrome through the SAME draw path ("no duplicated code"),
  a name+key hover tooltip per button, and a two-column INTERIM grid ("a better idea later" —
  debt F15). New child module `app/tool_icons.rs` (+ `tests.rs`): every icon is a tiny-skia
  vector drawing rasterized ONCE per (pixels_per_point, theme) change into an egui texture
  (`Context::load_texture_cached`) — a button's per-frame cost is one textured quad. Colored:
  Pencil (classic yellow body, wood cone, black graphite, metal ferrule, eraser end), Brush
  (varnished-wood handle + metal ferrule + bristles), Eraser (classic pink slab), Eyedropper
  (a pipette); monochrome (the theme text color): Line, Shape, Text. The pipette doubles as
  the Eyedropper's canvas cursor via `Context::set_cursor_image` (`CustomCursorImage`, straight
  RGBA, hotspot at the pipette tip; web falls back to `Crosshair`) — egui 0.37's custom-cursor
  path verified against the crate sources. `App` owns `tool_icons: Option<Atlas>`;
  `App::ui` calls `tool_icons::ensure` before the canvas draws. The uncommitted F14 docs round
  (recorded earlier today) rides in the SAME commit per the owner's one-commit request.
- **Files:** `src/app/tool_icons.rs` + `src/app/tool_icons/tests.rs` (new), `src/app/windows.rs`
  (icon buttons + `TOOL_COLUMNS` 2), `src/app.rs` (module + atlas field + ensure + cursor),
  `SPEC.md` §3.2, `AGENTS.md` (module map), `DEBTS-functional.md` (F15), `PROGRESS.md`
  (snapshot row + this entry + stamp).
- **Verified:** FULL gate re-run after the final fix: fmt clean, rules.sh HARD-green, clippy
  `-D warnings` green (default + mcp), `cargo test --profile gates` 156 default / 168 mcp green
  (+11 new icon tests), `cargo check --target wasm32-unknown-unknown` green; headless visual
  driver (Xvfb + MCP, the SANDBOX.md recipe): ALL SCENARIOS GREEN + `--shots` screenshots —
  the FIRST driver run caught a real bug: dropping the `load_texture_cached` handle freed the
  texture the SAME frame (retain-count rule) and the buttons rendered EMPTY; fixed by keeping
  the handles in `Atlas` — both new quirks (dead texture, custom OS cursors) recorded in
  AGENTS.md "eframe/egui 0.37 API quirks".
- **Owner-checks:** none born. Open: V33 (the About pass), V30 (parked), V8 (parked).
- **Commit title:** `Record debts F14/F15; tool icon buttons via a cached tiny-skia atlas + two-column Tools grid`

### 2026-11-18 — `Docs:` debt F14 born — in-house window solution, owner-gated (later)

- **What:** the owner (owner: "record it in the debts — replace egui::Window with our own
  solution, we'll do it later") ordered the window-solution replacement recorded as a debt.
  F14 added to DEBTS-functional.md (newest-first row): an in-house frame over `egui::Area`
  replacing all floating windows and dialogs; the entry carries the 2026-11-18 chat pros/cons
  review (the recorded `egui::Window` quirks freed vs drag/occlusion/AccessKit/placement-glue/
  test rework across ~9 call sites), the REJECTED frameless-main-window alternative and the
  owner gate. No code touched — SPEC §3.7–§3.8/§3.11 behavior unchanged. The same chat answered
  the icon-rendering question (Painter primitives + one-time rasterization into a cached
  `TextureHandle`, re-rasterized on ppp/theme change) — analysis only, no repo change.
- **Files:** `DEBTS-functional.md` (F14), `PROGRESS.md` (this entry + snapshot row + stamp).
- **Verified:** docs/comment-only round — `cargo fmt --check` clean, `cargo check` green,
  rules.sh HARD-green; no clippy/test rerun per AGENTS.md "Docs/comment-only edits:
  cargo check is enough".
- **Owner-checks:** none born. Open: V33 (the About pass), V30 (parked), V8 (parked).
- **Commit title:** `Record debts F14/F15; tool icon buttons via a cached tiny-skia atlas + two-column Tools grid`
  (superseded 2026-11-18: the owner merges the F14 docs round into the ONE icon-buttons commit —
  the newest entry's title above is the commit's canonical title)

### 2026-11-18 — `Docs:` Russian owner quotes translated to English repo-wide — owner request

- **What:** the owner asked (2026-11-18) to translate every Cyrillic text in the project to English
  without losing meaning. All verbatim owner quotes across AGENTS.md, SPEC.md, PROGRESS.md,
  PROGRESS-archive.md, TIMING.md, DEBTS-verification.md, DEBTS-functional.md, scripts/rules.sh and
  the doc comments of 9 src files are English now (the `owner: "…"` attribution style kept; the
  keyboard-layout examples dropped the Cyrillic key glyphs — "the Russian typewriter layout's
  W/A/S/D keys"). The owner-locked `app/scenarios/tests.rs`: the request IS the explicit
  permission — only its 2 header quotes changed, no scenario steps touched. Zero Cyrillic left
  repo-wide (script-checked). Also: the `roxmltree` entry in Cargo.lock was verified to come from
  `fontique` (the `system_fonts` feature's fontconfig enumeration) — NOT an SVG dependency.
- **Files:** `SPEC.md`, `AGENTS.md`, `TIMING.md`, `scripts/rules.sh`, `DEBTS-verification.md`,
  `DEBTS-functional.md`, `src/{app/{scenarios/tests,tool_log,dialogs,windows,placement,camera,
  preview/colors}.rs, app/placement/tests/resize.rs, history_tree.rs}`; PROGRESS Log compacted.
- **Verified:** docs/comment-only round — `cargo fmt --check` clean, `cargo check` green
  (3m51s cold), rules.sh HARD-green; no clippy/test rerun per AGENTS.md "Docs/comment-only
  edits: cargo check is enough".
- **Owner-checks:** none born. Open: V33 (the About pass), V30 (parked), V8 (parked).
- **Commit title:** `Translate the recorded owner quotes to English across docs and comments`

### 2026-11-17 — `Refactor:` placement/tests.rs split by topic — owner-approved — owner request

- **What:** the 500-line file guard paid for `app/placement/tests.rs` (518 lines, owner: "do the
  placement/tests.rs split"). PURE code motion, zero behavior change — the 25 test bodies moved
  byte-identical. Per "Tests" rule 7 the file becomes a DECLARATION-ONLY module (10 lines: six
  `mod` lines + a header) and the suites move to the repo's FIRST `tests/` subdirectory:
  `app/placement/tests/common.rs` (the rect/assert_close helpers), `anchors.rs` (5 tests: the
  drop-time magnet detection), `reposition.rs` (8: the anchored/free resize math), `resize.rs`
  (3: the F13-A pin lifecycle), `first_open.rs` (4: the §3.2 ratio + the first-open anchor
  regression trio), `panel.rs` (5: the tool-settings magnet). New precedent: topic files reach
  the placement items with `crate::app::placement::…` — descendant modules see the private items,
  and the flat `use super::` style would have meant an unreadable `super::super::`.
- **Also:** V32 CLOSED — the owner verified the first-open fix on his machine ("checked the windows");
  the row stays in DEBTS-verification.md as a verified anchor row. The first `tests/` split
  convention is this entry; future over-guard test files follow it.
- **Files:** `src/app/placement/tests.rs` (10), `src/app/placement/tests/{common,anchors,
  reposition,resize,first_open,panel}.rs` (15/114/168/80/104/78), `DEBTS-verification.md`,
  `PROGRESS.md`.
- **Verified:** rules.sh HARD-green — the placement/tests.rs OVER GUARD is retired (only the
  owner-deferred `history_tree.rs` remains). fmt clean, clippy `-D warnings` clean, tests 143/155
  green with the SAME counts (pure motion), wasm green. verify.sh 11 s.
- **Owner-checks:** none born (code motion; the suite itself is the check). Open: V30 (parked),
  V8 (parked).
- **Commit title:** `Split placement/tests.rs by topic per rule 7; close V32 (first-open fix verified)`

### 2026-11-17 — `Fix:` first-open window gaps drift on the first main-window resize — owner bug report — owner request

- **What:** the owner's report (fresh launch → resize the main window → the windows slid off their
  magnet boundaries; a manual re-drag re-anchored them). ROOT CAUSE: §3.11 anchors are decided only
  on drag-end, so a never-dragged window had FREE axes — and the free-axis gap-ratio formula scales
  the gaps with the free space (Layers right gap 8 pt → 8.83 on a 1200→1300 grow), while the SPEC
  promises «§3.11 keeps the dropped gap afterwards» for the first-open positions. FIX: explicit
  FIRST-OPEN anchors per window — `WindowPlacement::with_first_open_anchors` (placement.rs;
  `AxisAnchor`/`WindowAnchor` become pub(super) for the app-level init) applied in `App::new`:
  Tools x=Min/y=free (the 40/60 ratio is a free-axis placement BY DESIGN), Palette Min/Max, Tool
  Log free-x (stays centered)/Max, Layers Max/Max (the 36 pt zoom-label lift is KEPT, not scaled);
  tree_window.rs: main tree + clones Max/Min (right edge + below the menu bar). A drag-end still
  overwrites the anchor with the user's dropped gaps — the user's placement always wins.
- **Tests:** three regression tests in `placement/tests.rs` (143/155 total now): the anchored
  first-open gaps survive grow+shrink; WITHOUT anchors they drift (the bug, pinned); the Tools
  window keeps the left gap AND the vertical ratio. ALSO: the owner's commit `3be38d4` carried the
  old `panels.rs` as a DEAD ORPHAN next to its split successors (the rename-form patch was applied
  by a tool that skipped the rename deletion; the file had no `mod` declaration, so everything
  still compiled) — the orphan is deleted in this round, and `deliver.sh` now emits
  `--no-renames` patches so plain delete+add diffs apply unambiguously in any patcher. V30 parked
  by the owner (light-tasks mode); V32 born (the fix's manual pass).
- **Files:** `src/app/placement.rs` (+builder, visibility), `src/app.rs` (anchor init + import),
  `src/app/tree_window.rs` (2 sites + import), `src/app/placement/tests.rs` (+3 tests; 518 lines —
  over the 500 guard: the topic split per "Tests" rule 7 is PROPOSED, awaiting the owner's OK),
  `scripts/deliver.sh` (--no-renames), `DEBTS-verification.md`, `PROGRESS.md`.
- **Verified:** rules.sh HARD-green (OVER GUARD: the orphan panels.rs is GONE, history_tree.rs is
  the owner-deferred one, placement/tests.rs 518 — proposed split), fmt clean, clippy `-D warnings`
  clean default+mcp, tests 143/155 green, wasm check green. verify.sh 13 s.
- **Owner-checks:** V32 born (the fresh-launch resize pass, see DEBTS-verification.md). Open: V32,
  V30 (parked), V8 (parked).
- **Commit title:** `Fix first-open window gaps drifting on resize (explicit first-open anchors); drop the panels.rs orphan`


Verbatim log entries moved out of `PROGRESS.md` by the log-compaction rule
(AGENTS.md "Git & progress log": the live Log keeps the newest 3–5 entries,
older ones go here unchanged). Read this file only via grep when investigating
history — e.g. `rg -n "magnetism|min size|flake" PROGRESS-archive.md`. Test
counts inside are HISTORICAL (they grow over time); the current count is in
the `PROGRESS.md` verification stamp. Newest first, same format as the live log.

---

### 2026-11-17 — `Refactor:` panels.rs split into tool_log.rs + layers_window.rs — owner-approved — owner request

- **What:** the 500-line file guard debt paid for `app/panels.rs` (504 lines, owner: "do the
  panels.rs split, but not at the cost of agent development"). PURE code motion, zero behavior change: the file
  becomes TWO DIRECT children of `app` — `app/tool_log.rs` (102: the Tool Log window, its id fn and
  the TOOL_LOG_* consts) and `app/layers_window.rs` (430: the Layers window, LayerRequest, the row/
  arrow helpers, the layer ops and the delete dialog). The two-direct-children shape (no panels.rs
  shell, no grandchild `impl App`) was chosen over a child-module split DELIBERATELY so nothing
  changes for future agents: every `impl App` stays in `app.rs` or its direct children (the repo
  convention), every visibility stays `pub(super)`, every `use super::...` line moves over verbatim,
  the app.rs call sites (`self.history_window` / `self.layers_window` / `self.layer_delete_dialog`)
  are untouched. The `panels` name survives only in split-history notes (both new module docs,
  app.rs module map, AGENTS.md/SPEC.md pointers updated). history_tree.rs (569) is NOT split —
  owner deferral (his unfinished task lives there); AGENTS.md "File-size guard" now records the
  deferral so the split is not re-proposed. `git pull`: the owner's master carried the store-
  retirement round as `cc2734d` (commit title verbatim); the worktree was byte-identical — this
  round's base is `cc2734d`.
- **Files:** NEW `src/app/tool_log.rs`, NEW `src/app/layers_window.rs`; DELETED `src/app/panels.rs`;
  `src/app.rs` (mod decls + module map + 3 doc refs), `AGENTS.md` (pattern table, module list,
  file-size guard bullet, egui quirk pointer), `SPEC.md` (§1 module list), `TIMING.md` (new hot row +
  the done-gate note corrected to the measured ~20 s small-change cost), `PROGRESS.md`.
- **Verified:** the baseline was the byte-identical-to-origin `cc2734d` (CI-green commit; the
  pre-edit rules.sh/fmt baseline was skipped this round — nothing had touched the tree). After:
  rules.sh HARD-green
  (the only OVER GUARD left is the owner-deferred history_tree.rs), fmt clean, clippy `-D warnings`
  clean default + mcp, `cargo test --profile gates` 140 default / 152 mcp green (counts unchanged —
  the suite is byte-identical), `cargo check --target wasm32-unknown-unknown` green. verify.sh 18 s
  for a small change. Delivery byte-compared via deliver.sh.
- **Owner-checks:** none born. Open: V30 (8 scenario markers), V8 (parked).
- **Commit title:** `Split app/panels.rs into tool_log.rs + layers_window.rs (pure code motion); defer history_tree.rs split`

### 2026-11-17 — `Docs:` V26/V28/V31 verified in chat; warm-target store retired — owner request

- **What:** bookkeeping round, zero repo-behavior change. (1) `git pull`: the owner's master carried
  the deliver.sh round as `778b214` (commit title verbatim); the worktree was byte-identical — this
  round's base is `778b214`. (2) Three human checks verified via chat and closed in
  DEBTS-verification.md (verbatim owner quotes kept in the rows): V26 — `nix build .#russet-dev`
  (the flake dev build compiles in gates AND runs the tests), V28 — the Resize-dialog pass
  ("I tried the Resize dialog, it suits me for now"), V31 — the magnetized Tools+panel pass on his
  machine. Remaining open: V30 (the 8 scenario markers) + V8 (parked). (3) The warm-target STORE is
  RETIRED (owner decision: "drop the warm-target idea for now — dev builds fast enough for tests"): AGENTS.md "Session start" + "Delivery ritual" and TIMING.md now state the cold
  build is the accepted cost; `sandbox_check.sh` still reports per-lane warmth but no longer points
  at a hosted zip; the 1.2 G `russet-target.zip` deleted from the chat download dir.
- **Files:** `DEBTS-verification.md`, `AGENTS.md` (2 bullets), `TIMING.md` (header + numbers),
  `scripts/sandbox_check.sh` (verdict line), `PROGRESS.md` (this entry).
- **Verified:** docs-only round — verify.sh ALL GATES GREEN, no src/ change so no rebuild;
  rules.sh HARD-green; the three DEBTS quotes checked verbatim against the chat message.
- **Owner-checks:** none born. Open: V30, V8 (parked).
- **Commit title:** `Close V26/V28/V31 via chat; retire the warm-target store rule`

### 2026-11-17 — `Tooling:` deliver.sh, drag-probe template, flake dev-build fix — owner request

- **What:** agent-workflow round, zero app-behavior change. (1) `git pull`: the owner's master
  carried the tooling round as `e364221` (commit title verbatim); the worktree was byte-identical —
  this round's base is `e364221`. (2) NEW `scripts/deliver.sh` (owner request): the delivery ritual
  in one command — stages the worktree exactly (tracked + untracked-not-ignored via git, plain-tar
  fallback without .git), builds `russet.zip` + `russet.patch` under the FIXED names, runs BOTH
  byte-compares (patched clean base ↔ worktree ↔ unpacked zip), prints sizes + sha256; exit 1 on any
  mismatch. AGENTS.md "Delivery ritual" points every delivery at it. (3) NEW `scripts/
  gui_magnet_check.sh` in the repo (owner request "keep it if useful"): the drag-probe TEMPLATE from
  the magnet round (Xvfb + ffmpeg x11grab + xdotool drags) — copy per GUI feature whose behavior is
  only visible through window drags; AGENTS.md GUI bullet references it. (4) V26 flake fix (owner
  hit `error: attribute 'override' missing` on `nix build .#russet-dev`): recent nixpkgs builds
  buildRustPackage through `lib.extendMkDerivation`, whose results no longer carry `.override` —
  verified against nixos-unstable sources (build-rust-package/default.nix, cargo-build/check-hook.sh);
  `russet-dev` is now its OWN `buildRustPackage (commonArgs // { buildType = "gates"; checkType =
  "gates"; })` call sharing `commonArgs` with `russet`; the knobs are unchanged upstream args
  (`--profile gates` in both hooks, doCheck defaults true). Release lane untouched.
  (5) Mini-compaction: the scenario-suite entry moved verbatim to PROGRESS-archive.md (the live log
  held 4 entries; V30's pointer updated).
- **Files:** NEW `scripts/deliver.sh`, NEW `scripts/gui_magnet_check.sh`; `flake.nix` (packages
  restructure), `AGENTS.md` (delivery ritual + GUI bullet), `DEBTS-verification.md` (V30 pointer),
  `PROGRESS-archive.md` (+1 entry), `PROGRESS.md` (this entry).
- **Verified:** `bash scripts/deliver.sh origin/master /tmp/deliv_test` — both byte-compares MATCH,
  artifacts + checksums printed; flake brace/paren balance 0/0 and no `.override` remains; the
  upstream knobs re-checked in the fetched nixpkgs sources (NOT from memory); rules.sh HARD-green,
  fmt clean, clippy `-D warnings` clean default + mcp, `cargo test --profile gates` 140/152 green.
- **Owner-checks:** none born. V26: apply this patch, then `nix build .#russet-dev` and `nix run
  .#russet-dev` on the Nix machine. The <100MB cold-start question: NO — the compiled dep tree is
  the cold cost (debug/deps 2.0 G + gates/deps 1.3 G + wasm deps 96 M raw); the smallest useful
  artifact is the whole store (1.2 G zip); wasm-only (~40 M zip) warms nothing native.
- **Commit title:** `Automate the delivery ritual (scripts/deliver.sh); drag-probe template in scripts; fix russet-dev override error`

---

### 2026-11-17 — `Tooling:` sandbox probe, timing log, warm-target store, V29 closed — owner request



- **What:** agent-workflow round, zero app-behavior change. (1) `git pull`: the owner's master
  carried the applied magnet-panel patch (`3dcad27` — the previous delivery, commit title verbatim);
  the sandbox worktree was already byte-identical to it, so this round's base is `3dcad27`.
  (2) NEW `scripts/sandbox_check.sh` — the session-start environment probe (base tools, pinned
  toolchain + wasm target + rustfmt/clippy components, network reachability, per-lane `target/`
  warmth via `.fingerprint` counts, the Xvfb xkbfix fix presence) with exact fix hints; report-only,
  always exit 0. (3) NEW `TIMING.md` — the cold/hot duration log of heavy commands (two tables, 5
  newest rows each, same-edit rule), seeded with this session's numbers (hot `verify.sh` 14 s; hot
  clippy after real changes 59 s; ≈ 8–12 min cold dep build; `touch` of an unchanged file does NOT
  invalidate cargo's fingerprints — 13 s). (4) `AGENTS.md` "Commands": a Session-start bullet
  (probe first; when `target/` is cold restore the owner-hosted `russet-target.zip` from the release
  `target-store`) + the heavy-command timing duty; the baseline rule reconfirmed by the owner
  2026-11-17 (NO pre-edit test/compile runs — tests run at task end and land in the repo; the only
  exception is a toolchain/target warm-up, which is environment work, not a test baseline); the
  Delivery ritual gained the note that `russet-target.zip` is a requested-only artifact, not a
  routine one. `SANDBOX.md`: the restore + probe pointer in the Rust bullet. (5) V29 → verified
  2026-11-17 via chat (owner: "checked V29"). (6) The warm-up artifact BUILT and delivered this
  round on request: `russet-target.zip` 1.2 GiB (the 3.8 G `target/` minus the `*incremental*`
  caches; dev + gates + wasm lanes, the GUI binary included) — the owner uploads it to the release
  `target-store`.
- **Files:** NEW `TIMING.md`, NEW `scripts/sandbox_check.sh`; `AGENTS.md` (Commands: Session start
  + timing duty + baseline reconfirmation; Delivery ritual note), `SANDBOX.md` (Rust bullet: restore
  + probe), `DEBTS-verification.md` (V29 → verified), `PROGRESS.md` (this entry).
- **Verified:** `bash scripts/sandbox_check.sh` run live — every lane [yes] (705/634/99 fingerprints;
  two false negatives found and fixed on the way: the `rustfmt-.* (installed)` grep pattern and the
  triple-lane `.fingerprint` depth); `bash scripts/verify.sh` ALL GATES GREEN, time'd twice: 14 s
  (nothing changed) and 13 s (after `touch src/app.rs`); `cargo test --profile gates` 140 default /
  152 mcp green; the zip built and CRC-tested (`unzip -t`), 141 s zip time recorded in TIMING.md.
- **Owner-checks:** none born. The owner uploads `russet-target.zip` to the GitHub release
  `target-store`; when ready: V26 (Nix), V30/V31 approval in chat.
- **Commit title:** `Add sandbox_check.sh and TIMING.md; session-start probe and warm-target restore rules; V29 verified via chat`

---

### 2026-11-17 — `Feat:` magnetized tool-settings panel detached from the Tools window — owner request

- **What:** the per-tool settings (Size, Line Mode + curve hints, Shape Kind + Fill/Outline, Text hints)
  moved OUT of the Tools window into their own title-bar-less, immovable, content-hugging window glued to
  the Tools window with NO way to detach ("with no way to detach it, for now"): `Window::fixed_pos`
  re-applies the position EVERY frame (an egui 0.37 fact, pinned by a headless regression test) from the
  pure `app/placement.rs::magnet_settings_pos` + the `ToolSettingsPlacement` state (the panel's last drawn
  size). Vertically: below the Tools window at a `TOOL_SETTINGS_GAP` 0.25rem (4 pt); no room below → flips
  above. Horizontally: Tools window left of the main-window center → left edges align, right of center →
  right edges align (exact center = right); the result is clamped into the main window. The Size slider is
  SHOWN (enabled) only for Brush/Eraser/Line/Shape — the disabled-when-unapplicable slider is retired;
  Pencil/Eyedropper have no settings → the panel is not drawn at all. The Tools window is now only the
  tool list (§3.2 first-open ratio + §3.11 placement unchanged — they govern the smaller window).
- **Files:** `src/app/placement.rs` + `placement/tests.rs` (+5 magnet tests), `src/app/windows.rs` +
  NEW `src/app/windows/tests.rs` (+4: per-tool helpers + headless-egui magnet/hug regressions),
  `src/app.rs` (field), `SPEC.md` §3.2 (panel spec, stale Size bullet rewritten), `AGENTS.md` (module
  map + floating-windows fact), `DEBTS-verification.md` (V31 born), `PROGRESS.md` (+ archive: the
  resize-dialog and V27/V25 entries moved verbatim).
- **Verified:** baseline rules.sh HARD-green + fmt clean BEFORE the edit; after: rules.sh HARD-green,
  fmt clean, clippy `-D warnings` clean default + mcp, `cargo test --profile gates` 140 default / 152
  mcp green (+9), `cargo check --target wasm32-unknown-unknown` green; the headless MCP driver pass ALL
  GREEN under Xvfb (the SANDBOX.md recipe) with pixel-measured x11grab captures of the magnet behavior (gap 4 px exact, both edge alignments).
- **Owner-checks:** V31 born — the magnet pass on Windows: drag the Tools window (the panel follows
  same-frame), park it near the bottom edge (the panel flips above), move it across the screen center
  (left/right alignment switches), switch tools (panel content follows; Pencil/Eyedropper → no panel).
- **Commit title:** `Split tool settings into a magnetized panel under the Tools window (0.25rem gap, below/above flip, edge alignment)`

---

### 2026-11-17 — `Feat:` CLI launch arguments (color wells, tool, canvas size) + owner-unconfirmed scenario markers — owner request
- **What:** two requests, one round. (1) Launch arguments (native; parsed BEFORE the
  window opens — `app/launch.rs`): `--primary`/`--secondary` hex color wells (RRGGBB;
  #RGB, RRGGBBAA too), `--tool` (7 names, case-insensitive), `--canvas-size WxH` — the
  STARTUP canvas (buffers + white initial layer + the Resize-dialog prefill; the dialog
  1..=4096 clamp applies and reports; the New dialog keeps its 800×600 constants),
  `--help`/`-h` prints (text owned by main.rs) and exits windowless, `--mcp` skipped
  silently (the feature scans argv itself). NOTHING panics: invalid values and unknown
  args warn on stderr (`russet: ...`) and the default stays; ONE code path native + wasm
  (args_os is empty there). `App::new` → `new_with(cc, config)`: both entry points;
  `build(ctx, config)` takes the size, `apply_to` the rest. (2) The 8 whole-app scenarios
  are marked NOT YET CONFIRMED (owner request): a confirmation ledger in the suite's
  header + a per-scenario OWNER STATUS marker each — a comment-only edit of the locked
  file on the owner's explicit word; approvals flip the markers one by one (V30).
- **Files:** `src/app/launch.rs` + `src/app/launch/tests.rs` (new, 12 tests),
  `src/app.rs` (mod + `new_with`/`new_headless_with` + `build(ctx, config)`),
  `src/main.rs` (parse/help/warnings + the native-only USAGE text), `src/tools.rs`
  (Debug derive on Tool — for assert_eq!), `src/app/document.rs` (const doc),
  `src/app/scenarios/tests.rs` (markers, comment-only), `AGENTS.md` (module map),
  `SPEC.md` (§3.12 + the §3.6 marker sentence), `README.md` (Launch arguments),
  `DEBTS-verification.md` (V29/V30 born), `PROGRESS.md` (+ archive: the 2026-11-17
  strip-fix entry moved verbatim).
- **Verified:** baseline rules.sh HARD-green + fmt clean BEFORE the edit; after: rules.sh
  HARD-green, fmt clean, clippy `-D warnings` clean default + mcp + diagnostics,
  `cargo test --profile gates` 131 green (+12), `cargo check --target
  wasm32-unknown-unknown` green (no warnings); live smoke: `--help` prints, warnings hit
  stderr. The mcp TEST lane cold-compiled past 2×10 min in the recycled sandbox —
  interrupted (mcp clippy --all-targets green; no MCP code touched; CI runs it); with
  `< /dev/null` (SANDBOX pitfall 10) verify.sh ALL GATES GREEN (143 mcp green incl.).
  Delivery byte-compared: worktree ↔ unpacked zip ↔ patch applied on a clean clone of
  the base commit — all three match.
- **Owner-checks:** V29 born (the launch-args pass on Windows) + V30 born (approve the
  8 scenarios one by one). SOFT to relay: `panels.rs` 504 and `history_tree.rs` 569
  lines over the 500 guard (pre-existing; splits only on the owner's approval).
- **Commit title:** `Add CLI launch arguments (color wells, tool, canvas size); mark the suite scenarios owner-unconfirmed`

---

### 2026-11-17 — `Test:` the whole-app scenario suite — owner-locked, size-guard exempt — owner request

- **What:** while the owner walks the 8 manual chat scenarios by hand, ONE automated
  whole-app suite lands: `app/scenarios.rs` + its `tests.rs` (8 tests) driving a REAL
  headless `App` (no renderer, no egui passes) through the resize × history coupling:
  mid-chain undo/redo, bottom-layer canvas ownership, a fork of two resizes, node jumps
  + branch pixels, chained resizes step-by-step, bottom-layer deletion (same/different
  size), "Use layer as base" (no node) vs "Keep canvas size" (own node + the undo
  re-expand). OWNER-LOCKED (owner request 2026-11-17): edits only on the owner's
  explicit permission, the agent only APPENDS new scenarios on request; exempt from
  BOTH size guards, NO split debt (AGENTS.md "Tests" rule 7 + "Repo facts"; rules.sh
  skips the file). Dialog CLICKS stay owner-manual: the suite asserts the dialog
  trigger (the successor-size condition) and runs the exact branch bodies the buttons
  call. `App::new` refactored (pure code motion) into `build(ctx)` + a cfg(test)
  `new_headless()` — eframe's `CreationContext` is not constructible outside the crate.
  The chat walkthrough had three expectations the CODE corrected: the BR crop lands the
  dab at (100,100) (not (300,300)); reaching 800×600 in scenario 5 takes THREE undos
  (the head steps onto the dab first); scenario 3's fork hangs off the mark's node, not
  the Start root — the owner's manual pass should use the corrected steps.
- **Files:** `src/app.rs` (build refactor + mod), `src/app/scenarios.rs` (new),
  `src/app/scenarios/tests.rs` (new, owner-locked), `scripts/rules.sh`, `AGENTS.md`,
  `SPEC.md` §3.6, `PROGRESS.md`.
- **Verified:** baseline rules.sh HARD-green + fmt clean BEFORE the edit; after:
  rules.sh HARD-green, fmt clean, clippy `-D warnings` clean default + mcp,
  `cargo test --profile gates` 119 default / 131 mcp (+8 scenarios) green,
  `cargo check --target wasm32-unknown-unknown` green. Delivery byte-compared.
- **Owner-checks:** none born (V28 already tracks the manual resize walkthrough; this
  suite is its automated counterpart). SOFT notes to relay: `panels.rs` 504 and
  `history_tree.rs` 569 lines over the 500 guard (pre-existing from the resize round;
  splits only on the owner's approval).
- **Commit title:** `Add the owner-locked whole-app scenario suite (resize x history walkthrough); App::new build() refactor`

---

### 2026-11-17 — `Fix:` release `strip = true` deleted the wasm `target_features` section (the wasm-bindgen warning) — owner request

- **What:** every `trunk build --release` warned "the `target_features` custom section is
  missing, likely due to `strip = true`": symbols-stripping is `--strip-all`, which deletes
  ALL wasm custom sections — including the `target_features` list rustc embeds so wasm-bindgen
  can detect the enabled Wasm features (here: bulk-memory, reference-types, multivalue,
  sign-ext). Harmless today (nothing non-default is enabled), but bindgen silently mis-glues
  the day simd128/atomics/threads land, and it already served a guessed empty-default section.
  Fix per wasm-bindgen's own advice: `strip = true` → `strip = "debuginfo"` — keeps the custom
  sections (release `debug` is 0, nothing extra to strip; Windows/MSVC unaffected), the size
  cut stays with wasm-opt AFTER wasm-bindgen (trunk 0.22 runs it on every release build —
  PERF P5). No Rust code touched — manifest + docs only.
- **Files:** `Cargo.toml`, `SPEC.md` §1, `PERF.md` §1 + §4, `DEBTS-verification.md` (V27 born),
  `PROGRESS.md` (+ `PROGRESS-archive.md`: the 2026-11-16 wheel-pan-parity entry compacted
  verbatim — the file hit the ~200-line budget).
- **Verified:** baseline rules.sh HARD-green + fmt clean before the edit; three in-sandbox
  `trunk build --release` runs (trunk 0.22.1, bindgen 0.2.130, wasm-opt 131, toolchain 1.99.1):
  the warning reproduces with `strip = true` and is gone with `"debuginfo"`; dist/ wasm
  5,155,501 → 5,156,370 B (+869 B — the real feature section), JS 76,952 → 78,750 B raw
  (+112 B gzipped) — measured pairs in PERF §1. Manifest-only change → clippy/test lanes not
  re-run (no Rust touched, the `gates` profile untouched); rules.sh + fmt re-run after.
- **Owner-checks:** V27 born — rebuild `trunk build --release` + a browser smoke (load, draw,
  zoom/pan) on the owner's machine.
- **Commit title:** `Fix the wasm-bindgen target_features warning: release strip=true → debuginfo`

---

### 2026-11-16 — `Feat:` fast dev Nix build (`russet-dev`); V23/V24 verified → F13 paid; the debt-ordering rule — owner request

- **What:** (1) the owner verified V23 + V24 via chat ("checked V23, V24") → both moved to the
  Resolved list; that satisfied F13's documented LAST pending condition (the owner's Wayland
  feel pass), so F13 is PAID (the `diagnostics` feature lives until F12 closes); F12 stays open
  as the final-design decision only. (2) The flake gained `russet-dev` (owner request: a fast
  non-release build to check that everything builds AND to poke the functionality; plain
  `nix build` / `nix run` stay release): the SAME source/lock/tests via buildRustPackage's
  supported profile knobs `buildType = checkType = "gates"` — the repo's gate lane (opt-level 0,
  no LTO; the nixos-unstable hook sources confirm `--profile $cargoBuildType` for the build,
  `cargo test --profile $cargoCheckType` for the check and `target/<triple>/$cargoBuildType`
  for the install) + a `.#russet-dev` app entry; README + SPEC §8 updated in the same edit.
  No nix in the sandbox → NOT machine-verified → V26 born. (3) AGENTS.md "Debts" gained rule 6
  (owner request): open items sorted V → F → rest, newest birth date first within a group,
  closed items leave the open tables the same edit; both DEBTS headers echo it and both files
  were reordered (V16's closed row → Resolved — bookkeeping, announced in chat).
- **Files:** `flake.nix`, `README.md`, `SPEC.md` §8, `AGENTS.md`, `DEBTS-verification.md`,
  `DEBTS-functional.md`, `SANDBOX.md` (pitfall 9: bare-dir `git apply` is a silent no-op),
  `PROGRESS.md`. NO Rust touched → cargo gates not re-run this round.
- **Verified:** rules.sh HARD-green before and after; the `--profile` mechanism quoted from the
  nixos-unstable sources (sparse clone of `pkgs/build-support/rust/`); the delivery
  byte-compared as usual.
- **Owner-checks:** V26 born — `nix build .#russet-dev` / `nix run .#russet-dev` on the Nix
  machine; plain `nix build` unchanged.
- **Commit title:** `Add the fast russet-dev Nix build (gates profile); docs: verify V23 V24, pay F13, add the debt-ordering rule`

---

### 2026-11-16 — `Fix:` GNOME Wayland title bar — winit Adwaita CSD frame (approved dep) — owner request

- **What:** on the owner's GNOME (Wayland) the window had NO title text and a double-click on
  the title bar did not maximize/restore. Root cause, verified against the pinned sources:
  eframe 0.37 enables only `winit/wayland` → winit falls back to sctk 0.19.2's `FallbackFrame`,
  whose `set_title` is a NO-OP and whose title-bar click emits only `Move` (no double-click
  logic at all); Mutter draws no server-side decorations, so nothing masked it. Fix per the
  dependency approval flow (the owner picked the option in chat): a Linux-only direct `winit`
  dependency with `wayland-csd-adwaita` — same 0.30.13 that eframe resolves, cargo unifies
  them, and winit switches to `AdwaitaFrame` (title text, Adwaita buttons, GTK-like 400 ms
  double-click maximize). Manifest + lock only, no Rust code touched (a unit test cannot reach
  winit's internal frame choice — the fix is verified by the gates + `cargo tree` + V25);
  pure-Rust deps → flake.nix `runtimeLibs` untouched; no commands changed → README untouched;
  the durable quirk moved to AGENTS.md quirks in the same edit.
- **Files:** `Cargo.toml`, `Cargo.lock` (+5 packages, 0 version bumps), `SPEC.md` §1,
  `AGENTS.md` (quirks), `DEBTS-verification.md` (V25 born), `PROGRESS.md`.
- **Verified:** verify.sh ALL GATES GREEN in-sandbox (toolchain 1.99.1 via rust-toolchain.toml):
  rules.sh HARD-green before and after, fmt clean, clippy `-D warnings` clean default + mcp +
  diagnostics, 99 default / 111 mcp tests green; `cargo tree -i sctk-adwaita` shows the feature
  unified into eframe's winit; the delivery byte-compared as usual.
- **Owner-checks:** V25 born — the GNOME Wayland pass on the owner's Linux machine (it also
  unblocks the Linux legs of V23/V24, which had no usable window bar to test against).
- **Commit title:** `Fix GNOME Wayland title bar: enable the winit Adwaita CSD frame (approved dep)`

### 2026-11-16 — `Fix:` Firefox scroll-pan notch retune + the diag→diagnostics rename — owner request

- **What:** the owner's platform pass (Windows/Firefox/Chrome; Linux not yet possible)
  narrowed V23/V24 and surfaced ONE gap: in Firefox one wheel click panned ~3× the
  Windows/Chrome notch — Firefox emits `DOM_DELTA_LINE` with 3 lines per click and eframe
  passes the DOM delta as-is (verified against eframe 0.37.0 sources), so a `Line`-unit
  delta hit `wheel_notches` as 3 notches. Fix inside the INTERIM F12-B convention: on the
  WEB backend only (`web_backend` = `cfg!(target_arch = "wasm32")`), `Line` deltas divide
  by the new `WEB_LINE_UNIT_LINES_PER_NOTCH` 3.0; native stays pass-through; the approved
  Windows/Chrome feel (15 pt/notch, F11 folded) is UNCHANGED; fractional lines stay
  proportional. (2) The rename (owner: the abbreviation was unclear): cargo feature `diag`
  → `diagnostics`, fn `diag_main_resize` → `diagnostics_main_resize`, log prefix `[diag]` →
  `[diagnostics]`; SPEC §3.4 + Cargo.toml + both DEBTS files updated. How-to: native
  `cargo run --features diagnostics`; web `trunk serve --features diagnostics` → logs in
  the browser console. F12 STAYS OPEN (the interim constants retune from the logs).
- **Files:** `src/app/camera.rs` (+ tests — args updated, +1 test), `src/app.rs`,
  `src/app/placement.rs`, `Cargo.toml`, `SPEC.md`, `DEBTS-functional.md`,
  `DEBTS-verification.md`, `PROGRESS.md`, `PROGRESS-archive.md` (the Shift-proportional
  entry moved verbatim).
- **Verified:** verify.sh ALL GATES GREEN — 99 default / 111 mcp; `--features diagnostics`
  clippy+test green (99); wasm check green with and without the feature;
  `trunk serve --features diagnostics` smoke-tested in-sandbox (builds + serves on
  localhost:8080; trunk 0.22.1 re-installed after the sandbox recycle); rules.sh
  HARD-green before/after; delivery byte-compared as usual.
- **Owner-checks:** none born — V23 narrowed (re-check Firefox after the divisor; the
  Linux leg), V24 narrowed (only the Linux/Wayland leg) — updated in DEBTS-verification.md.
- **Commit title:** `Fix Firefox wheel-pan overshoot (web Line ÷ 3 lines/notch) and rename the diag feature to diagnostics`

### 2026-11-16 — `Feat:` wheel-pan parity (F12-B interim), pin-based resize repositioning (F13-A), the temporary diag feature — owner request

- **What:** the owner picked the designs: F12 → variant B ("with a note that it is not
  the final design"; F11 is folded into the math — it was written after the Windows check),
  F13 → variant A, and approved the diagnostic patch ONLY behind a build flag. (1) F12-B:
  the new pure `app/camera.rs::wheel_notches` converts the raw delta to PRODUCT NOTCHES per
  its `unit` — `Line` passes through (winit ±1/notch on Windows/X11/Wayland-discrete),
  `Point` ÷ 100 pt (eframe-web passes the DOM pixels as-is, Chrome ≈ 100/notch — INTERIM
  calibration), `Page` × 3 — and every notch pans the FIXED `WHEEL_NOTCH_PAN` 15 pt on EVERY
  platform (`SCROLL_PAN_SPEED` 3.0 superseded; F11 folded: 3.0 × 5 = 15.0). Zoom untouched
  (sign-only — that is why it was always consistent). F12 STAYS OPEN (not final): the
  constants are retuned from diag logs. (2) F13-A: the pure `resize_step` (3 tests) pins the
  PRE-resize (window, content) rects on the FIRST changed frame and recomputes EVERY resize
  frame from the pin — Wayland/Web non-monotonic content series can no longer accumulate the
  chain drift ("wobbles"); the pin clears on the first stable frame and on title-bar drags.
  (3) The TEMPORARY `diag` cargo feature (default build compiles NONE of it): one `[diag]`
  stderr line per wheel event (unit/source/delta → notches → pan step — the calibration
  data) + per changed content rect + per repositioned floating window; on the web the lines
  reach the browser console. Removed when F12/F13 close. SPEC §3.4 + the §7 checklist
  rewritten; F11 paid (folded), F12/F13 statuses updated, V23/V24 born.
- **Files:** `src/app/camera.rs` (+ tests), `src/app.rs`, `src/app/placement.rs` (+ tests),
  `Cargo.toml`, `SPEC.md`, `DEBTS-functional.md`, `DEBTS-verification.md`, `PROGRESS.md`,
  `PROGRESS-archive.md` (the 2026-11-16 Refactor entry moved verbatim).
- **Verified:** verify.sh ALL GATES GREEN in-sandbox (the pinned 1.99.1 toolchain
  bootstrapped this session) — fmt clean; clippy -D warnings clean default/mcp/diag;
  98 default / 110 mcp tests green (+4 new: the unit→notch table, 3 × the pin semantics);
  rules.sh HARD-green before and after; delivery byte-compared as usual.
- **Owner-checks:** V23 (one notch = the same 15 pt on Windows/Wayland/Web + the ×5 feel;
  optional `[diag] wheel` logs) and V24 (no Wayland/Web resize jitter; optional
  `[diag] main resize`/`place` logs) born in DEBTS-verification.md.
- **Commit title:** `Fix wheel-pan platform parity (fixed 15 pt notch, F12-B interim + F11) and the resize window jitter (F13-A reference-based); add the temporary diag feature`

### 2026-11-16 — `Docs:` V9 verified, the wheel-pan platform gap and the resize jitter analyzed (F12/F13) — owner request

- **What:** (1) the owner's "checked V9" closes the M8 web real-mouse check in
  DEBTS-verification.md. (2) The same pass surfaced TWO platform gaps, born as
  F12 + F13 (DEBTS-functional.md), analysis-only by request ("none of this needs
  fixing yet"). F12 — wheel-pan parity: `app/camera.rs::handle_scroll`
  reads the RAW `Event::MouseWheel.delta` in its EVENT UNIT and ignores `unit`,
  verified against the pinned sources (egui 0.37.0: delta unconverted, unit
  Line/Point/Page, its own web=8 vs native=40 line speed; winit 0.30.13:
  Windows/X11 `LineDelta(±1)` per notch, Wayland discrete-or-pixel; eframe web:
  DOM pixels as-is) — one notch pans ±3 pt on Windows vs ~±300 pt on the Web.
  Zoom is immune (it uses only the SIGN). Options A/B/C in F12; the owner's
  "pan via the zoom method" maps to B/C; F11's ×5 must be RE-DECIDED after the unit
  fix (measured on the buggy speed). F13 — window jitter on Linux/Web resize:
  per-frame repositioning (`place_floating_window` → `set_window_pos`) meets
  non-monotonic content-rect series + auto-sized windows resizing in the same
  frames; options a/b/c in F13. SPEC §3.4's «40 pt per notch» describes egui's
  INTERNAL conversion, not the raw delta russet reads — rewrite on the fix.
- **Files:** `DEBTS-verification.md`, `DEBTS-functional.md`, `PROGRESS.md`,
  `PROGRESS-archive.md` — docs only, NO code touched (cargo gates not re-run).
- **Verified:** rules.sh HARD-green before and after the edit; source facts
  quoted from clones of the pinned versions (egui 0.37.0, winit 0.30.13,
  sctk 0.19.2); the delivery byte-compared as usual.
- **Owner-checks:** none born — F12/F13 are open DESIGN decisions for the owner.
- **Commit title:** `Docs: verify V9, analyze the wheel-pan platform gap and the resize window jitter (F12/F13)`

### 2026-11-16 — `Docs:` third debt triage — 8 checks verified, F11 born, zip-priority rule

- **What:** the owner's "checked V22, V21, V20, V19, V18, V17, V14, V13" closed those
  EIGHT owner-checks in DEBTS-verification.md (chat-verified, the V4/V7 precedent).
  V15's verdict becomes a NEW functional debt F11 — wheel pan ANOTHER ×5 faster:
  `SCROLL_PAN_SPEED` 3.0 → 15.0 in `src/app.rs` + the two SPEC §3.4 mentions in the
  same edit — recorded with the how-to and POSTPONED by the owner ("record it as
  something to do later"). AGENTS.md "Git & progress log" gained the owner's rule: a
  delivered `russet.zip` is used IMMEDIATELY — no `git pull`/`git clone` first
  (the .zip signals priority and saves setup time); the patch base is snapshotted
  from the unpacked .zip before the first edit. Compaction: the 2026-11-13 `UX:`
  entry moved verbatim to PROGRESS-archive.md. Open after this edit: V8, V9
  (both parked by the owner) + F3, F5, F8, F9, F10, F11.
- **Files:** `DEBTS-verification.md`, `DEBTS-functional.md`, `AGENTS.md`,
  `PROGRESS.md`, `PROGRESS-archive.md` — docs only, NO Rust code touched (the
  cargo gates are not re-run: the tree arrived stamped 2026-11-16, 94/106 green).
- **Verified:** `bash scripts/rules.sh` HARD-green before and after the edit (it
  needs no toolchain); the delivery patch applied onto the snapshotted base tree
  and byte-compared with the working tree AND the unpacked zip — all three match.
- **Owner-checks:** none born — F11 is owner-gated postponed work, not a check.
- **Commit title:** `Docs: third debt triage — verify V13 V14 V17-V22, record the wheel-pan x5 debt as F11, add the zip-priority rule`

### 2026-11-16 — `Feat:` Shift makes Shape drags proportional (Paint.NET-style) — owner request

- **What:** holding `Shift` during a Shape (U) drag constrains it to a
  proportional shape — a square for the Rectangle, a circle for the Ellipse
  (owner: "with Shift held, the shapes came out proportional, as in
  Paint Net"). The start point is the anchor corner; the free corner is
  pulled, LIVE (every frame — pressing/releasing Shift MID-drag snaps and
  releases instantly), onto the dominant-axis square: side = max(|dx|,|dy|),
  each axis keeps its drag direction, so the shape always grows toward the
  pointer; a strictly one-sided drag still yields a square (the zero axis
  extends down/right — Rust's `signum(+0.0) = 1.0`; the tests caught the
  wrong first assumption). The constrained point is STORED in the preview
  state, so the overlay preview and the commit rasterize the same geometry.
  The pure rule lives in `app/preview.rs::proportional_current`; the Line
  tool is NOT affected. SPEC §3.2 (Shape bullet) + a §3.9 row (a
  hold-gesture like Space-pan, not a consumed hotkey); V22 born.
- **Files:** `src/app/preview.rs` (modifier read, Drag constraint, the pure
  helper + module doc), `src/app/preview/tests.rs` (+5 tests); docs:
  `SPEC.md`, `DEBTS-verification.md`, `PROGRESS.md`.
- **Verified:** verify.sh ALL GATES GREEN — 94 default / 106 mcp; headless
  real-input pass through the real binary (XTEST via xdotool, a sandbox-only
  script): unconstrained dx=80/dy=30 commits 88×38, the same drag with Shift
  commits 88×88, Shift pressed MID-drag commits 78×78 (side 70 = the final
  dominant delta — the live constraint), undo restores the blank canvas
  between the drags; visual_driver.py 3/3 scenarios after the change.
- **Owner-checks:** V22 (the dominant-axis square feels like Paint.NET on
  Windows) born in DEBTS-verification.md; no other new checks.
- **Commit title:** `Add Shift-proportional shape drawing (square/circle, Paint.NET-style)`

### 2026-11-16 — `Refactor:` layers split into snapshot/composite children + two-color history chips — owner request (2 chat items)

- **What:** (1) `layers.rs` (504/500, the owner-approved split) lost its pixel
  plumbing to two child modules — PURE code motion: `layers/snapshot.rs`
  (the PNG codec `encode_snapshot`/`decode_snapshot` + the fit policy
  `fit_to_canvas`/`fit_copy`/`pixmap_of`) and `layers/composite.rs` (the
  region src-over blending); both re-exported from `layers.rs`, so every
  `layers::` path (app.rs call sites, the history_tree doc links) is
  unchanged — layers.rs 504 → 354. The tests split by topic the same way:
  `layers/tests/snapshot.rs` + `layers/tests/composite.rs`. (2) A two-color
  gesture now carries BOTH colors on its history node and the History Tree
  row's chip shows both — outline\|fill halves (owner: "the tools
  that used two colors showed two colors"): `TreeNode.color2`
  (Option), threaded `LayerStack::record_action` → `record_active_action`;
  the pure `shape_record_colors` mapping lives in the NEW child
  `app/preview/colors.rs` (placed there from the start — the mapping plus
  the wells rule would have pushed preview.rs over the 500 guard; pure code
  placement, not a split of grown content); single-color gestures (freehand,
  Line, Text, one-checkbox shape) keep one color. MCP `get_history_tree`
  dumps `color2` (null for single-color nodes).
- **Files:** NEW `src/layers/snapshot.rs`, `src/layers/composite.rs`,
  `src/layers/tests/{snapshot,composite}.rs`, `src/app/preview/colors.rs`;
  moved/edited: `layers.rs`, `layers/tests.rs`, `history_tree.rs` + tests,
  `app.rs`, `app/input.rs`, `app/preview.rs` + tests, `app/text_tool.rs`,
  `app/tree_window/paint.rs`, `app/mcp/tools.rs` + `tools/queries.rs` +
  `tools/edits.rs`; docs: SPEC §3.6, AGENTS.md (module map),
  DEBTS-verification.md (V21 born), PROGRESS.md.
- **Verified:** verify.sh ALL GATES GREEN — 89 default / 101 mcp; headless
  visual_driver.py 3/3 scenarios after the record-path change; the scripted
  9-check real-binary pass (xdotool/XTEST): LMB shape commits black\|white,
  RMB shape commits them INVERTED with the wells untouched (no swap), an
  outline-only shape stays single-color; the screenshot shows the
  outline\|fill chip halves in the History Tree window.
- **Owner-checks:** V21 (the chip halves feel on Windows) born in
  DEBTS-verification.md; no other new checks.
- **Commit title:** `Split layers into snapshot and composite children, show both colors of a two-color shape in the history tree`
### 2026-11-15 — `Fix:` dialogs centered + content-sized, Shape RMB wells inverted without Swap, Swap button renamed — owner request (4 chat items)

- **What:** (1) The modal dialogs (New, Resize Canvas, Unsaved Changes, Delete
  Layer, Error, About) opened at egui's default outer size 340×420 (AGENTS.md
  quirk: a plain Window never shrinks below the first frame) and at egui's
  cascade position — the owner's screenshots showed the fields at the top and
  the button row detached ~3/4 down, stretching toward the main-window bottom
  edge. Fix: the shared `dialog_window` builder (pivot CENTER_CENTER +
  `default_pos(content_rect().center())`) + `forget_dialog_position` on every
  close path — the "dialog epoch": the next open re-centers even after the
  user dragged the dialog aside; while open it stays draggable; NOT §3.11
  windows. (2) The stretch's other half: `dialog_button_row`'s bare
  `with_layout` inherited the whole remaining available rect — replaced with
  a bounded `allocate_ui_with_layout` row. (3) Shape (U) RMB: the wells are
  USED inverted (former secondary → outline, former primary → fill) WITHOUT
  swapping them — the persistent swap is gone (owner: "the colors are used
  the other way around and without Swap"); pure `shape_gesture_wells` returns `(outline, fill)`
  and has no `&mut` access to the wells. (4) Palette button "Swap (X)" →
  "Swap" (no hotkey behind it and none wanted — §3.9 stays exhaustive).
  NEW file: `src/app/dialogs/tests.rs` — 3 headless-egui regression tests
  that FAIL on the old code (measured height 420, cascade center).
- **Files:** `src/app/dialogs.rs` + NEW `dialogs/tests.rs`, `app/panels.rs`
  (Delete Layer via the builder), `app/preview.rs` + `preview/tests.rs`,
  `app/windows.rs`; docs: SPEC.md (§3.2–3.3, §3.7–3.8, §7), AGENTS.md (new
  egui quirk), DEBTS-verification.md (V19/V20 born, V16 closed), PROGRESS.md.
- **Verified:** verify.sh ALL GATES GREEN — 84 default / 96 mcp; the
  scripted headless pass (scripts/dlg_verify.py, sandbox-only) through the
  real binary 9/9: open → centered+compact → title-bar drag away → OK
  closes → reopen centered again; XTEST RMB shape: the node commits with the
  former SECONDARY color and the Palette wells read back unchanged;
  visual_driver.py 3/3 scenarios after the changes.
- **Owner-checks:** V19 (Shape RMB inverted, wells untouched), V20 (dialogs
  centered on every open, content-hugging height) born in
  DEBTS-verification.md; V16 closed as superseded by the owner's request.
- **Commit title:** `Fix dialogs to arise centered and content-sized, use Shape RMB wells inverted without swap, rename the Swap button`

### 2026-11-13 — `UX:` Tool Log restyle, About item, dialog rows, Shape RMB swap, 2x wheel pan — owner request (5 chat items)

- **What:** (1) the "History" window (NOT the History Tree) → "Tool Log" (View
  checkbox too; egui id + internal `history_*` names unchanged), entry list max
  height HALVED 280→140 pt, entries at 0.5rem = 8 pt with zero row spacing,
  first-open bottom edge FLUSH (gap 0; §3.11 keeps the dropped gap). (2) Help
  item "About Russet" → "About" (the window keeps its title). (3) Every dialog
  button row → the IBM Carbon / Apple HIG / Google Material order via the new
  shared `dialog_button_row` (right-aligned, affirmative RIGHTMOST): New, Resize
  Canvas, Unsaved Changes, Delete Layer, Error, About's Close, Text Place/Cancel.
  (4) Shape (U) right-button drag swaps the wells first (persistent, like the
  Palette Swap button) and commits the shape with the swapped wells — pure
  `shape_gesture_wells` + 3 tests. (5) Wheel pan ×2: `SCROLL_PAN_SPEED` 1.5→3.0.
  (6) F10 hand-checked by the owner — stays open (DEBTS-functional.md note).
  Found + reported, NOT fixed: the Palette "Swap (X)" button has no X hotkey
  behind it (§3.9 has none).
- **Files:** `src/app.rs`, `src/app/preview.rs` + NEW `src/app/preview/tests.rs`,
  `dialogs.rs`, `panels.rs`, `text_tool.rs`, `menu.rs`; docs: `SPEC.md`
  (§3.1–3.2, §3.4, §3.6–3.8, §3.11, §7), `AGENTS.md`, both DEBTS files.
- **Verified:** verify.sh ALL GATES GREEN — 81 tests default / 93 with
  `--features mcp` (+3 preview tests); headless `visual_driver.py` 3/3
  scenarios, 15 checks green after the preview change; rules.sh budgets green.
- **Owner-checks:** V15 (pan ×2 — the owner-requested check), V16 (Shape RMB
  swap), V17 (Tool Log restyle), V18 (dialog rows) born in
  DEBTS-verification.md.
- **Commit title:** `UX: Tool Log, About, dialog order, Shape RMB swap, 2x wheel pan`

### 2026-11-13 — `Docs:` second debt triage — owner answered the batched V/F list

- **What:** dispositions applied, zero code change. Verified via chat: V4, V7 (owner:
  "checked V4, V7" — one `cargo run` each after the toolchain pin / the file splits).
  F2 DROPPED from the debts by owner decision: the History window stays AS IS, the
  owner will say himself when it is no longer needed — not tracked anymore. F5 parked
  for the long term ("long-term parking"): memory limits not needed during active
  development. The rest reconfirmed open: V8, V9, V13, V14, F3, F8, F9, F10 — owner:
  "the rest — not now" (statuses carry the date). Open tables: V 6 → 4, F 6 → 5.
- **Files:** `DEBTS-verification.md` (V4/V7 → Resolved; V8/V9/V13/V14 notes),
  `DEBTS-functional.md` (F2 → closed; F5 parked), PROGRESS.md (entry + compaction:
  the `Feat:` real-layers and first-triage entries moved VERBATIM to
  PROGRESS-archive.md — the Log keeps the newest 5).
- **Verified:** docs-only round (AGENTS.md "Docs/comment-only edits" — no cargo run):
  rules.sh green (budgets back under the limits after the compaction, no NOT WRAPPED
  hits), `cargo fmt --check` clean; delivery patch/zip byte-verified.
- **Owner-checks:** none new; V13/V14 remain the standing pointer-feel asks for the
  next Windows pass; F3/F8/F9/F10 stay parked.
- **Commit title:** `Docs: second debt triage — verify V4 V7, drop F2, park F5`

### 2026-11-13 — `Docs:` commit titles are always backtick-wrapped strings — owner request

- **What:** the ritual fixes the title's canonical form as ONE backtick-wrapped
  string in BOTH places it is stated (the PROGRESS.md `Commit title:` field and the
  final chat reply's last line): in the chat UI a backticked string is click-to-copy,
  one click puts the exact title on the owner's clipboard. rules.sh rule 6 stopped
  stripping the backticks at the done-gate (the hand-over string is now verbatim
  end-to-end) and warns NOT WRAPPED when the newest entry's title lacks them. The
  Delivery ritual's patch bullet also documents the new base: with the owner
  committing deliveries locally, the base is the PRE-EDIT tree object
  (`git write-tree`, no commit/ref created), not an old sandbox SHA.
- **Files:** `AGENTS.md` ("Commit titles" bullet + "Delivery ritual"),
  `scripts/rules.sh` (rule 6: backticks kept + NOT WRAPPED warning),
  PROGRESS.md (entry + snapshot row).
- **Verified:** docs-only round (AGENTS.md "Docs/comment-only edits" — no cargo
  needed): rules.sh green, its reminder now prints the title WITH backticks, no
  NOT WRAPPED hits; `cargo fmt --check` clean; delivery patch/zip byte-verified.
- **Owner-checks:** none new; the open V/F lists are unchanged (batched ask in the
  chat reply).
- **Commit title:** `Docs: wrap commit titles in backticks for click-to-copy in chat`

### 2026-11-13 — `Fix:` Layers window width + the white initial layer — owner report (3 chat items)

- **What:** (1) the Layers window smeared screen-wide and did not fit the main window:
  `.auto_sized()`'s FIRST layout sees `available_width` = the whole screen and
  `desired_size` never shrinks, while the row names derived their width from it — a
  self-feeding per-frame growth loop. Now `.default_width(240)` + `.resizable(false)`
  (auto-sized was non-resizable too) with a FIXED 120 pt name column, text clipped so
  long names cannot run under the buttons; the egui quirk is recorded in AGENTS.md.
  (2) A NEW document's initial layer is WHITE again (§3.8): `LayerStack::new` fills
  the Start canvas, layers added later stay transparent; `App::new`/`reset_canvas`
  now composite the fresh stack into the display buffer once (it is created
  transparent). (3) The third item was owner praise for the node-dot history switching
  (no change needed).
- **Files:** `src/app/panels.rs`, `src/layers.rs` + tests, `src/app.rs`,
  `src/app/document.rs` (composite on New), `scripts/visual_driver.py` (+1 check),
  `SPEC.md` §3.6, `AGENTS.md` (quirk), PROGRESS.md.
- **Verified:** verify.sh ALL GATES GREEN — 78 default / 90 mcp; headless driver 3/3
  scenarios, 15 checks incl. the new fresh-white check; Xvfb screenshot: Layers ~240 pt
  wide, fits the main window, canvas white with strokes.
- **Owner-checks:** V14 in DEBTS-verification.md (Windows click-through: window fits,
  New canvas white, added layers transparent).
- **Commit title:** `Fix the Layers window width and restore the white initial layer`

### 2026-11-13 — `Refactor:` mcp/tools split into themed modules + commit-title delivery ritual — owner request (3 chat items)

- **What:** (1) `mcp/tools.rs` (499, guard at 500) split PURE CODE MOTION, style of the earlier
  splits: the root keeps the MAP of the surface — dispatch `tool_call` + `tool_declarations` +
  reply glue (`tool_text`/`tool_error`/`hex_color`) — 157 lines; handlers themed into
  `tools/queries.rs` (read-only: layers/trees/layout/snapshot/export, 200) and `tools/edits.rs`
  (mutating: stroke/undo/redo/add_layer/set_active_layer + frame-free pure helpers, 177).
  Adding a tool = one dispatch arm + one declaration in the root, one themed handler. LLM
  navigation guarded: both children's docs state what they own; `pub(super)` with caller notes;
  `tests.rs` imports the moved helpers explicitly. (2) Commit-title ritual: rules.sh rule 6
  prints the newest entry's Commit title as a REMINDER at every done-gate — it fires exactly
  before the final reply is composed; AGENTS.md "Delivery ritual" requires the reply to carry
  it verbatim (owner: missed repeatedly).
- **Files:** split `src/app/mcp/tools.rs` → NEW `src/app/mcp/tools/queries.rs`,
  `src/app/mcp/tools/edits.rs`; `src/app/mcp/tools/tests.rs` (imports); `scripts/rules.sh`
  (rule 6); `AGENTS.md` (Delivery ritual); PROGRESS.md (entry + archive move + snapshot).
- **Verified:** verify.sh ALL GATES GREEN — 78 default / 90 mcp; visual_driver.py headless
  3/3 scenarios, 14 checks green AFTER the split (pure motion proven); rules.sh self-test
  prints the title.
- **Owner-checks:** skim `tools.rs` — does the root-as-map layout read well (same ask as V7);
  the ritual wording in AGENTS.md.
- **Commit title:** `Split MCP tools into a root map plus queries/edits modules and enforce the commit-title ritual`

### Warnings — resolved (moved 2026-11-13 from PROGRESS.md)

- 2026-11-13 — RESOLVED: the soft 500 guard kept flagging `app/tree_window.rs` (687) and
  `history_tree.rs` (600). With the owner's approval both are split — painter →
  `app/tree_window/paint.rs`, layout → `history_tree/layout.rs` — and, also on the owner's
  request, the owner-exempt `app.rs` (936) was slimmed into `app/document.rs` + `app/menu.rs` +
  `app/input.rs`. Pure code motion, re-exports keep the old paths, no behavior change; every
  src file is ≤ ~440 lines now.

- 2026-11-10 — RESOLVED: `src/tools.rs` was **679 lines**; moving its inline tests to
  `src/tools/tests.rs` (2026-11-10, PR rebase) brought it to ~430 lines, so the proposed
  `raster.rs` split is retired. `src/app.rs` is 848 lines — still within the owner-approved
  orchestrator exception (roughly doubled would be ~1400).

- 2026-11-09 — RESOLVED: `src/app.rs` (1634 lines) was split into four child modules
  (`app/camera.rs`, `app/dialogs.rs`, `app/windows.rs`, `app/placement.rs`). `app.rs` itself
  remains ~690 lines BY OWNER'S DECISION — it stays the single orchestrator and may exceed
  the 500-line guard; do not propose splitting it further unless it roughly doubles
  (see the exception in AGENTS.md "Repo facts").

---

### 2026-11-13 — `Tooling:` headless-GUI recipe — the sandbox CAN run the GUI after all — owner request ("record the experience in a .md")

- **What:** the previous round's "GUI impossible here" was wrong. NEW `SANDBOX.md` records the
  verified recipe: raw Xvfb (not xvfb-run — no xauth) + two user-space .debs
  (`libxkbcommon-x11-0`, `libxcb-xkb1`) + unversioned symlink + LD_LIBRARY_PATH /
  LIBGL_ALWAYS_SOFTWARE, plus pitfalls 1-8 (silent transitive deps, pipe-hanging
  backgrounds, `timeout -k`, no Wayland fallback). NEW `scripts/gui_recipe_test.sh` is the
  executable proof (MCP `initialize` answers from a live window). Follow-up fixes it unlocked:
  MCP `add_layer` (parity with the Layers-window button; 9→10 tools) — without it no scenario
  could address a second layer, which is why two driver scenarios sat stale; their expectations
  corrected (tree rows include the Start root).
- **Files:** NEW `SANDBOX.md`, `scripts/gui_recipe_test.sh`; `src/app/mcp/tools.rs` (+tests:
  declaration count 9→10), `scripts/visual_driver.py`; AGENTS.md Commands bullet;
  DEBTS-verification.md V13 narrowed; PROGRESS.md snapshot+stamp.
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN — 78 tests default, 90 with
  `--features mcp`; `visual_driver.py` headless — ALL 3 scenarios green, 14 checks (strokes,
  undo/redo pixel restore, git-style fork, per-layer tree independence) through the real binary.
- **Owner-checks:** V13 narrows to real-pointer feel (node-dot hit areas, double-click rename,
  row switching); F8/F9/F10 stay open as agreed.
- **Commit title:** `Add SANDBOX headless-GUI recipe, MCP add_layer tool and green driver scenarios`


---

### 2026-11-13 — `Feat:` real layers + per-node PNG history + node-dot switching — owner request ("a chunk of the big feature")

- **What:** owner's staged rollout of the history design, decisions fixed in chat:
  ALL tools record nodes; fork-after-jump git-style; Start root; no node limit;
  ALL layers transparent; Resize KEEPS nodes (old PNGs crop/pad-fitted on restore,
  per his wording). (1) NEW top-level `layers.rs` (+tests): `Layer`/`LayerStack`,
  lossless fast PNG snapshots (`image` crate `CompressionType::Fast` — roundtrip
  bit-exact, no new deps), `fit_to_canvas`, premultiplied region composite. (2)
  `history_tree.rs` became the REAL per-layer DAG (`LayerTree` owned by each layer;
  ids from one document counter); the 20-snapshot stack in `history.rs` is GONE
  (only `ActionLog` remains). (3) Canvas = composite display buffer; gestures paint
  the ACTIVE layer; undo/redo/jump restore from the head's PNG. (4) Layers window:
  select/rename/visibility/reorder/delete-with-confirm; the tree-window switcher is
  now a passive label. (5) History Tree windows: LEFT-click a node DOT (not the
  label) switches the canvas; debug "-" also restores pixels. (6) MCP: tools work on
  real layers, `add_stroke` records a node. NEW debts F8 (no eviction), F9 (resize
  interim policy), F10 (undo on the active layer only); F1+F4 paid; V13 born.
- **Files:** NEW `src/layers.rs`, `src/layers/tests.rs`, `src/history_tree/tests/layout.rs`;
  rewritten `src/history_tree.rs` (+tests), `src/history.rs` (+tests), `src/app.rs`,
  `src/app/{input,preview,text_tool,dialogs,document,panels,menu}.rs`,
  `src/app/tree_window.rs` + `paint.rs`, `src/app/mcp/tools.rs` (+tests), `src/main.rs`
  (+`mod layers`); docs: SPEC §1/§3.6/§6, AGENTS.md module map, DEBTS-*.md, PROGRESS.md.
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN — 78 tests default, 90 with
  `--features mcp`; baseline was green before edits (rules.sh + fmt). The GUI could
  NOT be run in this sandbox (no libxkbcommon-x11, no root — even headless start
  panics), so no Xvfb/MCP-smoke pass this round; the mcp-gated compile+tests cover
  the wiring frame-free.
- **Owner-checks:** V13 click-through (layers ops, node-dot switching, fork after
  old-node draw, resize-fitted restore, Save composite); say the word if your remark
  "cargo run works great" closes V4/V7.
- **Commit title:** `Add real layers, per-node PNG history trees and node-dot canvas switching`

---

### 2026-11-13 — `Docs:` first debt-triage round — owner answered the batched V/F list

- **What:** owner dispositions applied to the two debt files; zero code change.
  Verified via chat: V1, V2, V3, V11 (Windows tool/UX/About checks), V5+V6 (History
  Tree — "tried it by hand, it suits me"; later improvements = new tasks), V12 (docs
  skimmed, dev stable). Closed as not-a-debt: V10 (owner builds on Nix periodically
  himself), F6 (line-cap circles fine for now), F7 (popup shadow stays). Parked by
  the owner, stay open: V8 (no Windows MCP pass for now), V9 (no web checks soon).
  Awaiting a one-word answer after a plain-words explanation: V4 (one `cargo run`
  after the toolchain pin + `gates` profile) and V7 (`cargo run` after the file
  splits — nothing was supposed to change). Open tables: V 12 → 4, F 7 → 5.
- **Files:** `DEBTS-verification.md`, `DEBTS-functional.md`, `PROGRESS.md` (stale
  "two 2026-11-10 entries" note removed — V1/V2 verified; the 2026-11-12 MCP entry
  → PROGRESS-archive.md, the Log keeps the newest 5).
- **Verified:** docs-only edit (AGENTS.md "Docs/comment-only edits" — no cargo run):
  rules.sh green — PROGRESS.md and Log under budget, no parked RESOLVED warnings,
  5 live owner-check lines in the Log; `cargo fmt --check` clean.
- **Owner-checks:** say the word on V4 and V7 (explained in chat) — one word each
  closes them; V8/V9 stay parked until you plan those checks; F1–F5 unchanged.
- **Commit title:** `Docs: first debt triage — verify V1-V3 V5 V6 V11 V12, close V10 F6 F7, park V8 V9`

---

### 2026-11-13 — `Refactor:` split the 500-guard files and slim app.rs into child modules — owner request

- **What:** ALL pure code motion, zero behavior change, consumer paths preserved.
  (1) `history_tree.rs` 600 → 350: `Row`/`BranchSpan`/`TreeLayout` + `layout_layer` moved to
  child `history_tree/layout.rs` (281) and re-exported, so `tree_window.rs`, the MCP tools and
  `tests.rs` keep the `history_tree::` paths untouched. (2) `app/tree_window.rs` 687 → 433:
  the painter + `GraphMetrics` + geometry constants + palette moved to child
  `app/tree_window/paint.rs` (269); the parent keeps windows/clones/scroll bookkeeping.
  (3) `app.rs` 936 → 439 (owner request "make app.rs smaller"): document lifecycle
  (New/Open/Save, unsaved-changes gate, window title) → `app/document.rs`; top menu bar →
  `app/menu.rs`; hotkeys + freehand strokes + Eyedropper → `app/input.rs`. `app.rs` keeps App
  state, frame flow, undo/redo, canvas widget, texture sync. LLM navigation guarded: every new
  module's doc states what it owns and what its neighbours own; the module map at the top of
  `app.rs` lists all 12 child modules; cross-module methods are `pub(super)` with caller notes.
- **Files:** NEW `src/history_tree/layout.rs`, `src/app/tree_window/paint.rs`,
  `src/app/document.rs`, `src/app/menu.rs`, `src/app/input.rs`; trimmed `src/history_tree.rs`,
  `src/app/tree_window.rs`, `src/app.rs`; `src/app/dialogs.rs` (one import now points at
  `document`); docs synced: AGENTS.md (module split, cfg rule, app.rs exception note), SPEC §2
  + §3.10, PERF.md path mentions, PROGRESS.md.
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN — 69 tests default, 81 with
  `--features mcp`; rules.sh reports the size guard fully green for the first time since the
  tree landed (no file over 500).
- **Owner-checks:** `cargo run` must behave exactly as before (menu, hotkeys, undo/redo, tree
  windows, MCP badge) — nothing was supposed to change; skim the module map at the top of
  `app.rs` and say if the grouping reads well.
- **Commit title:** `Split the guarded files and slim app.rs into layout/painter/document/menu/input child modules`

---

### 2026-11-12 — `Feat:` opt-in MCP stdio server behind the `mcp` feature — owner request

- **What:** a JSON-RPC 2.0 stdio server for agent-driven development, compiled ONLY
  with `--features mcp`. A reader thread pushes parsed events into an mpsc queue; the
  UI frame polls it with `try_recv` (main thread never blocks) and executes 8 tools
  against the live App: get_layers, get_history_tree, add_stroke (the exact
  hand-gesture path: snapshot → pixels → tree node → forks after undo), undo/redo,
  set_active_layer, get_canvas_snapshot (PNG image content), export_png. Starts on
  `--mcp` or piped stdin; menu-bar badge shows "MCP on (N)". serde_json (optional
  dep) + the thread pump are owner-approved 2026-11-12 via the new approval flow;
  the default build has NO mcp code/threads/serde_json (`cargo tree` proof) —
  release: 14.52 MB default vs 14.71 MB mcp (+189 KB).
- **Files:** Cargo.toml (+`[features] mcp`, optional serde_json, lock updated);
  NEW src/app/mcp.rs + mcp/tools.rs + mcp/tests.rs + mcp/tools/tests.rs; app.rs (5
  cfg hooks); history_tree.rs (read-only layer_nodes/layer_head); file_io.rs
  (pub(crate) encode_png); README.md (MCP build section). tree_window.rs untouched.
- **Verified:** verify.sh ALL GATES GREEN (64 tests); `--features mcp`: clippy
  clean, 76 tests. Headless demo: 11/11 JSON-RPC requests OK — house drawn via
  add_stroke, snapshot decoded to PNG, undo, fork 2:[3,4] confirmed by
  get_history_tree; 2 screenshots + transcript in download/mcp-demo/.
- **Owner-checks:** Windows run of the flag build (`cargo build --release --features
  mcp`, then `--mcp`); badge look; the tree_window.rs review is still pending.
- **Commit title:** `Add opt-in MCP stdio server behind the mcp feature`

---

### 2026-11-12 — `Docs:` dependency convention reworked: hard ban → owner approval flow — owner request

- **What:** the "Do not add dependencies" rule is replaced by an approval flow:
  the agent stops and proposes (why it is needed / candidate crates with
  trade-offs / the no-dependency alternative / a recommendation), the owner
  decides. First live case already queued: the MCP server's JSON layer
  (serde_json vs the official rmcp SDK vs an in-tree codec) — the question goes
  to the owner before any MCP code lands.
- **Files:** AGENTS.md (new "Dependencies — approval flow" section + the Repo
  facts bullet), SPEC.md §6 (approval-flow exception paragraph), CONTRIBUTING.md
  (outsider rules now point at the flow), PROGRESS.md (this entry).
- **Verified:** docs-only edit — no cargo run (no source or manifest change;
  scripts/rules.sh greps src/ only).
- **Owner-checks:** the wording of the flow; the pending MCP JSON decision.
- **Commit title:** `Replace the no-dependencies ban with an owner approval flow`

### 2026-11-13 — `Fix:` History Tree rendering rework (owner review of 04_fork screenshot) — owner request

- **What:** seven owner fixes in one pass. (1) Fork connectors: the old per-row rail
  segments drew a stray stub through the parent's row and the bezier bulged wrong —
  replaced with ONE rail segment per branch plus an explicit connector: straight
  horizontal run → quarter ellipse (cubic, r = LANE_STEP/2) → straight rail to the
  node; successive forks from one parent stagger their runs one step per crossed
  lane (the drop hides inside the parent's rail). (2) ONE color per action: nodes
  store/display `TreeNode::color` — no primary/secondary pair (capture via the
  existing `App::stroke_color()` at stroke start). (3) Horizontal scrolling:
  `ScrollArea::both`; content width = gutter + label column. (4) No-merge invariant
  documented (paint branches never converge → rails are plain segments, no join
  handling). (5) VS Code-style gutter: all dots/rails stay inside
  `lanes × LANE_STEP`; labels share one aligned x after it — no line/text
  collisions by construction. (6+7) Lane assignment: the CURRENT timeline
  (root..head) owns lane 0 as the straight left edge; abandoned tails hang off to
  the right in creation order (spans now carry `parent_row` for the connector).
- **Files:** `src/history_tree.rs` (model: one color, head-path lanes, spans),
  `src/history_tree/tests.rs` (rewrote fork expectations, +3 tests),
  `src/app/tree_window.rs` (painter rewrite: rails/connectors/gutter/h-scroll,
  single swatch), `src/app.rs` (stroke_colors → stroke_paint), `PROGRESS.md`.
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN (rules: 0 hard violations;
  fmt clean; clippy `-D warnings` clean; `cargo test --profile gates` 64 green).
  Headless Xvfb + xdotool screenshots (reviewed): fork keeps lane 0 straight with
  the tail peeling off via the quarter ellipse; 11-branch fan renders staggered
  arcs without overlaps; labels stay aligned and collision-free; shift+wheel
  scrolls horizontally (labels/swatches revealed); "New at top" mirrors the
  connectors upward; single swatch per row.
- **Owner-checks:** `cargo run` on Windows — review the new connector shape and
  lane order against the taste from the 04_fork screenshot; try many undos+strokes
  at one node and scroll the tree right; check the single color square reads well.
  `src/app/tree_window.rs` is 668 lines — still over the soft 500 guard; the
  proposed `tree_window/paint.rs` split is still pending the owner's OK.
- **Commit title:** `Rework History Tree rendering: lane-0 head path, quarter-ellipse connectors, single color, guttered labels, horizontal scroll`

### 2026-11-12 — `Extra:` visual "History Tree" windows (git-style graph prototype) — owner request

- **What:** purely VISUAL history tree per the owner's design concept + live answers:
  model `src/history_tree.rs` — 3 pseudo-layers with one GLOBAL active layer; nodes carry
  kind + both tool colors only; undo/redo mirror the real `History` after it succeeded
  (pencil-only sessions stay exact; interleaved brush/eraser strokes are a known
  prototype caveat, commented at `App::undo`); a stroke after undo forks the graph,
  old tail stays; debug `remove_last` returns forward/backward retarget hints; New/Open
  reset. Window `src/app/tree_window.rs` — floating main window at the OLD History spot;
  toolbar per window: layer switcher, direction toggle ("New at bottom" top-down default /
  "New at top" bottom-up), Clone (cascade; inherits direction + scroll anchor), debug "−";
  rows = commit circle + "pencil" + two stacked color squares exactly one text line tall;
  branch rails + fork curves (VS Code-graph look), head ring; scrolling: at the graph's
  end the view auto-follows, scrolled away it pins to the top visible node, removal
  retargets pins FORWARD (backward as last resort; at-the-end windows keep following).
  Old "History" window first-opens at the BOTTOM CENTER. View menu: "History Tree" toggle.
  Not wired to any drawing/undo behavior — a read-only mirror, pencil strokes only.
- **Files:** new `src/history_tree.rs`, `src/history_tree/tests.rs`, `src/app/tree_window.rs`;
  `src/app.rs` (fields + stroke/undo/redo/reset hooks + View menu), `src/app/panels.rs`
  (History first-open → bottom center), `src/app/placement.rs` (`WindowPlacement` gained
  Clone+Copy), `src/main.rs` (`mod history_tree`), `PROGRESS.md`.
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN (rules: 0 hard violations; fmt
  clean; clippy `-D warnings` clean; `cargo test --profile gates` 61 green = 49 + 12 new).
  Headless smoke run under Xvfb + xdotool (screenshots reviewed, app log panic-free):
  strokes append nodes; Ctrl+Z then a stroke forks with the old tail kept; redo returns
  via the left-branch hint; Clone inherits direction + anchor; global layer switch resets
  both windows; at-the-end auto-follow; scrolled-away pin holds through removals; removing
  nodes keeps pinned windows consistent without jumping to the end; clone X removes it.
- **Owner-checks:** `cargo run` on Windows — draw pencil strokes, Ctrl+Z/Y, Clone, layer
  switch, direction toggle, debug "−"; confirm the scroll behavior feels right.
  `src/app/tree_window.rs` is 607 lines — OVER the soft 500 guard; propose splitting the
  graph painter into `src/app/tree_window/paint.rs` in a later task (needs owner's OK).
- **Commit title:** `Add visual History Tree windows with pseudo-layers, clones and anchored scrolling; move History window to bottom center`

### 2026-11-11 — `Tooling:` Rust pinned via rust-toolchain.toml; unoptimized `gates` profile for gate runs — owner request

- **What:** new `rust-toolchain.toml` (channel 1.99.1, minimal + clippy/rustfmt) — rustup installs the exact compiler on the first cargo command in the repo, so every machine and agent session builds with the same toolchain; new `[profile.gates]` in `Cargo.toml` (inherits dev; opt-level 0, no debuginfo, no incremental, dependencies included) — gate runs skip the egui-template dep optimization that pure-logic tests never use; `verify.sh` clippy/test now run `--profile gates`; AGENTS.md (Commands + Repo facts), SPEC §8 and README updated in the same edit. CI untouched (needs the owner's OK) — it keeps the full optimized dev lane as the independent full-profile check. GUI dev lane unchanged.
- **Files:** new `rust-toolchain.toml`; `Cargo.toml`, `scripts/verify.sh`, `AGENTS.md`, `SPEC.md`, `README.md`, `PROGRESS.md`.
- **Verified:** cold start in the agent sandbox (empty `target/`, 2 cores): `cargo fmt --check` 0.1s; `cargo clippy --profile gates --all-targets -- -D warnings` clean — 1m24s; `cargo test --profile gates` 49 green — 1m42s; gate total ~3m (was ~12m45s on the same box with the default profile). Then `bash scripts/verify.sh` — ALL GATES GREEN (rules 0 hard violations; warm rerun ~5s).
- **Owner-checks:** one `cargo run` on Windows (dev lane untouched); the next CI run after push — the workflow installs 1.99.1 explicitly, which matches the new pin; `rust-toolchain.toml` is new to the repo.
- **Commit title:** `Pin Rust 1.99.1 via rust-toolchain.toml; add unoptimized gates profile for cold-start test runs`

### 2026-11-11 — `UX-fix:` History/Layers under §3.11; Tools 40/60 first open; shadows off — owner request (3 items)
- **Commit title:** `Place History/Layers windows per §3.11; lift Tools first open; drop window shadows`
- **What:** (1) History and Layers now follow the SAME §3.11 placement as
  Tools/Palette — drop-time 2rem edge anchoring (at drag end only, never pulled
  flush) and per-axis resize repositioning; their first-open anchors are
  unchanged (`history_placement`/`layers_placement` added to `App`). (2) The
  Tools window's first open is a bit ABOVE center: 40% of the FREE vertical
  space above / 60% below (owner: "40% of the gap to the top edge,
  60% to the bottom"). A pivot + `default_pos` cannot express this (the auto-sized height is
  unknown before the first layout), so the exact split is a ONE-SHOT fix on the
  first frame — `TOOLS_FIRST_OPEN_RATIO` + `first_open_ratio_pos` in
  placement.rs, persisted via the same `set_window_pos` path as §3.11; §3.11
  takes over right after, reopening the window never re-fires it. (3) Window
  drop shadows are OFF app-wide: `visuals.window_shadow = Shadow::NONE` in
  `App::new`, both themes, every `egui::Window` (dialogs included); popup/menu
  shadows deliberately untouched. Overrides §6's shadow item — recorded in SPEC
  §3.11; SPEC §3.2/§7.1/§7.14 + AGENTS.md repo facts updated in the same edit.
- **Files:** `src/app/placement.rs` (+ pure `first_open_ratio_pos`, 1 test),
  `src/app/panels.rs` (placement glue for both windows), `src/app.rs` (two
  placement fields, Tools ratio, shadow style), `src/app/windows.rs` (comment);
  docs: `SPEC.md`, `AGENTS.md`, `PROGRESS.md`.
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN: rules.sh (0 hard
  violations, the same 5 known expect() NOTEs, size guard OK), fmt clean,
  clippy `-D warnings` clean, `cargo test` 49 green (48 → 49: the 40/60 split
  test; Rust 1.99.1, Linux — toolchain installed fresh in this sandbox). No
  wasm check (no new `#[cfg]` branches, glue-only change).
- **Owner must check:** on Windows `cargo run` — (1) History/Layers magnetize
  at dropped edges and follow main-window resizes like Tools/Palette; (2) the
  Tools window opens at the ~40/60 split and keeps it through resizes; (3) no
  shadows under the floating windows/dialogs — the color-picker popup still
  has one (say the word to drop that too).
### 2026-11-11 — `CI:` machine rules job — scripts/rules.sh wired into CI and verify.sh — owner request
- **Commit title:** `Add scripts/rules.sh machine rules; run them in CI and verify.sh`
- **What:** the owner-approved "machine-readable rules" round. New `scripts/rules.sh` — the
  grep-level subset of AGENTS.md, no Rust toolchain needed: HARD (exit 1) = inline test
  modules (`mod tests {` in `src/`) and `unwrap()` anywhere in `src/` (tests included, per
  "Tests" rule 6); SOFT report-only = `expect()` outside test files (each hit must stay off
  user-data paths — the 5 existing ones are wasm boot + one internal invariant) and the
  500-line file-size guard (moved here from verify.sh, single source of truth).
  `.github/workflows/ci.yml` gained a fast `rules` job (checkout + the script, no toolchain
  install) next to `native`. `scripts/verify.sh` now runs rules.sh first, so the local gate
  fails before cargo even starts. Docs updated: AGENTS.md (Commands, Repo facts),
  CONTRIBUTING.md (gates), PR template (checkbox).
- **Files:** new `scripts/rules.sh`; `scripts/verify.sh`, `.github/workflows/ci.yml`,
  `AGENTS.md`, `CONTRIBUTING.md`, `.github/pull_request_template.md`, `PROGRESS.md`.
- **Verified:** `bash scripts/rules.sh` green in this sandbox on the pushed master (0 hard
  violations; 5 expect() NOTEs; size guard OK); negative tests — an injected `.unwrap()` in
  a tests.rs and an injected `mod tests {` in canvas.rs both fail with exit 1, `unwrap_or`
  does not match, an injected 501-line file reports OVER GUARD but exits 0; ci.yml parsed
  with python yaml.safe_load. No Rust code touched — cargo gates unchanged; the stamp below
  stays at its last real run (and the FIRST CI run for `0188c52` came back success).
- **Owner must check:** the two green jobs (rules + native) in the next Actions run after
  pushing this; skim the 5 expect() NOTE lines — they are the tolerated exceptions.
### 2026-11-11 — `CI+Docs:` CI workflow, CONTRIBUTING.md + PR template, doc trees removed, trunk pinned — owner request
- **Commit title:** `Add CI (fmt/clippy/test), CONTRIBUTING.md and PR rules; drop doc file trees; pin trunk 0.22.1`
- **What:** per the owner's request: (1) `.github/workflows/ci.yml` — the done-gate
  (fmt/clippy/test) on every push to `master` and every PR, Rust pinned 1.99.1; wasm job
  deliberately postponed by the owner. (2) `CONTRIBUTING.md` for outsiders +
  `.github/pull_request_template.md` enforcing ONE logical change per non-owner PR (review
  target: an LLM reviewer; the owner pushes directly). (3) File trees removed from AGENTS.md
  and SPEC §2 (owner decision: the filesystem is the source of truth; rules kept as prose).
  (4) Trunk pinned to 0.22.1 in README/SPEC §8/AGENTS, removal condition for
  `data-wasm-opt-params` written into `web/index.html`, PERF P9 added. (5) README: fixed the
  truncated last sentence and the stale `index.html` path; added the Contributing pointer.
- **Files:** new `.github/workflows/ci.yml`, `.github/pull_request_template.md`,
  `CONTRIBUTING.md`; `AGENTS.md`, `SPEC.md`, `README.md`, `PERF.md`, `PROGRESS.md`,
  `web/index.html`.
- **Verified:** docs/config-only batch (AGENTS.md "Commands": cargo check is enough), but cargo
  is not installed in this sandbox, so NO Rust gate was re-run here — the stamp below stays at
  its last real run; `ci.yml` parsed with python yaml.safe_load; delivery byte-compared per
  "Delivery ritual". The FIRST PUSH runs the new CI — that is the independent verification.
- **Owner must check:** the first Actions run after pushing (repo → Actions tab, ~3–5 min);
  CONTRIBUTING.md reads correctly for a human contributor; P3/P6 decisions still pending.
### 2026-11-10 — `PR:` rebased on master; new inline tests moved to `tests.rs`; PERF.md demoted to a reference
- **Commit title:** `Rebase PR onto master; move new inline tests to tests.rs; make PERF.md a reference backlog`
- **What:** rebased the open PR onto current `master` (WASD/0.5 rem first-open gaps, six
  tools/panels, reading routes/delivery ritual, 2026-11-10 UX fixes) and resolved the conflicts:
  `AGENTS.md` keeps master's reading routes / delivery ritual / commit-title rules **plus** the
  "Tests — separate files" section and the project-layout tree; `PROGRESS.md` keeps master's
  entries. Converted the new upstream inline tests: `tools.rs` 16 tests → `tools/tests.rs` (+2 of
  ours = 18), `text.rs` 3 → new `text/tests.rs`, `history.rs` 2 `ActionLog` tests →
  `history/tests.rs`. `tools.rs` dropped 679 → 429 lines, so the proposed `raster.rs` split is
  retired. `PERF.md` no longer tells the agent to start on its own — it is a reference backlog the
  owner picks from. Review item ".gitignore lacks dist/" was a false positive: `/dist` was already
  ignored (verified with `git check-ignore`).
- **Files:** `AGENTS.md`, `PROGRESS.md`, `PERF.md`, `web/index.html`, `SPEC.md`; `src/tools.rs`,
  `src/history.rs`, `src/text.rs` + `src/{tools,history,text}/tests.rs`.
- **Verified:** `bash scripts/verify.sh` — ALL GATES GREEN (fmt/clippy clean, `cargo test` 48 green,
  file-size guard OK); `cargo check --target wasm32-unknown-unknown`; `trunk build --release` → `dist/`.
- **Owner must check:** interactive web pass (real-mouse draw/zoom/pan, Open/Save); decide on
  `PERF.md` P3 (region undo) and P6 (web budgets).
### 2026-11-09 — `Docs:` README.md added (build & run for humans) — owner request
- **What:** new `README.md` in English, deliberately MINIMAL per the owner's instruction: it contains ONLY how to build and run the app for the three supported targets — Windows (`cargo run`, `cargo build --release`), NixOS/Linux (`nix build` / `nix run` / `nix develop`, flake enablement one-liner, `WINIT_UNIX_BACKEND` override, non-NixOS distros welcome) and Web/WASM (wasm32 target, `trunk serve`, `trunk build --release` → `dist/`, one example of serving it). No feature descriptions, no changelog. The fact that README.md is the HUMAN-facing document (agents read AGENTS.md/SPEC.md instead) is recorded in AGENTS.md ("Repo facts") and SPEC §8, with a keep-in-sync rule when commands change.
- **Files:** new `README.md`; `AGENTS.md` (README audience bullet), `SPEC.md` (§8 pointer + note that Linux builds go through `flake.nix` since 2026-11-09).
- **Verified:** documentation-only change — no code touched; commands cross-checked against SPEC §8, `flake.nix` and `index.html` (trunk entry).
- **Owner must check:** the three command blocks read correctly on Windows PowerShell vs bash; nothing else.
### 2026-11-09 — `Docs:` `PERF.md` — RAM / build-speed backlog + first release-build measurement
- **What:** new `PERF.md` (design note, not part of the spec) collects everything about memory and
  build cost: (1) a table of where RAM goes for 800×600 / 2000×1500 / 4096×4096 (pixmap + texture +
  mips + full-snapshot history) and the wasm "heap never shrinks" caveat with the transient spikes
  (resize, open, undo); (2) a ranked backlog — A. region-based undo instead of full snapshots
  (10–100× less history, no full-canvas memcpy per stroke; needs a SPEC §3.6 decision), B. mipmaps
  only at zoom < 100 % (`egui_glow` regenerates the whole mip chain on every `set_partial` —
  `painter.rs:632`), C. `into_rgba8()` + no intermediate copy on open, D. wasm-only eframe features
  (drop `accesskit`/`system_fonts`), release log level, wasm-opt (§6 exception), `panic=abort`,
  E. canvas/history budgets on web, F. micro-optimizations; (3) build-time options (thin LTO, codegen
  units, opt-level) with the measured baseline; (4) measurement recipes for browser + native.
  **First release measurement** on this Linux box (24 threads; `jobs = 8` and `-C target-cpu=native`
  come from the owner's global `~/.cargo/config.toml`): cold `cargo build --release` **243 s**,
  one-file relink after `touch src/main.rs` **160 s**, no-op **6 s**, stripped binary **14.1 MiB**.
  No application code changed.
- **Files:** new `PERF.md`; the layout trees in `AGENTS.md` and `SPEC.md` §2 now list it.
- **Verified:** the three build timings above (Linux, Rust 1.99.1); `cargo check` green;
  `cargo fmt --check` green (no Rust changes).
- **Owner must check:** read `PERF.md`, pick what to implement and confirm the two decisions it
  needs — region undo (SPEC §3.6 rewrite) and the wasm-opt exception to SPEC §6. Nothing in the
  app behaves differently.

### 2026-11-10 — `Docs:` fixed artifact names `russet.zip`/`russet.patch`; commit title last in reply — owner request
- **Commit title:** `Fix delivery artifact names; require commit title as the reply's last line`
- **What:** delivery ritual hardened per owner request: the zip artifact is ALWAYS named
  `russet.zip` and the patch ALWAYS `russet.patch` (stable names across sessions, the new
  round overwrites the old files); the commit title is now stated BOTH in the log entry AND
  as the very last line of the chat reply, so it is always findable and copyable. No
  app-behavior change.
- **Files:** `AGENTS.md` (delivery ritual fixed names, commit-title rule), `PROGRESS.md`
  (this entry); the delivered artifact renamed to `russet.zip`.
- **Verified:** documentation-only change — no code touched; zip rebuilt and byte-compared
  with the working tree (unpack == tree), sha256 in the chat reply.
- **Owner must check:** nothing to run — docs and delivery naming only.

### 2026-11-10 — `Tooling:` delivery ritual, reading routes, verify.sh, log discipline — owner request
- **Commit title:** `Add delivery ritual, reading routes, verify.sh and PROGRESS log discipline`
- **What:** agent-workflow improvements, no app-behavior change. AGENTS.md: task-type →
  reading-route table replaces the blanket "read §4–§7" rule; delivery ritual (patch+zip
  always prepared together, patch only when `.git` is present, zip never contains `.git`,
  byte-compare + sha256 before delivery); log-entry budget ≤ ~20 lines with a durable-fact
  funnel (quirks → AGENTS.md, laws → SPEC, facts → docstrings); Log compaction to
  `PROGRESS-archive.md`; `scripts/verify.sh` as the done gate. This round itself ran
  WITHOUT `.git` (sandbox recycle; tree restored from the previous zip), so per the new
  ritual there is NO patch — the zip is the only artifact.
- **Files:** `AGENTS.md` (routes, ritual, log discipline, Commands), `PROGRESS.md` (intro,
  verification stamp, Log trimmed to the two 2026-11-10 entries), new `PROGRESS-archive.md`
  (nine entries of 2026-11-06/09 moved verbatim), new `scripts/verify.sh`.
- **Verified:** `bash scripts/verify.sh` — all gates green, 43 tests (see the verification
  stamp); delivery: unpacked zip byte-compared with the working tree, checksums in the chat
  reply.
- **Owner must check:** nothing to run — docs and agent tooling only.

### 2026-11-10 — `UX-fix:` preview/commit fidelity, Shape outline+fill, window nudges — owner request (6 items)
- **Commit title:** `Fix line/ellipse preview fidelity; Shape outline+fill; window nudges`
- **What:** six owner-requested corrections to the previous patch, found on
  the first Windows run.
  1. **History window** first-open position: it sat over the menu strip
     (`content_rect()` is the FULL viewport incl. the menu bar — verified in
     the egui 0.37 source). It is now anchored exactly 0.5rem BELOW the
     "File Edit Canvas View Help" bar: the top edge = central-panel top
     (`last_panel_rect`, whose top IS the menu bar's bottom because the
     no_frame central panel has zero margin) + 0.5rem, still 0.5rem from the
     right edge.
  2. **Layers window** first-open position lifted by 1.75rem: its bottom now
     sits 0.5rem + 1.75rem = 2.25rem above the window bottom (new constant
     `placement::LAYERS_FIRST_OPEN_LIFT`), so the zoom % label in the
     canvas's bottom-right corner stays readable.
  3. **Tools-window hints** wrapped into short lines: the Text hint is two
     weak lines, and the same was done for the Curve hint (identical
     problem — one long line stretched the auto-sized window).
  4. **Ellipse outline preview fixed.** Root cause: egui's `EllipseShape`
     strokes OUTSIDE the path (`PathStroke::outside()`, verified in epaint
     0.37), while the commit strokes the tiny-skia oval CENTERED — the
     preview ring was bigger than the committed ring. The preview now uses
     a closed `PathShape` (smooth polygon, ~3 pt chords) whose plain stroke
     kind is Middle = centered, so preview and commit agree in both Fill
     and Outline modes. Degenerate (click-without-drag) previews draw
     nothing, matching the commit.
  5. **Shape tool got a second checkbox "Outline"** next to "Fill": the
     primary color paints the outline, the secondary the fill (button
     choice no longer changes shape colors), both may be on at once (fill
     under the stroke). At least one always stays on: unchecking Fill
     re-checks Outline, unchecking Outline re-checks Fill (owner rule), so
     the tool can never draw nothing. `rasterize_shape` now takes
     `outline: Option<Color32>, fill: Option<Color32>` and applies fill
     first, stroke on top; `ToolState` gained `shape_outline` (default:
     outline on, fill off — same feel as before). Rectangle gets the same
     two options (the checkboxes are per-tool state).
  6. **Round caps in line previews:** egui line ends are flat (verified in
     epaint — "no option to add a circular end"), while the commit uses
     `LineCap::Round`. The Straight-line and Curve-polyline previews now
     draw filled circles (radius = stroke width / 2) at both endpoints —
     always, at least until the owner gets a cap choice; a click-without-
     drag now previews the same round dot the commit draws.
- **Files:** `src/tools.rs` (shape_outline, rasterize_shape signature, 2 new
  tests), `src/app/preview.rs` (Drag outline/fill, PathShape ellipse,
  round-cap circles), `src/app/windows.rs` (Outline checkbox + exclusivity,
  hint wrapping), `src/app/panels.rs` (History/Layers first-open anchors),
  `src/app/placement.rs` (LAYERS_FIRST_OPEN_LIFT); docs: AGENTS.md (commit-
  title rule), PROGRESS.md (this entry).
- **Verified:** `cargo fmt --check`, `cargo check`, `cargo clippy --all-targets
  -- -D warnings`, `cargo test` — all green, **43 tests** (41 → 43:
  fill+outline combined, outline+fill-both-None; Rust 1.99.1, Linux). No
  app build, no release build (owner runs those); wasm untouched (no new
  `#[cfg]` branches).
- **Owner must check:** on Windows `cargo run` — (1) History opens below the
  menu bar with a 0.5rem gap; (2) Layers no longer covers the zoom %;
  (3) Text/Curve hints are narrow, the Tools window stays compact; (4)
  Ellipse outline: preview radius == committed radius now, with Fill and
  with Outline+Fill combined; (5) unchecking Fill/Outline never leaves both
  off; outline takes the primary color, fill the secondary; (6) line and
  curve previews have round caps identical to the committed line.

### 2026-11-10 — `Features:` Eyedropper, Line/Curve, Shape, Text, History log, Layers placeholder — owner request (6 items)
- **What:** six owner-requested additions, all deliberately simple first
  iterations ("keep it simple") that the owner will rework later. This work was
  explicitly ordered by the owner, overriding the §6 out-of-scope list
  (recorded as an owner exception in SPEC §6).
  1. **Eyedropper (I)** — pressing on the canvas samples the pixel under
     the pointer into the Primary (LMB) or Secondary (RMB) well and keeps
     sampling while the button is held (Paint.NET-style). Never touches the
     canvas or the history. Pixel demultiplication handled (premultiplied
     `Pixmap` → straight-alpha `Color32`).
  2. **Line/Curve (L)** — one tool, two modes (Tools window selector):
     *Straight*: press–drag–release with a translucent on-canvas preview,
     committed on release; *Curve*: click to add polyline vertices, rubber
     band to the cursor, Enter / double-click / RMB commits, Esc cancels,
     Backspace removes the last vertex. Preview never touches the `Pixmap`
     — a cancelled gesture leaves no history snapshot.
  3. **Shape (U)** — Rectangle / Ellipse selector + "Fill" checkbox in the
     Tools window; drag with preview, committed on release; Esc cancels.
     Outline width = the Size slider; LMB/RMB pick primary/secondary like
     every other tool.
  4. **Text (T)** — a click on the canvas places an anchor and opens a
     small "Text" window (font-size slider 8..=200 + one-line field) next
     to it; the text renders on-canvas live via egui's own layout engine;
     Enter / "Place" commits, Esc / "Cancel" / a new click re-anchors.
     Commit rasterizes the galley through egui's font atlas into the
     `Pixmap` (new `src/text.rs`) — no new dependencies, committed pixels
     match the preview, font size is in canvas pixels (zoom/DPI
     independent).
  5. **History window** — read-only, non-clickable log of document actions
     (strokes per tool, Line, Curve, Rectangle, Ellipse, Text, Undo, Redo,
     New/Opened/Resized), newest first, capped at 200 entries with
     monotonically increasing ids (`ActionLog` in `history.rs`). Reopen
     via View → History. Interactive undo-to-state will replace it later.
  6. **Layers window** — placeholder with exactly one row ("Background")
     showing a live 28×28 canvas thumbnail; nothing is interactive.
     Reopen via View → Layers.
  Behavior details: switching the tool cancels any pending gesture/text
  entry; New/Open/Resize also reset them and restart the log; Space-pan is
  blocked while a Line/Shape drag is in progress (same as freehand
  strokes); a degenerate polyline (single point) draws a round dot;
  perfectly horizontal/vertical polylines are nudged by a subpixel epsilon
  because tiny-skia rejects zero-height/width path bounds (found by the
  new tests). The brush cursor ring now also shows for Line/Shape; the
  four new tools show a crosshair cursor over the canvas.
- **Commit title:** `Add Eyedropper, Line/Curve, Shape, Text tools and History/Layers windows`
- **Files:** new `src/text.rs` (galley+atlas text rasterization),
  `src/app/preview.rs` (Line/Curve/Shape gestures + overlay + commits),
  `src/app/text_tool.rs` (Text input window + preview + commit),
  `src/app/panels.rs` (History + Layers windows); modified `src/tools.rs`
  (Tool variants, LineMode/ShapeKind, `rasterize_polyline`,
  `rasterize_shape`, `pick_color`, shared `blend_pixel`), `src/history.rs`
  (`ActionLog`), `src/app.rs` (tool dispatch, hotkeys I/L/U/T, View menu,
  logs, `last_tool` switch handling), `src/app/windows.rs` (7 tool
  buttons, Size slider enablement, Line mode + Shape kind/Fill selectors),
  `src/app/dialogs.rs` (resize log + gesture reset),
  `src/app/placement.rs` (`set_window_pos` now `pub(super)` for the Text
  window reposition), `src/app/camera.rs` (inverse `screen_pos`), and
  `src/main.rs` (`mod text;`). Docs: SPEC §3.9 + §6 exception, AGENTS.md
  module list.
- **Verified:** `cargo fmt --check`, `cargo check`, `cargo clippy
  --all-targets -- -D warnings`, `cargo test` — all green, **41 tests**
  (27 → 41: polyline/shape/pick/text/ActionLog tests; Rust 1.99.1,
  Linux). The wasm32 target is not installed in this sandbox and wasm
  checks stay deferred to the owner (per the 2026-11-09 M8-notes entry);
  the new code adds no `#[cfg]` branches. No release build (owner runs it).
- **Owner must check:** on Windows `cargo run` — (1) Eyedropper: pick with
  LMB/RMB, drag to sample continuously; (2) Line: Straight drag preview,
  then Curve clicks + Enter/Esc/Backspace; (3) Shape: rect/ellipse outline
  and Fill, Esc mid-drag; (4) Text: click → type → size slider → Enter,
  verify committed text matches the preview and stays sharp at 100%
  zoom; (5) History window lists every action, newest on top, and survives
  window open/close via View; (6) Layers window shows one Background row
  with a live thumbnail; (7) undo/redo still work for every new tool;
  (8) hotkeys I/L/U/T do not fire while typing in the Text window.

### 2026-11-10 — `UX+Build:` WASD panning, 0.5rem first-open gaps, flake de-warned — owner request (4 items)
- **What:** three code changes + the tests question answered in chat. (1) **`flake.nix`:** the deprecated `xorg.*` aliases in `runtimeLibs` were replaced with the new-style top-level attrs (`libx11`, `libxcursor`, `libxrandr`, `libxi`, `libxrender`, `libxext`, `libxcb`) — this removes the nixpkgs evaluation warnings; same libraries, same dlopen names, runtime behavior identical. (2) **First-open gaps:** Tools and Palette no longer sit flush — each keeps a 0.5rem (8 pt) gap from the edges: Tools 8 pt from the left edge (vertically centered), Palette 8 pt from the left AND bottom edges. `0.5 * REM` (REM = 16 pt; egui 0.37 has no rem API) lives in `app/placement.rs::FIRST_OPEN_GAP` next to the 2rem `WINDOW_SNAP_DISTANCE` (now `2.0 * REM`), applied to the `Window::default_pos` anchors in `app/windows.rs`; §3.11 treats the offset as an ordinary dropped gap (the free-axis gap-ratio preserves it even before the first drag). (3) **W/A/S/D panning:** a held key pans the viewport continuously — pure `key_pan_dir(w,a,s,d)` in `app/camera.rs` (diagonals normalized), speed `KEY_PAN_SPEED` = 600 pt/s (screen-space, owner-tuned) scaled by `stable_dt.min(0.1)` so a stalled frame cannot jump the canvas. `egui::Key` letters are PHYSICAL keys (egui-winit maps them from winit `PhysicalKey`), so it is layout-independent — the Russian typewriter layout's W/A/S/D keys included. Gated by `!egui_wants_keyboard_input()` like the hotkeys; while a pan key is held no stroke starts; explicit `request_repaint()` while keys are held so panning is smooth even without OS key repeat. (4) Docs synced: SPEC §3.2, §3.3, §3.4 (new "Pan — W/A/S/D" bullet), §3.9 table (new row), §7.1; AGENTS.md placement bullet.
- **Files:** `flake.nix`; `src/app/windows.rs`, `src/app/placement.rs` (REM / FIRST_OPEN_GAP consts), `src/app/camera.rs` (key pan, 2 new tests), `src/app.rs` (`KEY_PAN_SPEED`); docs: `SPEC.md`, `AGENTS.md`.
- **Verified:** `cargo fmt --check`, `cargo check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` — all green, 27 tests (25 + 2 new WASD direction/diagonal tests; Rust 1.99.1, Linux). Nix is still unavailable in the sandbox, so the flake itself is only desk-checked (attrs cross-checked against the nixpkgs rename: top-level `libx*`/`libxcb` are the non-deprecated forms).
- **Owner must check:** on Windows `cargo run` — Tools/Palette appear with a small 8 pt margin instead of flush; holding W/A/S/D pans the canvas (switch to the Russian layout and confirm its W/A/S/D keys do the same; typing in a dialog field must NOT pan); wheel/middle/Space panning unchanged. On a Nix machine — `nix build` (or `nix flake check`) must now run WITHOUT evaluation warnings.

### 2026-11-09 — `Docs:` README.md added (build & run for humans) — owner request
- **What:** new `README.md` in English, deliberately MINIMAL per the owner's instruction: it contains ONLY how to build and run the app for the three supported targets — Windows (`cargo run`, `cargo build --release`), NixOS/Linux (`nix build` / `nix run` / `nix develop`, flake enablement one-liner, `WINIT_UNIX_BACKEND` override, non-NixOS distros welcome) and Web/WASM (wasm32 target, `trunk serve`, `trunk build --release` → `dist/`, one example of serving it). No feature descriptions, no changelog. The fact that README.md is the HUMAN-facing document (agents read AGENTS.md/SPEC.md instead) is recorded in AGENTS.md ("Repo facts") and SPEC §8, with a keep-in-sync rule when commands change.
- **Files:** new `README.md`; `AGENTS.md` (README audience bullet), `SPEC.md` (§8 pointer + note that Linux builds go through `flake.nix` since 2026-11-09).
- **Verified:** documentation-only change — no code touched; commands cross-checked against SPEC §8, `flake.nix` and `index.html` (trunk entry).
- **Owner must check:** the three command blocks read correctly on Windows PowerShell vs bash; nothing else.

### 2026-11-09 — `Extras:` About window with platform label + flake.nix (Linux) — owner request
- **What:** two owner-requested additions. (1) A **Help → "About Russet"** menu item opens a small non-resizable window (name, version, one-line description, Close button) that states the platform the app runs on: `Wayland (Linux)`, `X11 (Linux)`, `Windows`, `macOS` or `Web (WASM)`, plus the renderer (OpenGL/WebGL via eframe glow). The Linux Wayland-vs-X11 check mirrors winit's own backend selection: `WINIT_UNIX_BACKEND` override first, then `WAYLAND_DISPLAY`/`WAYLAND_SOCKET` → Wayland, else `DISPLAY` → X11. Implemented with plain `cfg!()` macros (one code path compiles for all targets; no new `#[cfg]` attributes outside `main.rs`). (2) **`flake.nix`** builds the app on Linux (`nix build` / `nix run` / `nix develop`, x86_64+aarch64): `rustPlatform.buildRustPackage` against the existing `Cargo.lock`; only `fontconfig` is linked directly (egui system fonts), all other GUI libs (wayland, libxkbcommon, X11, GLX/EGL) are dlopen'd at runtime and provided via `wrapProgram` LD_LIBRARY_PATH, so one binary runs in Wayland and X11 sessions (force with `WINIT_UNIX_BACKEND=x11|wayland`). No new crate dependencies.
- **Files:** `src/main.rs` (`platform_label` / `renderer_label`), `src/app.rs` (`show_about` state, Help menu, dialog call), `src/app/dialogs.rs` (`about_dialog`), new `flake.nix`; docs synced: SPEC §3.1 (Help menu), §6 (owner exception for the flake), §7 (item 1 mentions Help; new item 20 About; Build renumbered to 21), AGENTS.md (platform-label + flake bullets).
- **Verified:** `cargo check` (baseline AND after the change), `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` — all green, 25 tests passed (Rust 1.99.1, Linux). The flake itself was NOT built here — the sandbox has no Nix; see below.
- **Owner must check:** on a Nix machine: `nix build && ./result/bin/russet` in a Wayland session (About must say `Wayland (Linux)`) and in an X11 session / `WINIT_UNIX_BACKEND=x11` (About must say `X11 (Linux)`); on Windows: Help → About Russet shows `Platform: Windows`; web build: `Platform: Web (WASM)`.

### 2026-11-09 — `UX-fix:` main-window min size is a fixed 500×400 (owner decision)
- **What:** the owner clarified the intent — the minimum window size is simply FIXED at
  500×400, not derived from the default (the previous 800×540 "~1.5x" interpretation is
  reverted). Process change recorded per owner's instruction: to save time, heavy checks
  (`cargo test` / `clippy` / `fmt`) are no longer run by default — see AGENTS.md "Commands";
  default verification is `cargo check` only.
- **Files:** `src/main.rs` (min inner size + comment), `SPEC.md` (§2.1 code quote, §7 item 1),
  `AGENTS.md` ("Commands" — new verification policy).
- **Verified:** `cargo check` — green. Tests/clippy/fmt skipped per the owner's
  time-saving instruction (policy above); the change is one constant.
- **Owner must check:** the window resizes down to 500×400 and no further (next `cargo run`).

### 2026-11-09 — `UX:` first-open positions for Tools/Palette + main-window min size
- **What:** on its first open the Tools window sits flush left, vertically centered in the
  main window (`Window::pivot(Align2::LEFT_CENTER)` + `default_pos(content_rect().left_center())`),
  and the Palette window sits flush in the bottom-left corner (`Align2::LEFT_BOTTOM` +
  `content_rect().left_bottom()`). `default_pos` is consumed only until the window has a
  stored area position, so the user's placement (§3.11) always wins afterwards; the free-axis
  gap-ratio formula preserves both layouts on resizes (ratios 0.5 and 1.0). Main-window min
  size lowered 600 → 540 so the window can shrink ~1.5x in BOTH axes (1200/800 = 1.5 exactly,
  800/540 ≈ 1.48 — whole "nice" numbers per owner's request).
- **Files:** `src/main.rs` (min inner size + comment), `src/app/windows.rs` (pivot +
  default_pos on both windows, module doc); docs synced: SPEC §2.1 code quote, §3.2, §3.3,
  §7 item 1, AGENTS.md placement bullet + a new egui `pivot`/`default_pos` quirk bullet.
- **Verified:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` — all green, 25 tests passed (2026-11-09).
- **Owner must check:** on Windows `cargo run` — Tools appears left-center, Palette
  bottom-left; the window shrinks down to 800×540 but no further; dragging the windows and
  resizing the main window still behaves per §3.11.

### 2026-11-09 — `refactor:` app.rs split into child modules (owner-approved)
- **What:** the 1634-line `app.rs` was split for agent readability, with `app.rs` kept as
  the orchestrator (struct `App`, frame flow, hotkeys, strokes, file glue, menu, canvas
  widget — ~690 lines, over the 500 guard by owner's decision). New child modules (they can
  access `App`'s private fields, so no `pub(crate)` churn; `main.rs` and its mod list are
  untouched): `app/camera.rs` — §3.4 viewport/zoom/pan + zoom tests; `app/dialogs.rs` —
  §3.7/§3.8 New/Resize/Discard/Error; `app/windows.rs` — §3.2/§3.3 Tools/Palette windows,
  color wells, stable window ids; `app/placement.rs` — §3.11 entirely, incl. all 12
  placement tests. Behavior unchanged.
- **Files:** `src/app.rs` rewritten (1634 → 684 lines), new `src/app/{camera,dialogs,windows,placement}.rs`;
  docs synced: SPEC §2 structure + §3.11 implementation notes, AGENTS.md module facts +
  placement bullet + owner-approved app.rs exception.
- **Verified:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` — all green, 25 tests passed (2026-11-09).
- **Owner must check:** nothing new — behavior must be identical; a `cargo run` smoke test
  (draw, zoom, dialogs, drag the floating windows) is enough.

### 2026-11-09 — `M4-rework:` floating-window magnetism switched to drop-point anchoring
- **What:** per owner feedback, the magnet no longer pulls a window flush to an edge and
  never moves a window during a drag. When a title-bar drag ends within 2rem of a
  main-window edge, that axis is anchored exactly where the user dropped the window (a gap
  of 0 happens only if the window was dropped flush); the dropped gap is preserved on later
  main-window resizes; the free axis keeps the gap-ratio placement; resizes never anchor,
  unanchor or pull anything flush.
- **Files:** `src/app.rs` (`anchor_axis` / `window_anchor` / `reposition_axis` /
  `reposition_window_pos`, tests rewritten), `SPEC.md` (§3.11, M4, pitfall 14,
  checklist item 14), `AGENTS.md` (placement bullet).
- **Verified:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test` — all green, 25 tests passed (re-run 2026-11-09).
- **Owner must check:** the new magnet feel via `cargo run` on Windows (drop a window near
  an edge → it stays where dropped; resize the main window → the dropped gap is kept).

### 2026-11-09 — `M8-notes:` wasm checks deferred by the owner
- **What:** the owner postponed ALL wasm/trunk verification until the native app is checked
  by hand on Windows; the agent must not run long wasm builds.
- **Owner must check (M8, on their machine):** `cargo check --target wasm32-unknown-unknown`,
  `trunk serve`, `trunk build --release`.

### 2026-11-06 — `M0–M7:` native application implemented from SPEC
- **What:** scaffold; 800×600 canvas with zoom/pan (Ctrl+wheel, Paint.NET-style steps,
  wheel pans); dirty-region texture updates; pencil/brush/eraser with snapshot history;
  top menu + floating "Tools"/"Palette" windows; native file I/O (New/Open/Save/Save As,
  rfd dialogs, unsaved-changes guard); undo/redo + the full hotkey table; Resize Canvas and
  New dialogs.
- **Files:** the whole `src/` tree per SPEC §2.
- **Verified:** `cargo check`, `cargo clippy -- -D warnings` (incl. `--all-targets`),
  `cargo test` — green (23 tests at that point).
- **Owner must check:** §7 checklist items 1–14 (Windows native).

---

## Log entries moved 2026-11-13 (compaction — the live Log keeps the newest 4)
### 2026-11-17 — `Feat:` Resize dialog modes — canvas anchor grid, image resample filters, per-layer resize nodes, bottom layer owns the canvas — owner request

- **What:** the owner's 4-point request (chat, 2026-11-17). (1) The dialog gained a MODE
  radio: "Canvas size" — the Paint.NET-style 3×3 painted-dot ANCHOR grid (center = floor:
  an odd crop takes the extra pixel left/top, an odd pad adds it right/bottom) — vs
  "Image size" — a resampling radio Nearest neighbor / Bilinear / Bicubic (default) /
  Lanczos3 via the PINNED `image` crate's `imageops` on PREMULTIPLIED bytes (no new deps,
  approval flow not needed) + a "Maintain aspect ratio" lock (the changed field drives the
  other along the canvas ratio). (2) EVERY layer's tree records ONE `resize` node — new
  `ActionKind::Resize` + `TreeNode::resize: Option<ResizeInfo>` (mode, the layer's
  from→to, anchor/filter); the tree row prints the summary, the dot hover explains it, the
  MCP `get_history_tree` dumps the struct — jumping back beyond the resize shows what it
  did to THAT layer. (3) SIZE MODEL: the BOTTOM layer owns the canvas size; other layers
  composite at (0,0) clipped (`composite` learned to clip — mixed sizes are legal);
  restores keep the node's NATIVE size (the 2026-11-13 crop/pad fit retired — F9 updated;
  a bottom-layer restore resizes the canvas with it). (4) Deleting the bottom layer:
  same-size successor = silent new base; different size = the "Canvas Size Source" dialog
  ("Keep canvas size" = top-left adaptation + its own resize node / "Use layer as base" =
  the canvas takes the size; no dismiss). New `layers/resize.rs` (anchor_offset,
  fit_copy_at, rescale, scaled_layer_size); OK on an unchanged size is a silent no-op;
  `fit_to_canvas` removed. SPEC §3.6/§3.7/§3.8/§6 exception/§7 item 11 rewritten.
- **Files:** `src/history_tree.rs`, `src/layers.rs`, `src/layers/resize.rs` (new),
  `src/layers/snapshot.rs`, `src/layers/composite.rs`, `src/app.rs`, `src/app/dialogs.rs`,
  `src/app/menu.rs`, `src/app/panels.rs`, `src/app/tree_window/paint.rs`,
  `src/app/mcp/tools/queries.rs`, `src/app/document.rs`, `src/canvas.rs` (unchanged),
  `SPEC.md`, `DEBTS-verification.md` (V28 born), `DEBTS-functional.md` (F9 update),
  `PROGRESS.md` (+ archive: the Wayland-CSD and Firefox-retune entries compacted verbatim).
- **Verified:** rules.sh HARD-green; fmt clean; clippy `-D warnings` clean default + mcp +
  diagnostics; `cargo test --profile gates` 111 default / 123 mcp / 111 diagnostics green
  (+12 new: the anchor table, crop/pad offsets, nearest ×2, ×1 identity, proportional
  rounding, per-layer resize nodes, undo/redo over a resize node, fit_bottom_to, the
  summaries, the aspect lock, record_resize); `cargo check --target wasm32-unknown-unknown`
  green; the headless MCP driver pass — ALL 3 scenarios green (15 checks) through the real
  gates-profile binary under Xvfb (the SANDBOX.md recipe). Delivery byte-compared as usual.
- **Owner-checks:** V28 born — the resize pass (Windows, optionally browser): anchors,
  filters, per-layer nodes + native-size jumps, the base-choice dialog branches.
- **Commit title:** `Add Resize modes (canvas anchor grid, image resample filters), per-layer resize nodes, bottom-layer canvas ownership`

### 2026-11-17 — Docs: V27 + V25 verified via chat → Resolved — owner request

- **What:** the owner verified both open checks in one pass ("checked V27, V25"):
  V27 — his local `trunk build --release` after the strip fix logs NO wasm-bindgen
  `target_features` warning and the release page passed the browser smoke (loads, draws,
  zoom/pan); V25 — the GNOME Wayland pass of the winit Adwaita CSD frame (title bar text
  follows New/Open/Save/dirty, double-click maximizes/restores, close/minimize work,
  light and dark shell themes look right). Both rows left the open table for the Resolved
  list in the same edit; no new checks born; no F-debt rode on them (V23/V24 closed and
  F13 paid 2026-11-16). Open after this edit: V26, V8; F12, F8, F9, F10, F3, F5.
- **Files:** `DEBTS-verification.md`, `PROGRESS.md`. Docs-only → cargo gates not re-run.
- **Verified:** rules.sh HARD-green before and after; delivery byte-compared as usual.
- **Owner-checks:** none born.
- **Commit title:** `docs: verify V27 V25 (release-strip rebuild, Wayland CSD pass)`

### 2026-11-13 — `Fix:` History Tree lanes: divergence-only forks, recency placement, shared connector exits, per-row labels — owner request

- **What:** five owner points from the live review. (1) A PLAIN UNDO no longer diverts
  the tail sideways: the main line is now root..head PLUS the redo chain beyond the head
  (the redo hint first, then always the first-created child — exactly what repeated redo
  visits), so the undone tail stays on lane 0 until the user really draws past the head.
  (2) Labels hug EACH row's dot — kind + node id ("pencil 7") on an opaque window-fill
  backdrop; the swatch follows the text width. (3) ALL connectors leaving one node exit
  at the same height — the parent dot's center line (the FORK_DROP_STEP stagger is gone;
  overlapping runs are fine by owner rule). (4) A branch takes the LOWEST lane free at
  its vertical range (fork parent's row..= tip), so a late fork below early branches
  reuses lane 1 instead of creeping right. (5) Branches are placed NEWEST first — newer
  forks hug the trunk, older stack right; a branch forked off a side branch is pinned
  right of its parent's lane (connectors never run backwards). Spans are per BRANCH now
  (lane reuse means two spans can share one lane number).
- **Files:** `src/history_tree.rs` (layout_layer rewrite + layer_layout for MCP),
  `src/history_tree/tests.rs` (recency expectations reworked, +5 tests),
  `src/app/tree_window.rs` (connector geometry, per-row labels + backdrop, content
  width from the widest row), PROGRESS.md.
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN — 69 tests default, 81 with
  `--features mcp` (soft notes: tree_window.rs 687 / history_tree.rs 600 lines over the
  500 guard — report-only). Headless MCP scenarios (scripts/mcp_smoke.py): plain undo →
  all lane 0; late fork reuses lane 1 ([0,1,0,0,1,0]); newest fork on lane 1
  ([0,2,2,1,0]). Xvfb screenshots download/tree_stage*.png reviewed.
- **Owner-checks:** `cargo run` — lane order + label look; "New at top" re-check (sign
  logic unchanged, not re-captured); tree_window.rs split still pending your OK.
- **Commit title:** `Rework History Tree lanes: divergence-only forks, recency placement, shared connector exits, per-row labels`

### 2026-11-13 — `Feat:` MCP `get_tree_layout` tool + feature-gated verify gates — owner request ("use MCP, extend it if it helps")

- **What:** (1) the 9th MCP tool `get_tree_layout` — dumps the LAYOUT the History Tree
  window renders (rows with lane/fork/head flags + one rail span per branch), so an
  agent asserts forks and lane placement over the wire; layer-arg parsing shared with
  get_history_tree. (2) verify.sh now also runs clippy+tests with `--features mcp` —
  the feature code compiled only on manual builds and could rot unseen. (3) NEW
  scripts/mcp_smoke.py — a ~100-line stdio client (initialize / tools/list /
  tools/call) with scenario assertions; NEW scripts/visual_driver.py — the Xvfb +
  ffmpeg screenshot scenario runner used for the tree checks above.
- **Files:** `src/app/mcp/tools.rs` (+tool, +declaration, tests 8→9), `scripts/verify.sh`
  (+2 gated steps), NEW `scripts/mcp_smoke.py`, NEW `scripts/visual_driver.py`.
- **Verified:** verify.sh ALL GATES GREEN; smoke client green against the real binary
  under Xvfb (9 tools, 9 scenario checks); default-tree `cargo tree` still has no
  serde_json (781 vs 786 tree lines with the feature).
- **Owner-checks:** keep the two python helpers in scripts/ or drop them; CI (ci.yml)
  does not run the mcp gates yet — say the word and they go there too.
- **Commit title:** `Add get_tree_layout MCP tool and gate the mcp feature in verify.sh`

### 2026-11-13 — `Tooling:` debt lists, PROGRESS budget check, baseline rule, CI mcp gates, scenario driver — owner request

- **What:** agentic-workflow round, zero app-behavior change. (1) NEW
  `DEBTS-verification.md` (12 open human checks, V1–V12) + `DEBTS-functional.md`
  (7 open debts F1–F7, 2 paid); AGENTS.md "Debts": the agent surfaces open
  items in ONE batched list at session start and task end and ASKS which are
  human-verified. (2) rules.sh reports PROGRESS.md size (~200 budget), Log
  size (~120), parked RESOLVED warnings and the live owner-check count —
  report-only reminder. (3) THIS compaction: 15 entries + 3 RESOLVED warnings
  → archive; Warnings is active-only. (4) Commands: BASELINE before edits =
  rules.sh + `cargo fmt --check` only — no compiling pre-checks (the tree
  always lands green). (5) CI `native` runs clippy+test with `--features mcp`
  (owner OK; verify.sh has gated the pair since 2026-11-13). (6)
  `visual_driver.py` rewritten: scenarios as data, assertions as text lines —
  layout via get_tree_layout, committed pixels via get_canvas_snapshot + PIL
  in canvas space; screenshots only with `--shots`. 3 scenarios, 14 checks,
  green under Xvfb.
- **Files:** NEW `DEBTS-verification.md`, `DEBTS-functional.md`;
  `scripts/rules.sh`, `scripts/visual_driver.py` (rewritten),
  `.github/workflows/ci.yml`, `AGENTS.md` (Debts section, baseline rule, CI),
  `PROGRESS.md` (compaction + entry), `PROGRESS-archive.md` (moves in).
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN — 69 tests default,
  81 with `--features mcp`; driver 14/14 checks green under Xvfb; ci.yml
  parsed with yaml.safe_load.
- **Owner-checks:** answer the batched debt questions (V1–V12, F-decisions) —
  first live run of the ask-don't-accumulate rule; skim the DEBTS wording.
- **Commit title:** `Add DEBTS files and PROGRESS budget check; baseline rule; CI mcp gates; scenario driver`

### 2026-11-18 — `Feat:` brush + pipette icons redrawn; equal Tools-grid gaps — owner request

- **What:** the owner tested the hardened gate on a real task (2026-11-18): (1) the BRUSH
  icon's chisel wedge read as a second pencil — redrawn as a classic round brush: a ROUND
  volumetric bristle belly (peak half-height 2.7 pt past the ferrule) split into light/dark
  facets for volume, a metal ferrule with two crimp ridges, the loaded paint tip kept;
  (2) the PIPETTE's all-rectangle stick read as a pen — redrawn as a classic eyedropper:
  a tapering glass cone with a blue liquid stripe (the tip full of the sample), a WIDER metal
  collar band, and a ROUND rubber bulb (a new `arc_pts` helper tessellates the round parts);
  `PIPETTE_TIP` and the cursor hotspot unchanged; (3) the Tools grid's horizontal gap was
  18 pt vs 6 pt vertical — ROOT CAUSE inside egui's own `grid.rs`: every column is floored
  at `interact_size.x` (40 pt), padding the 28 pt buttons with dead width; fixed with
  `.min_col_width(TOOL_BUTTON_PT)` — pixel-measured 6 pt = 6 pt after the fix; quirk
  recorded in AGENTS.md.
- **Files:** `src/app/tool_icons.rs` (draw_brush + draw_pipette redrawn, `arc_pts`, the glass
  widened so the outline doesn't eat it), `src/app/windows.rs` (`min_col_width`),
  `src/app/tool_icons/tests.rs` (the glass assert follows the new palette), `AGENTS.md`
  (Grid quirk), `PROGRESS.md` (compaction: the tool-icons entry moved to PROGRESS-archive.md;
  snapshot row + this entry + stamp).
- **Verified:** the design was iterated on rendered PNGs (256 px + real 24 px contact sheets),
  then the FULL hot gate: ALL GATES GREEN 14 s (156 default / 168 mcp, fmt + clippy
  `-D warnings` clean) — the FIRST gate run caught a real bug: the glass band was thinner
  than two outline half-widths, so zero opaque glass pixels survived and the glass test
  failed; fixed by widening the cone; headless visual driver ALL SCENARIOS GREEN + `--shots`,
  the Tools window re-measured pixel-exact after the fix (H 6 / V 6).
- **Owner-checks:** V35 born (the redrawn-icons look pass on Windows). Open: V35 (new), V34
  (the unoptimized-dev pass), V33 (About), V30 (parked), V8 (parked).
- **Commit title:** `Redraw brush + pipette icons; equal Tools-grid gaps (egui Grid interact_size quirk)`

### 2026-11-18 — `Tooling:` warm-up flag + session rules; debts-ask trimmed; V33 closed — owner request

- **What:** four owner orders (2026-11-18), one docs/tooling round, NO src/ change:
  (1) `sandbox_check.sh --warm` — after the usual probe it starts a DETACHED gates-lane warm-up
  (clippy + `cargo test --no-run --features mcp`: exactly the compile work verify.sh does, nothing
  EXECUTED — no test binary spawns, so the mcp stdin trap is impossible here even without the
  shield), a pid-file guard blocks double starts; the session-start rule now runs
  `sandbox_check.sh --warm` FIRST — the done-gate is hot when the task ends (in-sandbox
  compilation; the retired warm-target STORE stays retired); (2) AGENTS.md wasm-check economy:
  ad-hoc `cargo check --target wasm32-unknown-unknown` ONLY for web-facing changes — neither
  verify.sh nor CI runs wasm, so an unneeded run is pure lost minutes; (3) debts rule 7
  (AGENTS.md + DEBTS-verification.md): the batched ask lists ONLY the 4 newest open items,
  newest first — the files keep every open item; (4) V33 verified (owner: About checked on
  NixOS AND Windows).
- **Files:** `scripts/sandbox_check.sh` (--warm), `AGENTS.md` (session-start bullet, wasm
  bullet, Debts rule 7), `DEBTS-verification.md` (presenting bullet, V33 → verified, V33's
  source ref → archive), `TIMING.md` (cold warm-up row), `PROGRESS.md` (compaction: the About
  entry moved; snapshot row + this entry + stamp).
- **Verified:** live test on a truly cold lane (`rm -rf target/gates`): `--warm` returned in
  0.6 s with the background build compiling (log /tmp/russet_warm_build.log), a second `--warm`
  hit the guard ("already running, pid N"), and after the log's "finished" the same-session
  verify.sh ran HOT (this round's gate run below); rules.sh HARD-green; no src/ change — no
  wasm check (the new economy rule's first application).
- **Owner-checks:** V33 closed. Open after this edit: V35 (the icon look), V34 (the
  unoptimized-dev pass), V30 (parked), V8 (parked).
- **Commit title:** `Add sandbox_check --warm warm-up; AGENTS wasm-economy + debts-ask rules; close V33`

### 2026-11-18 — `Test:` permanent #[ignore] icon-dump; F16 rust-cache debt — owner request

- **What:** two owner orders (2026-11-18): (1) the icon contact sheet is now a PERMANENT ignored
  test `icons_dump_when_requested` in `app/tool_icons/tests.rs` — a plain `cargo test` (the
  done-gate) SKIPS it, run explicitly `cargo test --profile gates -- --ignored icons_dump`
  when redraw/adjusting an icon; it renders every tool at 256 px (design view) + the real
  24 px button size into /tmp/icon_dump/ (cleared first), BLACK raster so the monochrome
  icons (Line/Shape/Text take the raster color) stay legible; the icon-redraw loop's
  temporary dump test is no longer needed each time; (2) rust-cache recorded as F16 in
  DEBTS-functional.md (owner: not now — a possible improvement for when CI speed matters):
  one `Swatinem/rust-cache@v2` step after checkout, the mechanism, limits and the owner-gate
  written into the row; ci.yml untouched.
- **Files:** `src/app/tool_icons/tests.rs` (+ the ignored dump test), `DEBTS-functional.md`
  (F16 born), `PROGRESS.md` (compaction: the unoptimized-dev entry moved; snapshot row +
  this entry + stamp).
- **Verified:** the dump ran explicitly on a hot lane: 1 passed in 0.09 s, 14 PNGs (7 tools ×
  256/24 px) in /tmp/icon_dump/, PIL-checked 256×256 and 24×24; the plain gate SKIPS it —
  the test stages below count it as 1 ignored (156 default / 168 mcp passed, unchanged);
  rules.sh HARD-green.
- **Owner-checks:** none born (F16 is owner-gated work, not a human check). Open: V35 (the
  icon look), V34 (the unoptimized-dev pass), V30 (parked), V8 (parked).
- **Commit title:** `Add the permanent #[ignore] icon-dump test; record CI rust-cache as F16`
### 2026-11-18 — `Feat:` icons v2 + theme switcher (UI + MCP) + dump dir — owner request

- **What:** the owner VERIFIED V35 + V34 (chat) and ordered on top: (1) icon refinements —
  outlines 0.9 → 1.25 pt and THEME-AWARE (`outline_color` picks the rim from the text color's
  luminance: a LIGHT rim in the dark theme — the graphite + the brush's loaded tip no longer
  blend into the dark background); the pipette's collar is the classic WIDE band between glass
  and bulb with the bulb dominant (the slim collar read as a NEEDLE at 1.5rem); Line = a smooth
  S-curve of two quad arcs (the tool has curve mode); Shape's diamond → circle; Text = a
  serif-curved T plus a small lowercase t; (2) the THEME SWITCHER — a menu-bar button right of
  Help (Dark/Light/System radios; System = follow the OS, the startup default) through
  `App::apply_theme` → `ctx.set_theme` (egui's `ThemePreference` — `Theme` itself has no
  System/FollowSystem variant: an API quirk caught by the first compile, AGENTS.md); the Tool
  Log records it; the MCP `set_theme` tool (dark/light/system) runs the SAME path; SPEC §6
  drops "themes/appearance customization" from the out-of-scope list; (3) the ignored dump
  takes `RUSSET_ICON_DUMP_DIR` (a leading ~ expands to HOME/USERPROFILE) — README documents
  the ~/Pictures run (POSIX + PowerShell).
- **Files:** `src/app/tool_icons.rs` (outline_color/quad_pts + 5 redraws), `tool_icons/tests.rs`
  (+4 tests, dump dir), `src/app.rs` (theme field + apply_theme/theme_label), `src/app/menu.rs`
  (switcher), `mcp/tools.rs` + `edits.rs` + `tools/tests.rs` (set_theme), `README.md` (dump
  section), `SPEC.md` (§3.1 Theme, §3.2 icon v2, §6, §7 item 21), `AGENTS.md` (theme-API quirk),
  DEBTS (V35/V34 verified; V36/V37 born), PROGRESS (compaction: verify.sh entry → archive;
  snapshot + entry + stamp).
- **Verified:** the icons were iterated on dump contact sheets (4 rounds, dark + light rows +
  the real 24 px row); the new tests: the S's bends off the chord on BOTH sides, the 45° arc
  vs the empty old-diamond point, the serif hooks + small t, the theme-following rim; the dump
  live-ran with RUSSET_ICON_DUMP_DIR; `set_theme` MCP test (light / purple-error / system);
  FULL hot gate below (160 default / 173 mcp + 1 ignored); visual driver ALL SCENARIOS GREEN.
- **Owner-checks:** V36 (icons-v2 look, both themes) and V37 (theme switcher, three states)
  born. Open: V37, V36 (new), V30 (parked), V8 (parked).
- **Commit title:** `Icons v2: theme-aware rims, pipette collar, S-curve, circle, T+t; theme switcher in menu + MCP; dump dir param`

## Status-snapshot rows — compacted from PROGRESS.md 2026-12-10 (the ~200-line file budget; milestone rows stay in the snapshot)
| Extra: the Shape panel's icon buttons (owner 2026-11-20) | done — gates + driver + GUI probes green | the owner reviewed the V50 Save-dialog layout ("far better now") and reshaped the Shape tool's settings panel: the word radio and the Fill/Outline checkboxes became Tools-window-style ICON buttons — the KIND row (gray square / circle previews; tooltips carry the old words) and the MODE row after a group gap (Fill = the current kind SOLID, Outline = HOLLOW — the toggles re-render for the kind switch); the shared `icon_button` now draws both windows' buttons; the toggle invariant extracted into pure `toggled_fill`/`toggled_outline`; +7 tests (5 icons + 2 panel) over the split topics; V50 closed verified in chat, V51 born |
| Extra: the Shape panel's MODE radio over the tool's icon (owner 2026-11-20) | done — gates + driver + GUI probes green | the owner verified V51 and reshaped the MODE row: the two toggles (whose "both on" state hid behind a second click) became a THREE-way radio `ShapePaint` — Fill / Outline / the explicit Fill+Outline — whose three icons draw the Shape TOOL's emblem (solid / hollow / gray-under-the-rim), no longer the selected kind (the atlas key is pixels-per-point ALONE again); the old words stay as tooltips, the third reads "Fill + Outline"; wells/commit logic untouched (`rasterize_shape` always supported both); +4 net tests; V51 + V48 closed verified in chat, V52 born |
| Extra: the Shape tool's outline placement radio (owner 2026-11-20) | done — gates + driver + GUI probes green | the second THREE-way radio `ShapeOutline` (Outside / Centered / Inside — the outline band shifted half a stroke width outward/on/inside the drag's boundary, the clamp for tiny shapes, the dirty rect reaching the full width beyond); the panel's THIRD group row of corner icons (square's corner + gray fill quadrant + click dot + the outline bands, kind-independent, tooltips carry the words); the preview matches all three modes; V52 closed verified in chat ("Excellent"), V53 born |
| Extra: PROBLEMS.md (the write-only agent-friction log) + the Shape panel's spacing pass (owner 2026-11-20) | done — gates + driver + GUI pixel probe green | two owner requests in one session: (1) PROBLEMS.md born — every agent problem logged raw at the top, the file is NOT read until the owner says so (the AGENTS.md rule + abstract template + the first entry: the false warm-up verdict); (2) the Shape panel's buttons sit EXACTLY the Tools window's grid gap apart horizontally (`TOOL_GRID_GAP` 6 pt via `item_spacing.x`) and the rows a step further apart vertically (12 pt = 3 + `SHAPE_GROUP_GAP` 9); pixel-measured on the Xvfb screenshots: in-row 6 px == the Tools grid's own 6 px on the SAME shot, rows 12 px apart; V54 born |
| Extra: PROBLEMS.md v2 (the pure log written only by scripts/log_problem.sh) + the Line panel's icon-button pass (owner 2026-11-20) | done — gates + driver + GUI pixel probe green | two owner requests in one session: (1) PROBLEMS.md v2 — the file is LITERALLY a log (no header/template — they moved into the AGENTS.md section), entries go in ONLY through the new prepend-only `scripts/log_problem.sh` (byte-checks the old content survives; nothing deletable without the owner); (2) the owner verified V54 and reshaped the LINE panel the same way ("buttons like in Shape, the same in style and spacing, instead of the Mode radio"): ONE row of TWO icon buttons — Straight / Curve — drawing the Line TOOL's emblem (Curve pixel-for-pixel the tool's icon, Straight the same stroke unbent), the row exactly the grid gap apart (the pixel probe: the same 7-px-on-screen gap as the Tools grid and every Shape row on the SAME binary); the Curve hints stay; V54 closed verified in chat, V55 born |
| Extra: the Size block — label above, the narrowed slider, manual entry above 100 (owner 2026-11-20) | done — gates + driver + GUI pixel probe green | the owner verified V55 ("Excellent") with three follow-ups: the Shape AND Line panels (Brush/Eraser share the block, no gap — nothing below) get the "Size" label ABOVE the slider; the slider narrowed to the button grid's row width (`SIZE_SLIDER_W` 96 pt — egui's `Slider` takes its width ONLY from `spacing.slider_width` (`SliderCore::desired_size`; a container's max width cannot narrow it — the first `add_sized` attempt measured 100), so the block's scope pins it); right of the slider a click-to-type `DragValue` (1..=10 000 — a sanity guard, the owner set no ceiling) accepts sizes ABOVE 100 while the slider stays 1..=100, binding to a clamp COPY and writing back only when dragged (egui's default `SliderClamping::Always` clamps the bound value EVERY frame — a typed 250 would snap back; with the copy the thumb just pins at the right end); after the block a `SHAPE_GROUP_GAP` — the SAME 12-pt step as between the Shape panel's own rows ("the same height as between the buttons in Shape"); the probe measures the real screen: rail 96 px, the number box right of it (w 40, gap 6), rail center 22.5 px above the buttons, the label above; +3 tests (the new `windows/tests/size_block.rs` topic); V55 closed verified in chat, V56 born |
| Extra: the hand-over lists only the newest commit title (owner 2026-11-20) | done — docs only | the owner traced the AGENTS.md delivery ritual's "list every round's title" clause to a ONE-TIME request the agent mis-recorded as a standing rule ("it was a one-time request and the agent decided to record it as a standing rule") and had it fixed: the reply lists ONLY the newest delivery's title — one per reply (he records the older ones himself — "I record them myself anyway"); the title mechanism (the PROGRESS entry's `Commit title:` field + the reply's last line, backticks, rules.sh rule 6) unchanged; docs-only round (rules.sh + byte-compares only) |
| Extra: the manual-entry size reaches the drawing — bug fix (owner 2026-11-20) | done — gates + driver + probe green | the owner's report ("I enter size 200 manually and it still draws with a radius of 100") landed in the DRAW paths: all FOUR rasterizers (draw_segment, smooth, polyline, shape) still clamped the stroke width to the slider-era 1..=100, and the [ / ] hotkeys clamped tools.size itself — the UI accepted 200, every path drew 100; the ceiling is now `tools::MAX_STROKE_SIZE` = 10 000 (the entry box's own sanity bound, "not a design limit"), all clamps + the DragValue range use it, a typed 200 survives the bracket keys (→ 199); +5 pixel probes (`tools/tests/stroke_size.rs`) proving a 200-wide stroke covers what a 100-clamped one cannot; sizes ≤ 100 draw pixel-identical; V57 born |
| Extra: the Select tool — regions, copy/cut/paste/move, crop (owner 2026-11-20) | done — gates + driver + GUI probes green | ONE "Select (V)" button (the grid is 8 tools), the icon = the mode's mark (dashed square/blob), while active L-click cycles the mode forward / R-click backward (over `SelectMode::ALL` — ready for more kinds); the panel: the MODE row (Rect/Lasso) + the OPS row (Copy/Cut/Paste/Crop, grayed without a selection/clipboard; the Edit menu + Ctrl+C/X/V run the same ops); a plain drag replaces, Shift-drag adds, Alt-drag subtracts (rect AND lasso — the mask derives from the op list, so subtract cuts true holes); the ants = the crack-boundary loops of the mask (the true contour, holes, checkerboard corners) drawn under every tool; move = press inside the selection lifts the pixels (a full-layer backup) + the drag re-draws at the integer offset + ONE `move` node, Esc/pan/tool-switch restores; crop = `layers::crop_all` reusing the resize machinery's `fit_copy_at` (one `crop` node per layer, `CropInfo` in the tree rows) — the owner's "tie it to the resize"; the pure domain in `selection.rs`, the gestures/ops in `app/selection.rs`, the panel in `app/windows/select_panel.rs`; the clipboard is in-app and paste stamps immediately (F18); V58 born |
| Extra: the V58 fixes — the move ghost, the dead combos, the blot (owner 2026-11-20) | done — gates + driver + probes green | the owner's three findings fixed: (1) the move drag printed a GHOST every frame (the restore covered only the origin — the previous frame's stamp survived); now the restore covers origin ∪ last frame ∪ new position + the regression test (two redraws, the intermediate stamp vanishes); (2) Ctrl+C/X/V never fired — egui-winit's `clipboard_shortcuts` (ON by default) converts the combos into DEDICATED `Event::Copy/Cut/Paste` and swallows the Key events (issue #3653; matches PHYSICAL keys — non-Latin layouts work too); the handler consumes the dedicated events, the wants-keyboard guard keeps the Text-tool field its OS-text semantics + 2 tests (the events drive the ops; a bare Key event does not); (3) the lasso icon was circle-like — redrawn as an irregular round blot (6 anchors, varying radii, C1 midpoints, the same dashes); V59 born |
| Extra: the V59 fixes — clipboard_shortcuts OFF, the overlay move, the pan guard, the real blot (owner 2026-11-20) | done — gates + driver + probes green | (1) the egui-winit conversion is DISABLED (`NativeOptions::clipboard_shortcuts = false`, owner: "I disagree with the library's developers") — Ctrl+C/X/V arrive as plain Key events (logical-or-physical `key`, so non-Latin layouts still work); the dedicated events stay consumed as the WEB fallback (the browser's DOM copy/cut/paste — not flag-controlled) with a one-op-per-frame twin guard + 2 tests; (2) Ctrl+S / Ctrl+Shift+S no longer PAN on S: an accelerator modifier (Ctrl/⌘/Alt) suppresses the W/A/S/D pan (Shift stays allowed) + a test; (3) the move drag is an OVERLAY ELEMENT: the layer is written exactly TWICE (the erase at the lift, the stamp at the release), the drag rides a Foreground painter (the floating texture + the ants, whole-viewport clip, visible past the canvas bounds) + 3 tests (no-write-until-release, the live texture, the past-the-bounds geometry); (4) the lasso icon = five lobes + five deep waists, picked from rendered candidates (the pear is gone) |
| Extra: the V60 fixes — the off-canvas move clip + the AccessKit audit (owner 2026-11-20) | done — gates + driver + probes green | (1) a move that lands PARTIALLY off-canvas now CLIPS the selection to the canvas (`Selection::clip_to_canvas`: rects intersect, lassos Sutherland–Hodgman-clipped, fully-outside regions drop, an empty result deselects) — the op list was the only unclamped thing (the views always clamped), so the next move used to heal the full shape over destroyed pixels + 5 tests (the domain clip ×3, the owner's back-to-the-center scenario, the fully-off deselect); (2) the AccessKit/trim audit measured and parked (F19: accesskit ≈310/761 dep edges ~40%, the one-line disable switch, what breaks = only screen readers; system_fonts ≈126 edges ~16%; clipboard/wayland/x11/default_fonts stay) — NOTHING changed per the owner's "for now we are thinking" |
| Extra: the TESTING diameter-circle Shift rule for the Shape tool's Ellipse kind (owner 2026-11-21) | done — gates + driver + GUI probe green | with the Ellipse kind a Shift drag makes the two drag points the endpoints of the circle's DIAMETER (center = the segment's midpoint, the pure `app/preview.rs::diameter_rect`) instead of the corner-anchored proportional circle; behind the Shape panel's FOURTH group — the plain "Diameter circle (Shift)" checkbox, startup ON, shown ONLY for the Ellipse kind (the rectangle's row does not exist — no dead controls); the flag rides the gesture refreshed live (a mid-drag Shift/checkbox flip re-shapes the next frame's preview); the rectangle's Shift rule and the plain Shift-less ellipse untouched; +6 tests; the new probe `scripts/gui_diameter_check.sh` PROBE PASS (ON: ring center = the drag midpoint, both points on the ring, the center unpainted; OFF: the old square; the checkbox appears only after the Ellipse click); SANDBOX.md pitfall 11 (raw-Xvfb key events need `xdotool windowfocus` — no WM → no input focus); V62 born |
| Extra: the diameter drag's measurement guides (owner picked idea #3, 2026-11-21) | done — gates + driver + GUI probe green | while a diameter gesture is LIVE the overlay draws WHAT IS MEASURED on top of the shape: a thin DASHED chord between the two drag points (the gesture's outline color, dashes 4 / gaps 3) and a small white dot with a dark ring at the segment's midpoint (the center; the polyline vertex-handle marker style — visible on any canvas color); the pure `app/preview.rs::diameter_guides`, drawn only while the flag rides (Line/Rectangle never guide) and GONE at release (the commit rasterizes just the ellipse); +2 tests (every dash endpoint lies on the measured segment, the dot = the midpoint, a zero-length drag draws no dashes); the probe gained MID-DRAG screenshots (chord dashes at t=0.25/0.75 + the dot's ring at the midpoint with the box ON; no chord red and no dot leak with the box OFF) — PROBE PASS; V63 born |
| Extra: the Tools window's button order pass (owner 2026-11-21) | done — gates green; the visual probe/driver skipped per the owner's waiver | the canonical `app/tool_icons.rs::TOOLS` array reordered by two swaps — the Eyedropper ↔ the Select and the Text ↔ the Line — so the two-column grid (row-major over the array) now reads Pencil+Brush, Eraser+Eyedropper, Select+Text, Shape+Line; hotkeys, tooltips, the atlas and the panels untouched (every consumer is order-agnostic — the atlas looks icons up by position, the grid chunks the array); pinned by the new `tool_icons/tests/order.rs` test; SPEC §3.8's Select row updated (its "right after the paint trio" phrase is now historical); V64 born |
| Extra: the Outline-placement radios' icon redraw (owner 2026-11-21) | done — gates + driver green, the icon dump looked at | the Shape panel's three OUTLINE-PLACEMENT icons redrawn per the owner's recipe: the dot untouched ("leave the dot as it is"), the horizontal/vertical segments ~2.5× thicker (`OUTLINE_BAND_W` 2.6 → 6.5) and each segment's FAR end running past the icon's 24-pt edge (`OUTLINE_BAND_LEN` 11 → 17, the bitmap crop = the outline continues beyond the corner window); the modes still differ only by where the bands sit (outside / straddling / inside); the placement test's probe strips/box recomputed for the new band edges (the Outside-only strip left of Center's 6.75, the Inside-only right of 13.25, the straddle box clear of Outside's ≤10); verified visually on the icon dump at 256 px AND the real 24 px button size (all three distinct, the dot legible on every background); V65 born |
| Extra: the selection CLIPS every painting tool (owner 2026-11-21) | done — gates + driver + new probe green + wasm lane green | with an active selection every canvas-changing tool paints ONLY inside it, like the classic paint apps: the mask snapshots at each gesture's start (`App::selection_clip` — freehand keeps `stroke_clip`, the Line/Shape drags carry it in `PreviewState`, the Text builds at commit; the MCP pencil stroke clips the same way), the pencil filters its plots against the mask, the thick strokes rasterize onto a transparent bbox scratch through an integer translation (`tools.rs::paint_clipped`) and transfer via `selection.rs::stamp_masked` / `erase_masked_by` (the eraser marks its footprint; the scratch's alpha IS the erase strength — AA edges fade like the direct path within ±1 rounding), the text rasterizer skips masked glyph pixels; outside pixels stay byte-identical, the dirty rect shrinks to region ∩ mask bounds, no selection = the unchanged direct path; the live vector previews clip to the selection's cached bounds; +13 tests (`tools/tests/clip.rs` ×5 — the full-mask pixel-identity, the outside-untouched trio, the shape; `selection/tests.rs` ×3 — the transfer primitives; text ×1, app preview ×2, input ×2); the new probe `scripts/gui_selection_clip.sh` PROBE PASS (a rect selection + the `b` hotkey + two red strokes on one self-located canvas row: the crossing stroke's red STOPS at the edge x=728/edge 730, the drag endpoint 850 px); SANDBOX.md pitfall 12 (the git-checkout test-loss incident — restored from the delivery zip); V66 born |
| Extra: the five over-guard files split (owner 2026-11-21) | done — gates green, pure code motion | the owner ordered the splits for the five files past the ~500-line guard: tools.rs → tools/shapes.rs (241), tool_icons.rs → tool_icons/primitives.rs (180), tool_icons/draw.rs → draw/tools.rs (350) + draw/panels.rs (315), app/windows.rs → windows/settings_panel.rs (~460), app/preview.rs → preview/geometry.rs (63) + commit.rs (123) + overlay.rs (191) — every item moved verbatim by scripts/split_russet.py, roots re-export what bin code consumes, tests import from the owning module; selection.rs + app/selection.rs deferred by the owner, history_tree.rs stays owner-deferred; the post-split sizes: selection.rs 890 and app/selection.rs 647 are the ONLY remaining over-guard files (+ tools/tests.rs 503, report-only) |
| Extra: the native dialogs stop freezing the window — F21, variant A (owner pick 2026-11-21) | done — gates + wasm check + driver green | File ▸ Open (with its decode) and the Save dialog's folder pick (Browse… AND the Save-click fallback) run on a WORKER THREAD — the portal round-trip + `pollster::block_on` left the UI thread, GNOME no longer dims the window ("Not Responding" gone); ONE shared `file_io::FileTask` slot (both platforms, the web `AsyncFileDialog` rides it too) polled per frame (`document::poll_file_task`); the single-dialog guard (Open…/Browse… gray, no second chooser stacks); the Save-click fallback continues by itself when its pick answers (`save_after_folder_pick`); no task in flight = zero machinery; +4 tests; V67 born |
| Extra: file_io.rs split under the ~500-line guard (owner 2026-11-21) | done — gates + wasm green, pure code motion | the pixel/byte codecs (`pixmap_from_image`, `png_compression_type`, the two PNG encoders, the JPEG encoder) + the two encoder defaults moved VERBATIM into the new `src/file_io/codecs.rs` (the F21 round's approved proposal); the root keeps the task/types/dialog glue and re-exports what bin code consumes (the MCP `encode_png` gated by the feature like `save_image_to`); the tests import from the owning module; file_io.rs 606 → 495, codecs.rs 134; +1 stale comment fixed (`FOLDER_PICKING_SUPPORTED`'s doc claimed the web stub "returns `None`") |
| Extra: the History Tree rows go wordless for pencil, digitless for all (owner 2026-11-21) | done — gates + wasm + driver + new probe green, the icon dump and the tree screenshots looked at | the tree rows drop the node id EVERYWHERE ("pencil 7" → "pencil") and the PENCIL row draws the TOOL'S ICON — the same emblem the Tools button shows, from a SECOND, row-sized atlas (`tool_icons::TREE_ICON_PT` 12 pt, "the size of a capital letter or a bit bigger", the same `ensure` pass/key — a native small raster, not a downscaled 24 pt texture; the headless texture count 25 → 33); new tools join one row at a time; the digit removal EXPOSED a doubled kind word on crop rows ("crop crop …" — `CropInfo::summary` opens with "crop" itself, the id used to separate them) — the row now prints the summary alone; +4 tests (3 paint row-label/icon helpers in the new `paint/tests.rs`, 1 atlas row-size set); the new probe `scripts/gui_tree_icon_check.sh` PROBE PASS (two pencil drags: the rails' blue + the icon's warm-gold pixels on the screen's right side); V68 born |
| Extra: the `--atlas-test` diagnostic — a 1 px speckle edge on every atlas picture (owner 2026-11-21) | done — gates + wasm + driver green, the flagged screenshot looked at | the owner sees a gap between the icon pictures' edges and their emblems and wants to SEE it before deciding: the new boolean flag `--atlas-test` (§3.12, no value; `apply_to` → `App::atlas_test` → `ensure(…, debug_border)`) repaints every raster's outermost pixel ring with a STATIC black-and-white speckle (`tool_icons::paint_debug_border` — a per-pixel coordinate hash, replayed byte-identically on every rebuild, so no animation) — exactly ONE PHYSICAL pixel thick at any scale (the ring lives in the raster: ppp and the icon size cannot stretch it), applied to all five icon sets AND the pipette cursor's source raster, painted OVER the emblem on purpose; +1 test (the ring is opaque black/white only, BOTH colors present, the interior byte-identical, the repaint deterministic); the new shot script `scripts/gui_atlas_test_shot.sh` PASS (364 adjacent pure-black/pure-white pairs on screen); the measured insets it exists to expose: the 24 pt emblems leave 2–7 px of empty edge per side (the pencil 4/1/1/4 — the diagonal drawing), the 12 pt tree icons ≤3 px; V69 born |
| Extra: the History Tree row icons grow 12 → 16 pt, the row grows to fit (owner 2026-11-21) | done — gates + wasm + driver + probe green, the flagged before/after screenshots looked at | the rings made it visible: the first 12 pt row icons read "too small — there is still quite a lot of free space there". The measured reality (ppp 1): row 15 px, backdrop 13, icon 12 — a mere +1 pt would fit WITHOUT growing the row, so the row grows too: `TREE_ICON_PT` 12 → 16 and `row_height = max(text line, TREE_ICON_PT + 4)` (tree_window.rs) — one height for every row (~15 → 20 pt; pitch 18 → 23 px measured), so the emblem becomes the row's tallest element and the backdrop/swatch/hit/scroll math all follow the one value; the probe's warm-gold count 18 → 42 (2.3× the emblem pixels on screen); the 16 px dump's insets: pencil 2/1/1/2, Text 2/4/2/3 (~80% filled); the dump test's third size now rides `TREE_ICON_PT` (it was pinned 12); the tree probe passes extra launch args through (`… russet --atlas-test` — how this round's evidence was shot); +0 new tests (the row-size test and the counts ride the constant); docs: SPEC §3.6 + §3.12 example, AGENTS tool_icons clause, paint.rs/tool_icons.rs docs, the probe's header; V70 born |
| Extra: eframe `persistence` compiled in — saving deliberately NOTHING (owner 2026-11-23) | done — gates + wasm check + two headless storage probes green | the owner asked to enable the framework's persistence while saving as little as possible and to VERIFY what it writes: the feature is ON (Cargo.toml; the lock gains `ron`/`enumn`/`typeid` — three small pure-Rust crates), BOTH automatic channels OFF — `persist_window: false` (main.rs) and `App::persist_egui_memory() -> false` + an explicit empty `App::save` (app.rs, the future home of the first real persisted setting, e.g. the Mouse4/5 opt-in); the measured out-of-the-box content (what we just avoided): with the feature alone a 35-s headless session with a stroke wrote a 5 115-byte `app.ron` — the key `"window"` (OS-window geometry + scale factor) and the key `"egui"` (the WHOLE egui Memory: every floating-window position/pivot/z-order, collapse states, per-widget resize/scroll state, the theme preference, the input options); the shipped config: two 35-s sessions with strokes left the data dir EMPTY (only the startup-created folder remains — `~/.local/share/russet` / `%APPDATA%\Russet\data`, the feature's one unavoidable side effect); the restart probe shows the default layout unchanged; the web lane writes nothing to localStorage (the only writes are gated by the same two switches — eframe web source); +2 pinned tests (`app/tests.rs`: save_writes_nothing over a recording Storage, persist_egui_memory_is_off); docs: SPEC §1 persistence-policy paragraph, AGENTS.md quirk, mouse_side.rs doc; V74 born |
| Extra: only the Mouse4/Mouse5 choice persists + the Settings window (owner 2026-11-23) | done — gates + driver + the NEW storage probe green | the owner's two orders: "only the Mouse4/Mouse5 choice should persist" and a Settings item in the top panel opening a settings window with the choices described, the ONE dropdown with three options (ask / use / don't use — the wording ours, the meaning his). The mode is now the THREE-way persisted `MouseSideMode` (Ask = the startup default, Always, Never): the modal's Yes/No settle it PERMANENTLY (Yes → Always, No → Never), the ✕ still decides nothing, the dropdown re-opens the question at any time and closes an open modal when leaving Ask; a settled choice lands in the Tool Log. The NEW menu-bar menu **Settings** (after Theme, before Help — Help stays LAST, §3.1) carries ONE item "Settings…" opening the Settings window (SPEC §3.14, the About-window pattern: centered, non-resizable, ✕ + Close close it) — the strong setting label, the ComboBox dropdown (Ask every session / Use for Undo / Redo / Don't use), the CURRENT choice's live description + "The choice is saved between sessions."; new child module `app/settings_window.rs`. The storage (§1 policy): `App::save` writes EXACTLY ONE key `settings/mouse_side_buttons` = the plain string "always"/"never" (no serde — eframe does not re-export it; the zero-dependency hand encoding); choosing Ask back REMOVES the key and only when present (eframe's `remove_string` dirties the file unconditionally, `set_string` only on a value change), so an undecided user keeps a byte-empty storage — NO app.ron at all; `persist_window`/`persist_egui_memory` stay OFF; a missing/corrupt value loads as Ask; eframe calls `save` on its 30-s autosave (which fires from a FRAME — an idle app never saves) and at exit. +15 tests (mouse_side 12→21 split by topic into tests/{machine,persistence,app_routing}.rs per the 300-line guard; NEW app/settings_window/tests.rs ×3 — render + hidden + the log-once; app/tests.rs 2→5 — the save-hook writes exactly the one key, the Ask reset removes it, the startup load applies it); the NEW probe `scripts/gui_settings_check.sh` PASS (A: Yes → the autosave + the exit save write exactly one key "always"; B: restart undoes without re-asking; C: No → "never"; D: both buttons inert on Never; E: an untouched AND an unanswered-killed session write NOTHING; F: the Settings window opens); the visual driver ALL SCENARIOS GREEN; docs: SPEC §1/§3.1/§3.9/§3.14, AGENTS.md (quirk + module map), Cargo.toml comment; V75 born, V73 amended |

## Status-snapshot rows — compacted from PROGRESS.md 2026-11-19/20 (the ~200-line file budget; milestone rows stay in the snapshot)
| Extra: CLI launch args + owner-unconfirmed scenario markers (owner 2026-11-17) | done — gates green | native `--primary/--secondary/--tool/--canvas-size/--help` (`app/launch.rs`, parsed before the window opens; invalid values warn, defaults stay; wasm takes none); the 8 suite scenarios carry "NOT YET CONFIRMED" markers + a header ledger (the owner approves one by one); V29/V30 born |
| Extra: repo-wide English-only owner quotes (owner 2026-11-18) | done — docs only | every verbatim Russian owner quote across docs/scripts/comments translated to English (meaning kept); PROGRESS Log compacted — 2 entries moved to PROGRESS-archive.md |
| Extra: debt F14 — in-house windows later (owner 2026-11-18) | done — docs only | egui::Window → an in-house `egui::Area` frame recorded in DEBTS-functional.md from the owner's pros/cons chat review; owner-gated, no code touched |
| Extra: tool icon buttons + two-column grid (owner 2026-11-18) | done — gates green + visual driver | 1.5rem icon buttons via a cached tiny-skia atlas (`app/tool_icons.rs`), colored pencil/brush/eraser/pipette + mono line/shape/text through ONE pipeline, name+key hover tooltips, the pipette as the Eyedropper's canvas cursor; the two-column grid is debt F15; the driver screenshot caught the dead-texture trap (handles kept in the Atlas now — AGENTS.md quirks) |
| Extra: fully unoptimized dev profile (owner 2026-11-18) | done — cargo check green on the new lane | `[profile.dev]` opt-level 0 + no debuginfo, the `[profile.dev.package."*"] opt-level 2` dep override REMOVED (the "deps optimized once for responsive `cargo run`" policy retired — development is sandbox-only now, UI lag accepted); flake `russet-dev` already ran the unoptimized gates lane (untouched); SPEC §1 + AGENTS.md synced; owner visual pass = V34 |
| Extra: verify.sh hardening (owner 2026-11-18) | done — FULL gate green on a cold lane (191 s) | `exec </dev/null` closes stdin for the whole run (SANDBOX.md trap 10 fixed AT THE SOURCE — the mcp test stage exits in seconds instead of hanging); per-stage seconds + total printed (TIMING.md rows are copied now, not re-measured); cold-lane hint when `target/gates` is absent; the mcp pair stays UNCONDITIONAL (hot gate ≈ 15 s, zip sandboxes have no git, the gate never guesses) |
| Extra: brush + pipette icons redrawn + equal grid gaps (owner 2026-11-18) | done — hot gate 14 s + driver green | round volumetric bristle belly + crimped ferrule (the wedge read as a second pencil); tapering glass cone + round rubber bulb via a new `arc_pts` helper (the rectangle stick read as a pen); Tools-grid H-gap 18 pt → 6 pt = V-gap (egui Grid floors columns at `interact_size.x` 40 pt — `.min_col_width` fix, AGENTS.md quirk); tool_icons.rs 610 lines — the draw/atlas split proposed (owner-gated) |
| Extra: --warm warm-up + session rules; debts ask = 4 newest; V33 closed (owner 2026-11-18) | done — live cold-lane test + hot gate | `sandbox_check.sh --warm` = probe + detached gates-lane compile (clippy + test --no-run, nothing executed — the mcp stdin trap impossible) with a double-start pid guard; session start = `sandbox_check.sh --warm` FIRST; wasm ad-hoc checks only for web-facing changes; the batched debts ask lists only the 4 newest open items (AGENTS.md Debts rule 7) |
| Extra: permanent #[ignore] icon-dump + F16 rust-cache debt (owner 2026-11-18) | done — dump live-tested, gate skips it | `cargo test --profile gates -- --ignored icons_dump` = 14 PNGs (7 tools × 256/24 px) into /tmp/icon_dump, BLACK raster keeps the monochrome icons legible; plain gate = 156/168 passed + 1 ignored; rust-cache (`Swatinem/rust-cache@v2` after checkout) recorded as postponed F16 with the mechanism + limits written out, ci.yml untouched |
| Extra: icons v3 + Theme-button v2 (owner pass 2026-11-18) | done — contact sheet + FULL gate + driver | tool buttons keep the LIGHT-theme fills in both themes (`egui::Visuals::light()` in `windows.rs::tool_button`) → the outline is the ONE dark rim everywhere (v2 light rim reverted, tested); pipette glass = cylinder + cone only at the tip, wider collar ring; menu-bar button just "Theme" before Help (Help always last), System radio plain; MCP `set_theme` unchanged |
| Extra: icons v4 polish + title-bar-less Tools (owner pass 2026-11-18) | done — contact sheet + FULL gate | eraser rim dark plum (in the set's style); buttons' rest/hover fills dimmed −14/channel (selection stays bright); mono ink FIXED `TOOL_INK` gray 64 → icons fully theme-independent → atlas key = ppp only (the theme re-raster gone; the atlas test reworked: a theme switch uploads only egui's font atlas); Tools window `title_bar(false)` — id kept via `tools_window_id()`, drag falls back to Anywhere, close via View ▸ Tools; V37 verified, V36 → v4 re-check pending |
| Extra: Tools window v5 — the bar back, only the label hidden (owner pass 2026-11-18) | done — gate + driver + magnet check | `Window::new("")` + the explicit `tools_window_id()` renders the title bar WITHOUT the text (egui derives the Id from the title even when empty); `.open` plumbing restored (the ✕ is back); AGENTS quirk rewritten (the empty-title recipe); .gitignore keeps `__pycache__`/`*.pyc` out of the artifacts; V36 → v5 re-check pending |
| Extra: language rule → English-only whitelist (owner request 2026-11-18) | done — gate + deliver | the stamp's "Zero Cyrillic repo-wide" reworded: a language WHITELIST (English is the only written language), not a script blacklist — friendlier to readers of any writing system |


| Extra: About window + Nix | code written | Help → "About Russet" with Platform/Renderer lines; 2026-11-18: + "written in Rust" description + GitHub repo hyperlink; `flake.nix` for Linux (Wayland/X11) — `nix build` itself must be verified by the owner on a Nix machine |
| Extra: `tests.rs` layout + `PERF.md` (PR) | done (2026-11-10) | every module's tests live in `<module>/tests.rs`; `PERF.md` is a reference RAM/build-speed backlog, not an autonomous queue |
| Extra: README.md | done | English, build & run only (Windows / NixOS / Web); declared the human-facing doc in AGENTS.md + SPEC §8 |
| Extra: 6 tools/panels (owner 2026-11-10) | code written, tests green | Eyedropper (I), Line/Curve (L), Shape (U), Text (T), History log window, Layers placeholder window — see the log entries below; deliberately simple first iterations, followed by a UX-polish patch the same day (window positions, Shape outline+fill, preview fidelity) |
| Extra: CI + CONTRIBUTING.md + doc-tree removal (owner 2026-11-11) | done — first CI run GREEN (success for `0188c52`, GitHub Actions) | `.github/workflows/ci.yml` (native gate: fmt/clippy/test, Rust pinned 1.99.1; wasm job postponed by the owner); `CONTRIBUTING.md` + PR template for outsiders (one logical change per non-owner PR; the owner pushes directly); file trees removed from AGENTS.md and SPEC §2 — the filesystem is the source of truth; trunk pinned 0.22.1 everywhere, PERF P9 added |
| Extra: machine rules job (owner 2026-11-11) | code written, rules.sh tested in sandbox | new `scripts/rules.sh` — grep-level subset of AGENTS.md, single source of truth shared by verify.sh and CI: HARD (exit 1) = inline test modules + `unwrap()` anywhere in `src/`; SOFT report-only = `expect()` outside tests (5 known sites listed) + 500-line guard; CI gained a fast `rules` job (no Rust toolchain) |
| Extra: dependency approval flow (owner 2026-11-12) | done | AGENTS.md "Dependencies — approval flow" + SPEC §6 exception + CONTRIBUTING.md — the hard no-deps ban became propose → discuss → owner decides; no code touched |
| Extra: opt-in MCP server (owner 2026-11-12) | done — 10 tools behind `mcp` | default build byte-identical graph (no serde_json/threads); `get_tree_layout` + `add_layer` added 2026-11-13; verify.sh gates the feature |
| Extra: History Tree windows (owner 2026-11-12) | done — lanes reworked 2026-11-13 | divergence-only forks, recency lanes, shared connector exits, per-row labels; MCP-driven scenarios + Xvfb screenshots green |
| Extra: 500-guard splits (owner 2026-11-13) | done — pure code motion | `history_tree/layout.rs`, `tree_window/paint.rs`, `app/document.rs` + `menu.rs` + `input.rs`; app.rs 936 → ~440, every src file ≤ 500 |
| Extra: agent workflow v2 (owner 2026-11-13) | done | DEBTS-verification.md + DEBTS-functional.md debt lists; rules.sh PROGRESS budget check; baseline-before-edits rule; CI runs the mcp gates; visual_driver.py rewritten as the scenario runner |
| Extra: REAL layers + per-node PNG history (owner 2026-11-13) | done — gates green | pays F1+F4: interactive Layers window, per-layer git-style trees whose nodes carry full fast-PNG canvases, node-dot LEFT-click switching; SPEC §3.6 rewritten; GUI click-through = V13 (owner) |
| Extra: headless-GUI sandbox recipe (owner 2026-11-13) | done — driver all green headless | `SANDBOX.md` + `scripts/gui_recipe_test.sh`: raw Xvfb + two user-space .debs, no root; MCP `add_layer` added (10 tools); visual_driver.py 3/3 scenarios green in-sandbox; V13 narrowed to pointer feel |
| Extra: MCP tools split + commit-title ritual (owner 2026-11-13) | done — pure code motion | root `mcp/tools.rs` = the tool map (dispatch + declarations, 157); themed `tools/queries.rs` (200) + `tools/edits.rs` (177); rules.sh rule 6 prints the newest commit title (backticks kept) at every done-gate; AGENTS.md Delivery ritual requires it verbatim, backtick-wrapped, in the reply |
| Extra: UX round (owner 2026-11-13) | done — gates green | History window → Tool Log (list max height halved to 140 pt, 0.5rem entries, zero row spacing, bottom edge flush), Help item → About, dialog button rows per IBM/Apple/Google via shared `dialog_button_row`, Shape RMB-drag swaps the color wells, wheel pan ×2 (`SCROLL_PAN_SPEED` 3.0) |
| Extra: dialog epoch + Shape RMB round (owner 2026-11-15) | done — gates green | dialogs arise centered on EVERY open and hug their content (`dialog_window` + `forget_dialog_position`, NOT §3.11); Shape RMB uses the wells inverted WITHOUT swapping; Palette "Swap (X)" → "Swap"; 3 headless-egui regression tests + a scripted 9-check real-binary pass |
| Extra: layers split + two-color history chips (owner 2026-11-16) | done — gates green | pure code motion into `layers/snapshot.rs` + `layers/composite.rs` (tests split the same way); `TreeNode.color2` + the outline\|fill chip halves for two-color gestures; MCP `get_history_tree` dumps `color2`; preview's pure color rules → `app/preview/colors.rs` |
| Extra: Shift-proportional shapes (owner 2026-11-16) | done — gates green | Shape (U) drag with held Shift = square/circle, Paint.NET-style, LIVE (mid-drag snap/release); pure `proportional_current` in `app/preview.rs` + 5 unit tests; SPEC §3.2 bullet + §3.9 hold-gesture row; V22 born |
| Extra: third debt triage (owner 2026-11-16) | done — docs only | V13/V14/V17–V22 verified via chat; V15 closed into the NEW F11 (wheel pan ANOTHER ×5 — `SCROLL_PAN_SPEED` 3.0 → 15.0, how-to recorded in DEBTS-functional.md); AGENTS.md gained the zip-priority rule (a delivered .zip is used immediately — no git pull/clone); open after this edit: V8, V9, F3, F5, F8–F11 |
| Extra: V9 pass + platform-gap analysis (owner 2026-11-16) | done — docs only | V9 verified via chat (web build clicked through in a browser); the pass surfaced F12 (wheel-pan platform parity — `camera.rs` reads the RAW wheel delta in EVENT UNITS: Line ±1/notch on Windows/X11 vs DOM px as-is on the web) and F13 (window jitter on Wayland/Web resize — per-frame repositioning meets non-monotonic content rects); both analysis-only, fixes postponed by the owner |
| Extra: wheel-pan parity F12-B + resize-jitter fix F13-A + diag feature (owner 2026-11-16) | done — gates green | owner picked F12 variant B (INTERIM, not final; F11 folded into the math) and F13 variant A, approved the diagnostic patch behind a build flag; `wheel_notches` (unit → notches) + fixed `WHEEL_NOTCH_PAN` 15 pt/notch on every platform; `resize_step` pins the pre-resize rects and recomputes from the pin; temporary `diag` cargo feature ([diag] wheel/resize/reposition logs, compiled out of the default build); SPEC §3.4 + §7 rewritten; V23/V24 born |
| Extra: web-Line notch retune + `diag` → `diagnostics` rename (owner 2026-11-16) | done — gates green | Firefox scroll-pan ~3× overshoot fixed inside F12-B: Firefox emits `DOM_DELTA_LINE` ×3 lines/notch, so web `Line` deltas now divide by `WEB_LINE_UNIT_LINES_PER_NOTCH` 3.0 (native pass-through); the approved Windows/Chrome feel UNCHANGED (15 pt/notch); the temporary feature renamed `diag` → `diagnostics` (owner: the abbreviation was unclear) — feature, cfg sites, fn, `[diagnostics]` prefix; trunk-serve how-to: `trunk serve --features diagnostics` (logs → browser console); V23/V24 narrowed, not closed |
| Extra: Resize modes + per-layer resize nodes (owner 2026-11-17) | done — gates + headless driver green | the dialog's Canvas mode (3×3 anchor) / Image mode (nearest/bilinear/bicubic/Lanczos3 + aspect lock); ONE `resize` node per layer with the full `ResizeInfo`; the bottom layer owns the canvas size; the delete-bottom "Canvas Size Source" choice; native-size restores (F9 updated); V28 born |

### 2026-11-20 — `Fix:` the pencil's ragged 1 px trail — the drifting pen — owner request

- **What:** the owner's screenshot (a 51x44 canvas crop) showed the smoothed pencil drawing
  EXTRA pixels: double-covered columns and holes on every diagonal, the pattern differing
  between computers. Diagnosed (a Python f32 replica of the pipeline + an angle scan): the
  pencil re-ran integer Bresenham between independently rounded ~1 px endpoints of the
  flattened quads — each ~1 px sub-run restarted the line algorithm, so two consecutive
  rounded endpoints 2 columns apart plotted an extra pixel and the next run compensated with
  a hole; the subdivision step count came from the control-polygon length (over-dense on
  bent pieces) with a 64 cap (sparse on fast strokes), and the pattern followed the per-frame
  event batching (different machines coalesce differently). Replaced by the DRIFTING PEN:
  `PencilTrail` (the exact float pen + the last plotted pixel) carried across pieces AND
  frames on the gesture; the pen walks UNIT steps of the chord-dominant axis, the minor
  coordinate advances proportionally and is carried EXACTLY (never rounded into the state) —
  the same error accumulation one long Bresenham run performs, restarts impossible; one
  pixel per step, 8-connected by construction; the release pins the raw release point
  (`rasterize_smooth_pieces` gained `pin`); the subdivision cap 64 → 4096. The smoothed
  path of integer-rounded pointer events still wobbles locally past 45 degrees, so an
  isolated stacked pixel remains (honest staircase, ~2 per 32 px on the ragged input,
  was 5 + a broken look). Brush/eraser untouched; `draw_segment` unchanged (the press dot
  + MCP paths).
- **Files:** `src/tools/smooth.rs` (PencilTrail + walk_pen; plot_pencil_run removed),
  `src/tools.rs` (the PencilTrail re-export), `src/app.rs` (stroke_last_pixel → stroke_trail),
  `src/app/input.rs` (the trail plumbing + the release pin), NEW `tools/smooth/tests/trail.rs`
  (2 regression tests: the integer-event staircase + the byte-identical frame-batch
  invariance), `tools/smooth/tests/raster.rs` (the trail/pin signatures; the parity test
  rewritten to the new invariants), SPEC §3.5 + §7.2, TIMING (2 rows), DEBTS-verification
  (V44 closed failed, V45 born), PROGRESS (snapshot + entry + stamp; the pyc entry moved
  to the archive).
- **Verified:** FULL gate ALL GATES GREEN 74 s — fmt clean, rules HARD green, clippy
  `-D warnings` green (default + mcp), `cargo test --profile gates` 211 default / 211 mcp
  green (+1 ignored each; +2 tests); the visual driver ALL SCENARIOS GREEN under Xvfb;
  a real-pointer Xvfb probe (xdotool press-drag-release through the gates+mcp binary):
  the fast diagonal 379 px / 379 columns (0 double-covered, 0 holes, 8-connected), the
  slow diagonal 401/401, the steep curve 1 px per row — pixel-perfect staircases in the
  real app.
- **Owner-checks:** V45 born (the Windows pass: slow + fast diagonals and curves — an even
  staircase, the same pattern at any speed/machine; translucent joints; the click pixel;
  the release end; undo). V44 closed failed (the pencil half; the brush/eraser smoothing
  held up). Open: V45, V40 is the newest verified; ask = V45, V30 (parked), V8 (parked);
  debts F17, F16, F15.
- **Commit title:** `Pencil drifting pen: the 1 px staircase stops depending on the frame batching (exact-float minor phase carried across the gesture, one pixel per unit step, the release pins the raw release point; the per-run Bresenham restarts drew double-covered columns and holes, differently per machine)`

### 2026-11-20 — `Feat:` the Save-dialog layout pass — owner request

- **What:** the owner reviewed the V49 captions ("looked at the captions") and reshaped
  the dialog: (1) the composed-name preview "Saving as" moved ABOVE the File name
  field — the result reads first; (2) the Folder row (native) sits DIRECTLY under
  the name field — "what is it called" and "where does it go" read as one cluster;
  (3) the Format row's two radios became a `egui::ComboBox` dropdown ("PNG image" /
  "JPEG image"; picking one swaps the knob and re-composes the preview live);
  (4) the encoding GROUP [Lossless + knob + captions] is separated by vertical
  distance (`GROUP_GAP` 12 pt above and below vs the 3 pt row gap) and the Lossless
  row sits ABOVE the Compression/Quality slider — the guarantee is the headline,
  the effort slider the detail under it. No encoding change — pixels and bytes are
  exactly what V48 saved; the captions are unchanged.
- **Files:** `src/app/save_dialog.rs` (the reordered body + the ComboBox + the gap
  constant + the module/method docs), `src/app/save_dialog/tests.rs` (+2
  layout-order tests over the REAL dialog), `src/file_io.rs` (3 doc comments:
  radio → dropdown), SPEC §3.7 (the rows, top to bottom), TIMING (1 row),
  DEBTS-verification (V49 closed verified; V48 + the re-run note; V50 born),
  PROGRESS (snapshot + entry + stamp; the web-download entry moved to
  PROGRESS-archive.md).
- **Verified:** FULL gate ALL GATES GREEN 16 s hot: fmt clean, rules HARD green,
  clippy `-D warnings` green (default + mcp), `cargo test --profile gates` 222
  default / 222 mcp green (+1 ignored each; +2 tests); `cargo check --target
  wasm32-unknown-unknown` green (the dialog compiles into the web build — the
  owner's V50 pass covers the browser too); the visual driver ALL SCENARIOS GREEN
  under Xvfb (the gates+mcp binary); PLUS an Xvfb probe of the REAL dialog —
  Ctrl+S screenshots of BOTH branches (the PNG and the JPEG picked through the
  real dropdown): the order, the dropdown and the group gap all visible.
- **Owner-checks:** V50 born (the Windows + Web layout pass: the preview above the
  name, the folder under it, the dropdown picks both formats, the group reads as
  one block). V49 closed verified in chat ("looked at the captions"). Open: V50, V48
  (+ the re-run-on-V50-build note), V46; parked: V30, V8. Debts open: F17, F16,
  F15.
- **Commit title:** `Save dialog layout: the Saving-as preview above the file name, the folder row under it, the format dropdown instead of the radio, and the encoding group (Lossless above the knob) separated by distance`

### 2026-11-20 — `Tooling:` PROBLEMS.md becomes a pure log written only by scripts/log_problem.sh — owner request

- **What:** the owner refined the friction-log round: PROBLEMS.md is LITERALLY
  a log — the agent reads NO line of it, so the rules + entry template moved
  OUT of the file into the AGENTS.md section that explains the log (compact;
  the template is guidance, not a form), and entries go in ONLY through the
  new `scripts/log_problem.sh <entry-file>`: it PREPENDS the entry verbatim at
  the very top (newest first; the entry's trailing newlines normalize to one
  blank line) and BYTE-CHECKS after the write that the previous content
  survived below it — a mismatch restores the backup and fails without
  touching the log, so an agent cannot delete or rewrite anything in it (the
  owner's explicit permission is the only door). The two existing entries
  stayed byte-identical; the file now starts straight with its newest entry.
  Second owner-approved exception to the "no scripts without asking" rule;
  entry temp files stay OUT of the repo (the script warns — a worktree file
  would leak into the delivery artifacts).
- **Files:** `scripts/log_problem.sh` (new), `PROBLEMS.md` (header/template
  stripped, entries kept verbatim), `AGENTS.md` (the section now carries the
  template + the script rule; the Source-of-truth bullet + the layout
  exception updated), PROGRESS (entry + stamp).
- **Verified:** the script exercised on a /tmp COPY only — prepend + the tail
  byte-identical to the real log, blank-only entry refused, entry==log
  refused, an in-repo path warned, a double prepend keeps newest-first; the
  real PROBLEMS.md untouched this round; FULL gate ALL GATES GREEN (the
  stamp).
- **Owner-checks:** none new (docs + a shell script — nothing to click).
  Open: V54, V53, V46; parked: V30, V8. Debts open: F17, F16, F15.
- **Commit title:** `PROBLEMS.md: the file becomes a pure log written only by scripts/log_problem.sh (prepend-only, integrity-checked, nothing deletable without the owner); the template moves to AGENTS.md`

### 2026-11-20 — `Feat:` the Line panel's icon buttons in the Shape panel's style — owner request

- **What:** the owner verified V54 ("checked V54") and asked for the LINE
  tool's panel the same pass: "let's also make buttons like in Shape — the same in style and
  spacing — instead of the current Mode radios". Done: the word
  "Mode" radio became ONE row of TWO icon buttons — Straight / Curve —
  extracted as `line_settings_ui` (the `shape_settings_ui` sibling): the
  shared `icon_button` (28-pt squares, the light-theme states), the row laid
  out with `item_spacing.x = TOOL_GRID_GAP` (the panel has a single button
  row — no group gap), the Curve hint lines stay UNDER the row. The buttons
  draw the LINE TOOL's emblem (`tool_icons::LineIcon`, the Shape MODE trio's
  one-geometry principle): Curve = the tool button's mark pixel-for-pixel
  (`draw_line`'s curve extracted into the shared `line_emblem_curve`),
  Straight = the same stroke UNBENT between the emblem's endpoints. Tooltips
  carry the old words. The atlas gained the `line_icons` pair (the same
  retain-count handling as `shape_icons`); `LineMode` gained Debug.
- **Files:** `src/app/windows.rs` (line_settings_ui + the match arm),
  `src/app/tool_icons.rs` (LineIcon/LINE_ICONS/line_texture_id + the atlas
  pair), `src/app/tool_icons/draw.rs` (the emblem extraction +
  draw_line_straight + rasterize_line_icon), `src/tools.rs` (Debug),
  SPEC §3.2, DEBTS-verification (V54 closed verified in chat, V55 born),
  PROGRESS (snapshot + entry + stamp), `scripts/gui_line_panel_check.sh` (the
  new pixel probe), tests +6.
- **Verified:** FULL gate ALL GATES GREEN hot (see the stamp): fmt, rules HARD
  green, clippy `-D warnings` both lanes, `cargo test --profile gates` 233
  default / 246 mcp (+6 net: the line_panel topic + the panel's
  radio/compact/gap tests); the visual driver ALL SCENARIOS GREEN under Xvfb
  through the dev+mcp binary; the NEW `scripts/gui_line_panel_check.sh` pixel
  probe PASS on the same binary: the Line panel's in-row gap == the Tools
  grid's == every Shape row's (7 px on screen = the 6-pt gap + the 1-px
  stroke rounding), the Shape rows 12/12 px.
- **Owner-checks:** V55 born (the Windows + Web pass of the Line panel).
  V54 closed verified in chat. Open: V55, V53, V46; parked: V30, V8. Debts
  open: F17, F16, F15.
- **Commit title:** `Line panel: the word Mode radio becomes two icon buttons in the Shape panel's style (the tool's emblem per mode — Curve pixel-for-pixel the tool icon, Straight unbent; the same grid-gap row)`

### 2026-11-20 — `Feat:` the Size block — label above, narrowed slider, manual entry above 100 — owner request

- **What:** the owner verified V55 ("Excellent") with three follow-ups the same
  message: (1) "in Shape and in Line make the gap between the size slider and
  the buttons the same height as between the buttons in Shape"; (2) "the size element is too wide — the Size label itself needs to
  sit above the slider"; (3) "let the user enter a Size above 100 manually, while the slider
  itself stays capped at 100". Done: the shared Size block extracted as
  `size_block_ui` (the `shape_settings_ui`/`line_settings_ui` sibling): the
  label ABOVE, the slider pinned to `SIZE_SLIDER_W` = 3 × 28 + 2 × 6 = 96 pt
  via `spacing.slider_width` (egui's `Slider` reads its width from the spacing
  ALONE — the first `add_sized` attempt measured 100), a click-to-type
  `DragValue` (1..=10 000, a sanity guard — the owner set no ceiling) right of
  it; the slider binds to a CLAMP COPY and writes back only when dragged
  (egui's default `SliderClamping::Always` clamps the bound value EVERY frame
  — a typed 250 would snap back to 100; with the copy the thumb just pins);
  for Line/Shape the block ends with `SHAPE_GROUP_GAP` → the SAME 12-pt rows
  step; Brush/Eraser get the block without the gap.
- **Files:** `src/app/windows.rs` (the block + `SIZE_SLIDER_W`/`SIZE_ENTRY_MAX`
  + the caller), `src/app/windows/tests.rs` + NEW
  `src/app/windows/tests/size_block.rs` (3 tests: the label above + the 96-pt
  rail + the narrow block; the 12-pt gap arithmetic for BOTH panels; the
  above-100 persistence), `scripts/gui_line_panel_check.sh` (the size-block
  scan: the rail/label/number box/gap on the real screenshots), SPEC §3.2,
  DEBTS-verification (V55 closed verified in chat, V56 born), PROGRESS
  (snapshot + entry + stamp), tests +3.
- **Verified:** FULL gate ALL GATES GREEN (see the stamp): fmt, rules HARD
  green, clippy `-D warnings` both lanes, `cargo test --profile gates` 236
  default / 249 mcp (+3: the size_block topic); the visual driver ALL
  SCENARIOS GREEN; the pixel probe PASS: rail 96 px, label above, the number
  box right (w 40, gap 6), rail-center→buttons 22.5 px on BOTH panels' shots.
- **Owner-checks:** V56 born (the Windows `cargo run` AND the web build pass
  of the Size block in the Shape AND Line panels). Open: V56, V53, V46;
  parked: V30, V8. Debts open: F17, F16, F15.
- **Commit title:** `Size block: the label above the slider, the slider narrowed to the button-grid row width, a click-to-type entry for sizes above 100 (the slider stays 1..=100), the same 12-pt rows gap in the Shape and Line panels`

### 2026-11-20 — `Docs:` the hand-over lists only the newest commit title — owner request

- **What:** the owner re-read the AGENTS.md hand-over rule and traced its
  history: the "if the delivery covers several rounds, list every round's
  title" clause grew out of a ONE-TIME request that the agent mis-recorded as
  a standing rule ("it was a one-time request and the agent decided to record it
  as a standing rule"). The rule now says the reply lists ONLY the newest delivery's
  title — one title per reply, backtick-wrapped as the last line (the owner
  keeps the older titles' list himself — "I record them myself anyway"); the
  mechanism is unchanged (the `Commit title:` field in the PROGRESS entry +
  the reply's last line + rules.sh's rule-6 REMINDER). One sentence replaced
  in the Delivery ritual section — the only place the multi-title listing was
  written (grepped "several rounds|every round|round's title").
- **Files:** `AGENTS.md` (the hand-over rule), `PROGRESS.md` (this entry + the
  snapshot row). DOCS-ONLY round: the gate is `scripts/rules.sh` + the
  delivery byte-compares ONLY — no cargo, no tests (the owner's 2026-11-20
  exemption), stated here per that rule.
- **Verified:** rules.sh HARD GREEN (the PROGRESS budgets within limits); the
  delivery byte-compares MATCH (patched base <-> worktree <-> unpacked zip).
- **Owner-checks:** none born (a pure docs edit). Open: V56 (the Size block),
  V53, V46; parked: V30, V8; debts: F17, F16, F15.
- **Commit title:** `Docs: the hand-over lists only the newest commit title (the multi-title clause was a one-time request)`

### 2026-11-20 — `Fix:` a manually entered size above 100 reaches the drawing — owner bug report

- **What:** the owner's report: "I enter size 200 manually and it still draws with a
  radius of 100". The UI was innocent (the DragValue writes `tools.size`
  directly; the size_block test proves no clamp-back) — the DRAW paths were
  the slider-era legacy: ALL FOUR rasterizers clamped the stroke width to
  1..=100 (`draw_segment`, `rasterize_smooth_pieces`, `rasterize_polyline`,
  `rasterize_shape` — the UI once offered no sizes above 100), and the
  `[`/`]` hotkeys clamped `tools.size` itself. A typed 200 therefore drew at
  100 everywhere. Fix: the ceiling moved to the tool layer —
  `tools::MAX_STROKE_SIZE` = 10 000 (the entry box's own sanity bound, "not
  a design limit"); every clamp goes to it, the hotkeys step within
  1..=MAX (a typed 200 survives a nudge → 199), the DragValue's range uses
  the constant (the local `SIZE_ENTRY_MAX` is gone).
- **Files:** `src/tools.rs` (the constant + draw_segment/polyline/shape
  clamps), `src/tools/smooth.rs`, `src/app/input.rs` (the hotkeys),
  `src/app/windows.rs` (the DragValue range + the doc), NEW
  `src/tools/tests/stroke_size.rs` (5 pixel probes: a point a 200-wide
  stroke covers but a 100-clamped one cannot, per rasterizer + the ceiling's
  dirty-rect saturation), `src/tools/tests.rs` (+`mod stroke_size;`),
  DEBTS-verification (V57 born), PROGRESS (snapshot + entry + stamp), tests
  +5.
- **Verified:** FULL gate ALL GATES GREEN (see the stamp): fmt, rules HARD
  green, clippy `-D warnings` both lanes, `cargo test --profile gates` 241
  default / 254 mcp (+5: the stroke_size topic); the visual driver ALL
  SCENARIOS GREEN; the pixel probe PASS (the Size block's layout untouched).
  No wasm check — the diff touches no web-facing code (the economy rule).
- **Owner-checks:** V57 born (the drawn stroke/outline follows a typed 200;
  the bracket keys step 199/201 from 200). Open: V57, V56, V53, V46;
  parked: V30, V8. Debts open: F17, F16, F15.
- **Commit title:** `Fix: a manually entered size above 100 reaches the drawing (the rasterizers and the bracket hotkeys clamp to MAX_STROKE_SIZE, 10 000, instead of the slider-era 100)`


### 2026-11-20 — `Feat:` the Select tool — rect/lasso regions, Shift-add/Alt-subtract, copy/cut/paste/move, crop via the resize machinery — owner request

## Compaction history

- Compaction history (newest first): 2026-11-20 (V59 round) — the Select-tool feature entry moved (the total passed ~200 again).
- Compaction history (newest first): 2026-11-20 (V58-fixes round, second cut) — the manual-entry bug-fix entry moved (the total still passed ~200 after the Docs entry).
- Compaction history (newest first): 2026-11-20 (V58-fixes round) — the Docs entry (the hand-over rule) moved under the new round's budget (the PROGRESS total passed ~200 lines).
- Compaction history (newest first): 2026-11-20 (Select-tool round) — the Size-block entry moved under the new round's budget (the PROGRESS total passed ~200 lines).
- Compaction history (newest first): 2026-11-20 (manual-entry bug-fix round) — the Line-panel entry moved under the new round's budget (the PROGRESS total passed ~200 lines).
- Compaction history (newest first): 2026-11-20 (docs round) — the PROBLEMS-v2 tooling entry moved under the docs-round budget (the PROGRESS total passed ~200 lines).
- Compaction history (newest first): 2026-11-20 (outline-placement round) — the save-dialog-layout entry moved under the new round's budget (the Log would have passed ~150 lines).

## Status-snapshot extras (compacted 2026-11-20, outline-placement round)

| Extra: Tools strip fits the window — variant A2 (owner 2026-11-19) | done — gates + probes green | the title strip's HORIZONTAL padding zeroed via `Window::title_frame` (`windows.rs::tools_title_frame` = egui's default window frame with `inner_margin.left/right = 0`): the strip paints EXACTLY the window's width instead of ~11 pt past it, the ✕ no longer hangs half outside, BOTH buttons kept, the strip's height/fill/corners unchanged (variant A `Margin::ZERO` shrank the strip vertically — not picked); +1 regression test on the `__title_click` geometry; `gui_collapse_check.sh` locate fixed (the idle crosshair cursor fooled it); V38 + V36 verified in chat, V39 born |
| Extra: Tools panel hides while collapsed (owner 2026-11-19) | done — gates + click probe green | the magnetized settings panel hides while the Tools window is collapsed to its title bar and returns on expand (`windows.rs::settings_panel_shown` on `Window::show`'s `inner.is_some()`); the header-width PROPOSAL delivered (measured options, no header code change — the owner picks); V38 born |
| Extra: tool_icons.rs file-guard split — the drawings to the child `draw` (owner 2026-11-19) | done — gates green, suite unchanged | 673 → 308 + 400, both under the 500 guard: the SEVEN icon drawings (`draw_*` fns, `TOOL_ANGLE`, `PIPETTE_TIP`, the `rasterize_tool_icon` dispatcher) moved VERBATIM to the child `app/tool_icons/draw.rs`; the parent keeps the atlas/cursor pipeline + the shared primitives and imports the dispatcher — zero external path changes (app.rs/windows.rs untouched, the tests' `super::` imports byte-identical); rules.sh's second OVER-GUARD note retired (only the owner-deferred history_tree.rs 569 remains) |
| Extra: palette alpha + a hex field in the color wells (owner 2026-11-19) | done — gates + driver green | `Alpha::OnlyBlend` (the picker's alpha slider + the A DragValue; the eyedropper's alpha no longer erased on popup open) + a "Hex" row parsing the launch-flag syntax (short form keeps the well's alpha, 8 digits sets it, `#RRGGBBAA` display, canonicalized on blur); one shared `launch.rs::parse_hex_components` feeds both consumers; windows/tests split by topic (rule 7) + 5 color-well tests; windows.rs 571 — OVER guard, the palette split PROPOSED (owner-gated); V40 born |
| Extra: lenient hex + the windows.rs palette split (owner 2026-11-19) | done — gates + driver green | the Hex field eats pasted junk (every non-hex-digit char stripped, an optional `0x` prefix dropped) and the new digit-count forms 4 `RGBA` / 5 `RGBAA` / 7 `RRGGBBA` (the 5-vs-7 asymmetry is the owner's deliberate design); a per-well SEED alpha keeps a live-typed 5-digit prefix from leaking alpha into a final 6-digit color; the launch flags share the same `parse_hex_components` syntax; PURE code-motion split: `windows.rs` 571 → 351 + the child `windows/palette_window.rs` 287 (the palette window, wells, picker popup, hex field; the color-well tests moved to `palette_window/tests.rs` per Tests rule 2) — both under the guard, the OVER-GUARD note retired; V40 verified in chat, V41 born |
| Extra: the flake drives the trunk lanes — web-serve / web-build / web-build-release (owner 2026-11-19) | done — hashes verified from the real downloads, gates green; a dup-`russet` app defect (the owner's first `.#web-serve` probe) is fixed, as is the zstd-sys build (nixpkgs' hook forces the system libzstd → pkg-config + zstd inputs — probe 2 confirmed: trunk builds and serves); probe 3 added stdenv.cc to the wrappers' PATH (host build-script linker); probe 4 added pkgs.lld (the final wasm link asks for a PATH `lld` from the owner's cargo env — honored, not overridden) | the pinned trunk 0.22.1 is BUILT by the flake from the crates.io source (nixpkgs' trunk is 0.21.14 — the pin honored by construction; both fetchurl hashes computed from the real bytes, the shipped Cargo.lock byte-identical to the v0.22.1 tag, vendored hash-free via `cargoLock.lockFile`); `nix run .#web-serve` → trunk serve, `.#web-build` → trunk build, `.#web-build-release` → trunk build --release — apps run OUTSIDE the sandbox so trunk self-manages wasm-bindgen 0.2.130 + wasm-opt (~/.cache/trunk); `nix run` KEEPS the native app (owner decision same day: the default stays native, easier on the brain — the web apps are always explicit); `nix develop` gains the pinned trunk; README / SPEC §8 / AGENTS synced; a sandboxed `nix build` of the site deliberately NOT provided (no network; a FOD dist/ would pin a hash per commit) |
| Extra: the delivery-pyc fix — .gitignore landed + deliver.sh guards (owner 2026-11-19) | done — guard tested both ways, gates green | the owner re-caught `scripts/__pycache__/mcp_smoke.cpython-312.pyc` inside russet.zip (AND the patch): the v5 round CLAIMED the .gitignore entries but they never landed — HEAD carried only /target /dist /result, so the leak reopened on the first new import; `.gitignore` now really carries `__pycache__/` + `*.pyc`; `visual_driver.py` sets `sys.dont_write_bytecode` before the mcp_smoke import (the cache is no longer written at the source); `deliver.sh` gains TWO hard guards (the staged tree + the patch's ^diff headers) that FAIL the delivery on any bytecode cache |
| Extra: the "Save Image" dialog — Save and Save As converge (owner 2026-11-19) | done — gates + GUI probes + driver green | BOTH Save and Save As open ONE in-app dialog (`app/save_dialog.rs`): the file name field, the PNG/JPEG format radio (THE format choice), the JPEG Quality 1..=100 (default 90), the live "Saving as:" preview, the native Folder row + Browse… (hidden on web; a cancelled pick keeps the dialog open); `file_io.rs` gains `SaveFormat`, the quality-parameterized JPEG encoder and `pick_save_folder`; the MCP `export_png` keeps the extension-decides path export; debt F17 born (consider other formats) |
| Extra: smooth freehand strokes — coalesced pointer moves + midpoint-quadratic pieces (owner 2026-11-19) | done — gates + driver green | NEW `tools/smooth.rs`: every coalesced `Event::PointerMoved` feeds the midpoint-quadratic window (the old one-point-per-frame stream drew the fast-stroke polygon); brush/eraser stroke ONE C1-continuous tiny-skia path per frame with a batched dirty rect; the pencil keeps its 1 px Bresenham trail along the smoothed centerline (quads flattened to ~1 px steps, translucent-safe joint dedupe); `draw_segment` stays for the press dot + MCP paths; SPEC §3.5 rewritten; V44 born — the pencil half FAILED on the owner's pass and was reworked 2026-11-20 (the next row) |

### 2026-11-25 — `Tooling:` the session-start tooling stops lying — the --warm toolchain gate, the honest verdict, the driver's MCP startup probe, the windowfocus row — the owner-picked PROBLEMS.md script fixes (items 1+2+5)

- **What:** the owner read PROBLEMS.md (his explicit order) and picked plan B's script fixes.
  (1) `scripts/sandbox_check.sh` --warm gates the detached warm-up on the toolchain —
  "[NO] warm-up SKIPPED…" instead of a doomed job (the lie reproduced live this session
  start: rustup MISSING yet "warm-up started… verify.sh is hot"); the detached script
  captures each rc BEFORE any $(date …) resets $? (that substitution is why the old line
  printed "finished (exit 0)" over two "cargo: command not found" — PROBLEMS.md
  2026-11-20/23/24, three entries, one bug) and ends "finished (clippy 0, test 0)" ONLY
  when both stages exit 0, else "warm-up FAILED (clippy rc=X, test rc=Y) — verify.sh is
  NOT hot" (rc=skipped when clippy failed first). (2) `scripts/visual_driver.py`: a
  startup probe speaks ONE initialize handshake with a 5 s deadline (a throwaway
  instance) — no reply / an EOF / an unspawnable path print ONE loud "DRIVER PROBE: …"
  line and exit 3 (the old silent exit 0 against a non-MCP build and the hang-to-cap are
  dead, PROBLEMS.md 2026-11-20/24); stdout is line-buffered (piped runs stream, no more
  0-byte logs), the usage line documents the --features mcp requirement + the exit codes;
  mcp_smoke.py untouched (the entry asked for the fix in the driver). (3) the GUI lane's
  windowfocus row (the 2026-11-21 "could improve"): with a reachable display
  `xdotool help` must list the windowfocus subcommand ([yes]); without one a [--]
  reminder (help inits xdo before dispatching — a display-free probe is impossible); a
  loader-broken binary gets its own trap-13 [NO]; the probe carries the /tmp bundle's
  lib dir on LD_LIBRARY_PATH.
- **Files:** `scripts/sandbox_check.sh`, `scripts/visual_driver.py`, `PROGRESS.md`,
  `TIMING.md` (the cold warm-up row), `SANDBOX.md` (one trap-13 sentence:
  help/windowfocus need the lib dir AND a live X server). No Rust touched.
- **Verified:** the FULL gate ran (scripts/ are beyond-.md — NOT docs-only; the owner's
  no-builds note was a one-round recommendation, not a standing ban):
  `scripts/verify.sh` ALL GATES GREEN, 17 s hot — rules.sh HARD-green, fmt clean, clippy
  `-D warnings` × default/mcp/fill-bench, `cargo test --profile gates` 370 green /
  `--features mcp` 383 green (+1 ignored each). Branch tests live: the probe's EOF
  (/bin/true) and 5 s timeout (a silent wrapper) modes exit 3 loudly; the pass-through
  drives target/gates/russet under Xvfb — ALL VISUAL-DRIVER SCENARIOS GREEN (15 checks,
  3.6 s); the skip branch prints [NO] warm-up SKIPPED (a fake HOME + a cargo-less PATH);
  the started branch ends the hot log "finished (clippy 0, test 0)"; both windowfocus
  states live ([--] without a display, [yes] with Xvfb); the branch tests caught the
  first draft's own bug (a trap-13 loader error misreported as a missing subcommand) —
  fixed and re-tested. NO wasm check (no web-facing code touched).
- **Owner-checks:** none born. Open: V83, V82, V81, V80 (the 4 newest of 11 open).
- **Commit title:** `Gate the --warm warm-up on the toolchain; give visual_driver.py an MCP startup probe; probe the windowfocus path in sandbox_check`

### 2026-11-26 — `Fix:` the touch-gesture takeover REVERTS the session's tool marks — owner bug report

- **What:** the owner's phone report: "при попытке воспользоваться на
  смартфоне в вебе зумом или паном выбранный инструмент всё равно
  используется" — every zoom/pan attempt left tool marks. Root cause
  (verified against the installed eframe 0.37.0 source): eframe-web
  pushes an EMULATED primary pointer press on EVERY touchstart (the
  first touch drives the pointer), and egui's multi-touch gesture starts
  only on the frame AFTER the second finger lands (`touch_state.rs`
  seeds from the PREVIOUS pass's interact pos) — so finger 1 always
  painted through the ordinary tool path before the suppression
  engaged, and the 2026-11-25 convention ("commit the in-flight stroke,
  pixels stay") kept the marks. The takeover now leaves NOTHING:
  `input.rs::touch_takeover` runs on the gesture's first frame — commit
  any in-flight stroke as its node QUIET (the revert restores pixels
  through node snapshots only; no phantom Tool Log row), undo the active
  layer's history back to the touch session's baseline (the head latched
  on the session's BIRTH pass — `camera.rs::TouchGesture` gained
  `had_touches`/`first_touch`; a simultaneous landing births and begins
  in ONE pass, the latch running first), cancel the pending
  Line/Shape/Text/Select states, all guarded by the new
  `LayerTree::head_descends_from` (a user undo mid-session would put the
  head on the ancestor side — no wrong-direction undoing). One finger
  still paints; the session suppression until the last finger lifts is
  unchanged. New quirk in `docs/agents/egui-quirks.md` (the emulated
  press + the late gesture start).
- **Files:** `src/app/camera.rs` (+ tests: `touch_gesture.rs`, NEW
  `tests/touch_takeover.rs`, `touch_gesture_pass.rs`), `src/app.rs`,
  `src/app/input.rs`, `src/history_tree.rs` (+ tests), `src/layers.rs`,
  `SPEC.md` (§3.4), `docs/agents/egui-quirks.md`, both `DEBTS-*.md`
  (V86 born, V84 amended; F20's web-slice text), `PROGRESS.md`,
  `TIMING.md`.
- **Verified:** FULL gate `bash scripts/verify.sh` ALL GREEN, 29 s hot
  (the recycled-sandbox cold warm-up ~4 min) — rules.sh HARD-green, fmt
  clean, clippy `-D warnings` × default/mcp/fill-bench, `cargo test
  --profile gates` 403 green / `--features mcp` 403 green (+1 ignored
  each; +5 tests of this round: the machine's birth-flag pair, the
  REAL-pass pencil-dot and fill REVERT regressions seeded in the exact
  eframe-web shape, the ancestry guard). No WASM check — the change is
  platform-neutral Rust (no `web/`, no cfg paths, no trunk config).
- **Owner-checks:** V86 born (the phone revert pass); V84 amended (the
  takeover sentence changed). Open: V86, V85, V84, V81 (the 4 newest of
  8 open).
- **Commit title:** `Fix: the multi-touch takeover reverts the session's tool marks (a zoom/pan attempt paints nothing)`

## Status snapshot — retired rows (one-off done rounds; the details live in their log entries, newest first)
| Extra: the takeover leaves NO node at all — the web tap's double press deduped (owner's third report 2026-11-26) | done — full gate green; +10 tests, A/B browser proof | the REAL eframe-web pipeline staggers a tap (the browser's pointerdown runs an app pass BEFORE any touch exists, then the touchstart's emulated press follows — see the new egui-quirks entry): a stateless Fill fired on BOTH presses and the baseline sat one pass too late to cover the first press's node — so the baseline is now a ROLLING pre-tap latch (layer + head + log length), the takeover DISCARDS the in-flight stroke, REMOVES the session's nodes (remove_last, no fork) and restores the baseline snapshot, and the duplicate press is deduped platform-free (`TouchGesture::bare_press_seen`); verified by an A/B browser run — identical gestures with/without a prior tap give pixel-identical screenshots |
| Extra: the touch-gesture TAKEOVER revert — a zoom/pan attempt leaves NO tool marks (owner bug report 2026-11-26) | done — full gate green; +5 tests | eframe-web emulates a primary POINTER press on EVERY touchstart (`eframe/src/web/events.rs::install_touchstart`) and egui's multi-touch gesture only engages on the frame AFTER the second finger lands, so the first finger of every attempt painted (a dot, a short stroke, a fill) — the takeover at the gesture's first frame now REVERTS it all: an in-flight stroke is committed as its node FIRST (pixels become a real node — the revert restores through snapshots only), then the active layer's history is undone back to the baseline latched on the touch session's BIRTH pass (`app.rs::touch_baseline`, `camera.rs::TouchGestureFrame::first_touch` — the 0→any-touches transition; a simultaneous landing births AND begins in one pass, the latch runs first), the pending Line/Shape/Text/Select states are cancelled, the Tool Log stays QUIET (the net effect: nothing happened); the reverted nodes stay as ordinary tree forks (redoable), and the revert only runs while the head still descends from the baseline (`history_tree.rs::LayerTree::head_descends_from` — a user undo mid-session moves the head to the ancestor side, the wrong direction); V86 born, V84 amended |
| Extra: the web multitouch pan + the smartphone compact rules (the F20 web slice, owner 2026-11-25) + the RESTORED mouse drag-pan (the delta line lost in the 2026-11-13 split) | done — full gate green + the wasm check + the visual driver; +9 tests | two-plus fingers pan by the average movement (`camera.rs::TouchPan` via egui `multi_touch().translation_delta`; a second finger landing mid-stroke commits the stroke as its node first — `input.rs::commit_stroke_gesture`; the session stays pan-only until the last finger lifts); a phone-width WEB viewport (600 pt, `main.rs::is_smartphone_viewport`, cfg-only in main.rs per the Repo-facts rule) gets the compact rules — every floating window's first-open gap FLUSH 0 (`placement.rs::first_open_gap`/`layers_first_open_lift`, all five call sites: Tools/Palette/Layers/Tree+clones) and the Tool Log window + its View item hidden (the log keeps recording); `handle_pan` regains `self.pan += response.drag_delta()` — the middle/Space+LMB drag pans moved NOTHING since e8eb5d1 (2026-11-13); two new egui quirks recorded (the headless drag recipe: TWO warm-up passes, a movable area's root steals the press; the multi-touch seeding needs a prior pointer pos) |


| Extra: Ctrl+A = Select All — the whole current layer in one selection (owner 2026-11-24) | done — gates + driver green | the GLOBAL hotkey (§3.9): one Rect region covering the WHOLE canvas replaces the selection (every layer is canvas-sized, so the full rect IS everything on the current layer — copy/cut/move read the ACTIVE layer through the mask); REPLACES, so a fresh Select All heals subtract holes; stands down while a canvas gesture is pending (the shared `canvas_gesture_active` — the side-button guard, now moved to app.rs for both consumers); a focused text field keeps its own Ctrl+A (the `egui_wants_keyboard_input` gate); the Edit menu gains the always-enabled "Select All (Ctrl+A)" after Paste (§3.1); Tool Log records "Select all"; +5 tests (2 in app/selection/tests.rs, 3 in app/input/tests.rs — the Key-event path, the plain-A negative and the pending-gesture stand-down) |
| Extra: the docs-only gate exemption into AGENTS.md (owner 2026-11-20) | done — docs only | a `.md`-only diff runs `scripts/rules.sh` + the delivery byte-compares ONLY — no builds, no tests; the full gate stays for anything beyond `.md` (Rust, scripts, Cargo, flake, CI, web); comment-only `.rs` edits keep the `cargo check` quick loop |
| Extra: the web save downloads directly — rfd's fallback window gone (owner 2026-11-20) | done — gates + wasm check + driver green | the web Save dialog's confirm no longer routes through `rfd::AsyncFileDialog::save_file()` (its wasm backend pops the "click here to download your file" Ok/Cancel window): `file_io.rs::web::download_image` encodes → Blob (the format's MIME type, new `SaveFormat::mime_type`) → object URL → one synthetic click on a detached `<a download>` with the composed name → the URL revoked on a 10 s grace timer; js-sys/wasm-bindgen ride wasm-bindgen-futures' public re-exports (zero manifest additions; the web-sys line gains 8 feature gates); rfd stays only on the Open path; V47 born |
| Extra: the Save-dialog slider captions — the numbers explain themselves (owner 2026-11-20) | done — gates + wasm check + driver green | under EACH encoding knob a live caption names the CURRENT number's effect (the owner: the digits "were not obvious even to me"): PNG "<level> — stored raw / light packing / balanced packing / tight packing …" + the tail "The picture is identical at every level — the slider only trades file size against save speed."; JPEG "<quality> — near-perfect picture / high / medium / low quality …" + the tail "Lower = a smaller file, but the picture loses more detail."; pure bucket helpers exhaustively tested (every stop 0..=9 / 1..=100 names its own number), the two headless dialog render tests assert the captions; V49 born, closed verified in chat the same day |
| Extra: the Save-dialog layout pass — preview above the name, the dropdown, the distance-separated encoding group (owner 2026-11-20) | done — gates + wasm check + driver + dialog screenshots green | the owner reviewed the V49 captions and reshaped the dialog: "Saving as" ABOVE the File name field (the result reads first), the Folder row (native) DIRECTLY under it — the "what + where" cluster; the Format radios → a `egui::ComboBox` dropdown ("PNG image" / "JPEG image" — the knob and the preview re-compose on the pick); the encoding group [Lossless ABOVE the knob + the captions] separated by a 12 pt `GROUP_GAP` (vs the 3 pt row gap) so related controls read as one block; +2 layout-order tests over the REAL dialog; no encoding change — pixels/bytes as V48 saved; V50 born |
| Extra: the Save-dialog compression slider + the Lossless row (owner 2026-11-20) | done — gates + wasm check + driver green | the PNG row gains the "Compression" slider 0..=9 — the encoder's REAL stops (`CompressionType::Level`: 0 stores raw, 1..=9 the exact deflate effort; default 6 = flate2's balanced middle; file size + encode time trade, pixels NEVER, the round-trip test proves it) — and both formats gain the owner's "Lossless" row: a per-format LOCKED DISPLAY of the guarantee (PNG on — lossless by design; JPEG off — no lossless mode the pinned encoder could write nor browsers decode); JPEG keeps Quality; the dialog's choices ride a new `SaveOptions` through the native save AND the web download; V48 born |
| Extra: the language whitelist restored in the stamp + the non-English text translated to English repo-wide (owner 2026-11-24) | done — full gate green, zero non-English left (script-checked) | the whitelist line the 2026-11-18 rewording placed in the stamp had fallen out during later stamp updates — restored verbatim at the top of the stamp; every Russian owner quote across the docs, the src doc comments and the probe scripts' comments is English now (the «» → "…" attribution style kept), the whole `benchmarks/RESEARCH-fill-optimization.md` document translated; kept ON PURPOSE: `Bézier` (the standard English math term) and the `grüße.png` Unicode test fixture in `save_dialog/tests.rs` (it exercises non-ASCII byte handling — translating it would break the test); the µ/α/math symbols are symbols, not language; comment-only edits inside .rs (every changed line a comment line, diff-verified); zero Cyrillic + zero non-English letters repo-wide, script-checked |
| Extra: the English-only language whitelist promoted into AGENTS.md + the docs-only gate skip reconfirmed (owner 2026-11-25) | done — docs only | the whitelist rule that lived in the PROGRESS.md stamp (and fell out of it once) is now a durable AGENTS.md "Language" section — the repo/project whitelist has exactly ONE language, English (docs, code comments, scripts, log/debt entries, commit titles, app strings); the 2026-11-20 docs-only gate skip reconfirmed in Commands with the owner's 2026-11-25 wording: documentation-only work does NOT require building or testing; this round ran NO cargo command (owner: "no tests and no builds for now") — rules.sh green, the delivery byte-compares green; the Log compacted in the same edit (the two oldest entries moved verbatim to PROGRESS-archive.md, the heading carries the note) |
| Extra: AGENTS.md compacted to the rulebook budget — every rule kept, the narratives moved to their canonical homes (docs round, owner-approved skeleton) | done — comment-only .rs edits → rules.sh + cargo check green | 323 lines/64.8 KB → 182 lines/32 KB; owner-request narratives, verbatim quotes and date-stamped backstories stripped — dates kept ONLY where the date is the rule's identity (the scenarios/tests.rs lock, the history_tree.rs split deferral, the app.rs guard exemption); the per-module Repo-facts facts verified already at home in the module doc comments (app.rs's map, input.rs, selection.rs, tool_icons.rs, tree_window/paint.rs, fill_bench.rs, placement.rs, flake.nix — gap-checked fact by fact) + three comment-only gap patches (input.rs's doc gained the global Esc/Ctrl+A/fill-click facts, selection.rs's tolerance_from_percent gained the ONE-slider fact, windows.rs's doc names the select_panel child); the egui 0.37 quirks section moved VERBATIM (26 bullets byte-identical, diff-checked) to the new docs/agents/egui-quirks.md + the new Reading-routes row; the warm-target retirement, the CI description and the delivery mechanics each deduplicated to ONE canonical statement; the new "Maintenance" section states the ~150–200-line budget mirroring the log-entry budget |
| Extra: the session-start tooling stops lying — the --warm toolchain gate + the honest verdict, the driver's MCP startup probe, the windowfocus row (owner-picked PROBLEMS.md script fixes 1+2+5) | done — full gate green + live branch tests | the three PROBLEMS.md-documented lies fixed in the two dev scripts: `sandbox_check.sh --warm` gates the detached warm-up on cargo/rustup ("[NO] warm-up SKIPPED…" instead of a doomed job whose log claimed "finished (exit 0)" — the lie reproduced live at this session's start) and its verdict captures each rc before any $(date) resets $? ("finished (clippy 0, test 0)" / "warm-up FAILED (…) — verify.sh is NOT hot"); `visual_driver.py` gained a startup MCP probe (one initialize handshake, 5 s deadline, a loud DRIVER PROBE line + exit 3 on no-reply/EOF/bad path — the old silent exit 0 or hang-to-cap is dead; stdout line-buffered; the usage line documents the --features mcp requirement and the exit codes; mcp_smoke.py untouched); the GUI lane gained the windowfocus row (with a display `xdotool help` must list the subcommand, without one a [--] reminder, a loader-broken binary its own trap-13 [NO]) |
| Extra: Ctrl+A / Ctrl+S leave no panning tail — the WASD combo latch (owner 2026-11-24) | done — gates green, the regressions fail-first | the owner's bug report: Ctrl+S / Ctrl+A with Ctrl RELEASED first (the letter still held) panned — the 2026-11-20 modifier suppression keys on the CURRENT modifier state, so the hold's tail panned again; the owner asked for a ≥100 ms debounce. The fix is the camera's combo latch `PanKeyLatch` (`app/camera.rs`, state on `App` next to `pan`): a letter whose PRESS event arrives under an accelerator (Ctrl/⌘/Alt — the suppression's own set) is pan-dead for that physical press until the letter's own RELEASE — the suppression lives the whole remaining hold (strictly stronger than any time debounce; no point where the pan "escapes"), a fresh bare press pans instantly; generic over W/A/S/D and Ctrl/⌘/Alt (Ctrl+Shift+S and Ctrl+W/D covered the same way); Shift alone never latches (the 2026-11-20 rule). The latch scans the frame's RAW events (`i.raw.events` — nothing consumes them: the hotkeys' `consume_key` clears `i.events` only, egui 0.37 `count_and_consume_key`, verified against the installed 0.37.0 source), every `Event::Key` carries its own modifier stamp (no cross-frame tracking), the update runs before the `egui_wants_keyboard_input` gate so releases are never missed, repeats change nothing. +6 tests (NEW `app/camera/tests/latch.rs` — 4 pure + 2 integration through REAL `run_pass` frames in the app's order; `camera/tests.rs` split by topic per the 300-line guard); V83 born |

### 2026-12-02 — `Fix:` the fill icon's sixth pass — the clockwise re-tilt, the centered band, the drop from scratch (owner request; 3 candidates)

- **What:** the owner picked fifth-pass candidate 1 and asked for three
  more variants on top of it (translated from his chat Russian): the
  drop STILL does not read as a drop — deleted outright, a new one drawn
  FROM SCRATCH; the label stripe slightly WIDER and CENTERED on the
  bucket; the handle taken from Variant 1 unchanged, carried along; the
  whole can tilted a further +10..+15 deg CLOCKWISE, the handle riding
  along with it. The fifth pass's flaw found and fixed: the old drop's
  tip sat INSIDE the belly circle (3.83 below a 4.2 radius) — a ball
  with a bump. The new geometry, all pre-computed numerically: the
  can+handle rotated rigidly (candidate 1 at +12 deg — the axis 57 deg
  off horizontal, the handle lean 10 -> 22 deg off vertical); the band
  2.2 -> 2.9 wide, centered on the barrel (t 4.35..7.25 about the axis
  midpoint 5.8); three from-scratch teardrops, all 8.0 tall (the old
  drop's height, the one requested similarity), tips CLEAR of the belly:
  1 — the TEXTBOOK drop (2.9 belly, one gently concave cubic per flank
  arriving TANGENT to the circle at +-30 deg shoulders; needs the new
  `cubic_pts` primitive — one cubic leaves the tip near-vertical and
  arrives tangent where the fifth pass's two quads kinked); 2 — the
  PLUMP emoji drop (3.1 belly, +-32 deg shoulders, +10 deg tilt); 3 —
  the TANGENT streamline (straight flanks tangent to a 2.85 belly, +15
  deg tilt). Dev pipeline shortcut (owner authorization, this round
  too): the iterations ran on the ignored `icons_dump` raster test
  alone, the full gate once at the end. CANDIDATE 1 ships in the tree;
  candidates 2 and 3 are parked as ready swap-ins in the agent
  workspace (`fill_round6_candidates_2_3.rs`); the reply's PNG sheet
  carries all three.
- **Files:** `src/app/tool_icons/draw/tools.rs` (`draw_fill` split into
  the shared `draw_fill_can` + `draw_drop_textbook`),
  `src/app/tool_icons/primitives.rs` (+ `cubic_pts`, re-exported through
  `src/app/tool_icons.rs`; the `draw.rs` doc lists it),
  `src/app/tool_icons/tests/drawings.rs` (the fill test rewritten in
  place: the rotated-corner probes, the centered-band chord probes, the
  rigidly-rotated handle probes, the drop-from-scratch neck/belly/
  over-the-flank probes, the old-oversized-belly-gone probe),
  `DEBTS-verification.md` (V88 amended to the sixth pass),
  `PROGRESS.md`.
- **Verified:** a Python twin computed every hardcoded point (the
  rotated corners, the band chords, the handle top gap, each candidate's
  drop box — every belly bottom above b1 y ~20.0), and the three
  candidates iterated on REAL raster dumps (the ignored `icons_dump`
  test, 256 px + 24 px per candidate; an outline overlay over the first
  render exposed the pinch flaw of the initial take). FULL gate
  `bash scripts/verify.sh` ALL GREEN (26 s, hot): rules.sh HARD-green,
  fmt clean, clippy `-D warnings` (default + mcp + fill-bench), 420
  tests green (+ `--features mcp`). No wasm check — pure drawing code,
  no web-facing path.
- **Owner-checks:** V88 amended (the icon's look, native or web — now
  judging the SIXTH pass: the clockwise tilt, the centered band, the
  drop from scratch; plus the PICK among candidates 1/2/3). Open: V88,
  V87, V86, V85 (the 4 newest of 8 open).
- **Commit title:** `Fix: the fill icon's sixth pass — clockwise re-tilt, centered band, drop from scratch`

---

## Entries moved from PROGRESS.md 2026-12-15 (the second compaction the same day)

### 2026-12-14 — `Fix:` the Layers thumbnail's transparency checker covers only the fitted canvas miniature

- **What:** the owner's report (screenshots): on a 200×600 / 600×200 New document the
  thumbnail's checker filled the whole 4rem × 3rem box, so squares showed where the canvas
  miniature isn't and read as canvas pixels. Now the checker paints ONLY the letterboxed
  canvas miniature's rect (the same rect the fitted picture covers, 1:1) and the letterbox
  margins keep the plain row background — like the name column everywhere else; a fully
  transparent layer's miniature still shows the checker through it. The tiling moved into a
  pure helper (`checker_shapes(area, sq, base, alt)` — clipped edge tiles, corner parity
  kept) + the `CHECKER_SQUARE_PT` const; `layer_thumbnail` computes the fitted rect once and
  feeds it to both the checker and the picture.
- **Files:** src/app/layers_window.rs (the fix + the helper), src/app/layers_window/tests/thumb.rs (+5
  tests: the 600×200 / 200×600 area regression, edge clipping, tone parity, the empty-area
  guard), SPEC.md §3.6 (the checker-area wording), TIMING.md, DEBTS-verification.md (V114 born).
- **Verified:** full gate green (rules/fmt/clippy default+mcp+fill-bench; `cargo test --profile gates`
  490 default / 503 mcp = base 485/498 +5, 1 ignored; the base counts probed via a stash run);
  the headless Xvfb GUI probe GREEN against the real mcp binary (`--canvas-size 200x600`):
  the white Layer 1's thumbnail = the solid 16×48 white miniature with the row fill in the
  margins (no checker tones anywhere), and after MCP `add_layer` the transparent layer's
  checker lives ONLY in the 16 pt strip (tones 255/223, light theme), margins plain — both
  frames grabbed and pixel-checked; `scripts/visual_driver.py` all scenarios green (15 checks).
- **Owner-checks:** V114 — the Windows click-through of the checker area (folds into the
  V112 Layers-rework pass if it hasn't run yet).
- **Commit title:** `Fix: the Layers thumbnail's transparency checker covers only the fitted canvas miniature`

### 2026-12-16 — `Build:` the release web build minifies the favicon — a trunk post_build hook runs the new self-rooted scripts/svgmin helper

- **What:** the owner's request — minify the .svg at `trunk build --release` with the look unchanged, a
  new dependency allowed with a report, the icon staying release-only. The `post_build` hook (Trunk.toml)
  runs `cargo run --manifest-path scripts/svgmin/Cargo.toml`: the helper exits unless `TRUNK_PROFILE=release`
  (dev no-op — the intermediate dev unlock the owner offered was never needed), finds the staged
  `icon-<16-hex>.svg`, minifies it losslessly (usvg 0.45 parse → one-line write, coordinates/transform
  precision 9 — the first precision re-rendering the frozen icon PIXEL-EXACT at 512/256/128/64/32/16 px;
  21740 → 10109 bytes, −53.5 %), renames it to its own sha384 content hash and refreshes the staged
  index.html link's href + integrity (the page's comment block itself mentions the tag pattern, so the
  patcher keys on the exact href, never the text). Any staging inconsistency fails the build loudly.
- **Files:** NEW `scripts/svgmin/` (self-rooted crate: Cargo.toml + Cargo.lock + src/main.rs +
  src/tests.rs); `Trunk.toml` (the hook + docs); `web/index.html` (comment); `SPEC.md` §1 row + §8;
  `TIMING.md` row; `.gitignore` (+`/scripts/svgmin/target`); `DEBTS-verification.md` (V121).
- **Dependencies (the owner's report ask):** ADDED `sha2` 0.10 + `base64` 0.22 — integrity-digest
  recompute only, build-time only, in the helper's OWN lock (the main crate's Cargo.toml/Cargo.lock and
  the flake untouched). NOT added: `svgo` (a Node.js toolchain requirement on every release lane) and
  `svg-hush` (an extra crate) — the usvg round-trip rides the ALREADY-PINNED usvg 0.45 line (zero new SVG
  implementations) and lands pixel-exact, so nothing heavier is justified.
- **Verified:** `bash scripts/verify.sh` ALL GATES GREEN 35 s (rules + fmt + clippy default/mcp/fill-bench
  + cargo test 522 default / 535 mcp — the root crate untouched); `cargo test --manifest-path
  scripts/svgmin/Cargo.toml` 10 green; `trunk build --release` green with the hook line (21740 → 10109
  bytes, now icon-9025726d34037fd5.svg; the dist digest re-verified against the file bytes); `trunk build`
  (dev) green with the favicon byte-identical (21740 B, original hash, hook silent).
- **Owner-checks:** V121 born (the minified favicon in a REAL browser + one `nix run .#web-build-release`
  on his machine — the hook's cargo-run path under the flake lane).
- **Commit title:** `Build: the release web build minifies the favicon — a trunk post_build hook runs the self-rooted scripts/svgmin helper (usvg round-trip, pixel-exact look, -53.5 %); dev builds stay byte-identical`

### 2026-12-18 — `Feat:` the layer transparency slider — the row's name column stacks the name and the slider below it (the name field's width, 0..=100, no labels, the hover tooltip names it), the composite scales the layer's premultiplied pixels by opacity/100 (owner request in chat)

- **What:** every layer gains OPACITY — `Layer::opacity` (u8 0..=100, default 100: every
  layer starts fully opaque). DISPLAY state, not history: like visibility, undo/redo restore
  pixels and never touch it; no Tool Log row (a live slider would flood the log). The row's
  NAME column stacks TWO bands: the name on top (the row's top half — the inline rename editor
  sits there too) and the transparency slider below — `row_paint::opacity_slider_rect` (pure,
  tested): starts at the row's midline (`NAME_BAND_H` = ROW_HEIGHT/2), owns the row's
  remainder, and is EXACTLY the name field's width (`name_column_width` — the former inline
  name-label math extracted; the 60-pt floor holds for the slider too). The widget is egui's
  bare `Slider::new(opacity, 0..=100).show_value(false)` — the Tolerance slider's label-less
  convention: no value, no caption, no min/max text — and `on_hover_text(OPACITY_SLIDER_TOOLTIP)`
  names it on hover ("Layer opacity"). The value flows `slider.changed()` →
  `LayerRequest::opacity` → `App::set_layer_opacity` (a no-op value skips the re-blend):
  `LayerStack::set_opacity` writes the state, `refresh_composite` re-blends, `dirty` flips.
  The composite applies the opacity INSIDE the blend: `scale_premultiplied` multiplies every
  premultiplied byte by opacity/100 — ONE integer rounding factor `(v·op + 50)/100` for all
  four channels, so the premultiplied invariant color ≤ alpha survives; the opaque copy
  shortcut holds ONLY at opacity 100; opacity 0 skips the layer in `composite` outright. 100
  is the bit-exact identity (the pre-feature bytes — pinned by the exact-value tests).
  Thumbnails stay UNDIMMED (the miniature shows the layer's own pixels, not its composite
  contribution); a slider click/drag never selects, renames or reorders the row (the eye's
  own-click rule — the later widget wins the hit test; tested).
- **Files:** `src/layers.rs` (the opacity field + getter + `set_opacity` + the two Layer
  construction sites), `src/layers/composite.rs` (the opacity-aware blend — `blend_region`
  takes the `&Layer` now), `src/app/layers_window.rs` (`NAME_BAND_H`, `OPACITY_SLIDER_TOOLTIP`,
  the request field, the display snapshot grew to a 3-tuple), `src/app/layers_window/row_paint.rs`
  (the slider + the name-column helpers), `src/app/layers_window/toolbar.rs` (the request arm
  + `set_layer_opacity`), `SPEC.md` §3.6 (the slider law, same edit). Tests:
  `src/layers/tests.rs` (+1 the defaults + set_opacity), `src/layers/tests/composite.rs`
  (+2 opacity laws), `src/app/layers_window/tests/opacity.rs` (NEW — +4: the geometry, the
  click's value, the no-side-effect rule, the hover tooltip) and `tests.rs` (the mod + header).
- **Dependencies:** none added, none changed.
- **Verified:** full gate green (`bash scripts/verify.sh`: HARD rules green, fmt clean,
  clippy default/mcp/fill-bench `-D warnings` clean, cargo test **566 default / 579 mcp**,
  1 ignored) — 49 s hot. The GUI-visible feature's rider: `scripts/visual_driver.py` ALL
  SCENARIOS GREEN through the real mcp binary under Xvfb, plus a screenshot probe (MCP
  `add_layer` + ffmpeg x11grab frame) confirming the LOOK — two rows, the slider under each
  name at the name column's width, the handle at 100, no stray labels. TIMING.md: cold
  `cargo check` 1m 23s, cold `cargo build --features mcp` 1m 40s.
- **Owner-checks:** V130 born — the human pass of the slider on Windows (the drag feel, the
  tooltip, the canvas dimming LIVE, Save honoring the opacity, both themes).
- **Commit title:** `Feat: the layer transparency slider — the row's name column stacks the name and the slider below it (the name field's width, 0..=100, no labels, the hover tooltip names it), the composite scales the layer's premultiplied pixels by opacity/100`

### 2026-12-17 — `Debts:` V119–V129 verified in one chat batch — the open table keeps V106, V80 (+ the V32 anchor)

- **What:** the owner verified ELEVEN open checks in one chat message; their rows left the
  open table of DEBTS-verification.md for the Resolved list in the same edit (one batch
  note groups them: the canvas-size pseudo-row family V124/V127/V129, the size-model
  rework + the anchor grid V125/V126, the tree-scroll cosmetics V128, the Layers
  window's first-open position V123, the Tool Log hidden-by-default pass V122, the web
  passes V120/V121 and the post-split smoke V119). The open table now holds V106 (nix
  build after the winresource/resvg lock bump), V80 (the permission-locked fill/wand
  bench) and the verified V32 anchor row. DEBTS-functional.md untouched — F26..F5 all
  stay open; the 4-newest ask becomes V106, V80, F26, F24.
- **Files:** DEBTS-verification.md, PROGRESS.md (this entry + the snapshot row + the
  ELEVENTH compaction — the 2026-12-16 size-model entry moved verbatim to
  PROGRESS-archive.md).
- **Dependencies:** none added, none changed.
- **Verified:** docs-only round — the diff touches only `.md` files, so the done-gate is
  `scripts/rules.sh` ALONE (HARD RULES GREEN; no cargo ran — no fmt/clippy/test, the
  cold toolchain install skipped per the docs-only shortcut) plus the delivery
  byte-compares (worktree vs patched base vs unpacked zip, via `scripts/deliver.sh`).
- **Owner-checks:** none new. The live open checks are V106 and V80; V80 stays
  permission-locked (the agent runs the bench only on the owner's explicit instruction).
- **Commit title:** `Debts: V119-V129 verified in one chat batch — the open table keeps V106, V80 (+ the V32 anchor)`


## Status-snapshot rows — compacted from PROGRESS.md 2026-12-22 (the ~200-line file budget; milestone rows stay in the snapshot)

| Fix: the generated icons compress properly — a per-size PNG encoder search replaces the near-uncompressed Fast lane (owner report 2026-12-15) | done — full gate green (519 default / 532 mcp) | tiny-skia's `encode_png` rode png's `Fast` lane (fdeflate): the icon's gradients encoded NEARLY UNCOMPRESSED (256 px = 18056 bytes vs 7955 achievable). build.rs now encodes through a deterministic per-size search: 6 filter modes × 2 deflate levels, smallest wins (winners None+Default 16–64 px, None+Best 128/256 px; miniz_oxide's levels are NOT size-monotonic — level 6 beat 8 AND 9 on the identical 256 px stream). Measured: the .ico ladder 33364 → 17529 bytes (−47.5 %), the window PNG −56 %, ~50 ms per icon build; the demultiplication verified BYTE-EXACT against the old encoder. `png` 0.17 joins [build-dependencies] unified with tiny-skia's own (zero new crates, owner-approved); SPEC §1 row; +1 test (the shipped bytes must beat a Fast+Sub re-encode of the same pixels) |
| Refactor: the second split round — camera, input, app/selection + the touch_takeover_web tests come apart along their task seams (agent-context economy, pure code motion) | done — full gate green, test counts byte-identical (518 default / 531 mcp) | `app/camera.rs` 742 → parent + `pan`/`zoom`/`touch`; `app/input.rs` 918 → parent + `hotkeys`/`stroke`/`pick_fill`/`touch_takeover`; `app/selection.rs` 736 → parent + `gesture`/`move_drag`/`ops`/`overlay`; `camera/tests/touch_takeover_web.rs` 1197 → 6 topics + `common`. Every file of the round-1 next-round list is now under guard; `app.rs` doc paths repointed. V119 born. |
| Refactor: the owner-approved split round — the six biggest over-guard files come apart along their task seams (agent-context economy, pure code motion) | done — full gate green, test counts byte-identical (518 default / 531 mcp) | `app/layers_window.rs` 1619 → parent + `row_paint`/`thumbnail`/`toolbar`/`viewport` (each maps to one Layers task type); `selection.rs` 1213 → parent(core+ants) + `region`/`flood`/`pixels`; `tools/shapes.rs` 1158 → parent(entries+scratches) + `open_stroke`/`outline`; `input/tests.rs` 932 → 6 topics + `common`; `selection/tests.rs` 807 → 5 topics + `common`; `preview/tests.rs` 715 → 6 topics. External `crate::selection::*` / `tools::shapes::*` paths preserved via re-exports — call sites untouched. Remaining over-guard files = the next-round proposal (camera 742, input 918, app/selection 736, touch_takeover_web tests 1197 lead it); history_tree.rs stays owner-deferred. V118 born. |
| Fix: the Layers follow-up — the miniature border stops bleeding, the height drag follows the pointer with no size cap, the shrunk window stays shrunk, faster edge autoscroll (owner report 2026-12-15) | done — full gate green + the Xvfb pixel probe green (the corner: pure blue/gray/white, zero blends) | The miniature's cutters + border are HARD-EDGED MESHES (`miniature_corner_cutters` → a Mesh fan, the new `miniature_border_ring` → a concentric annulus strip; shared `arc_points` samples, the fitted rect pixel-snapped) — the feathered shapes' ~50 %-alpha arc and inward fringe let the content bleed past the border (2 new egui quirks). The height drag: the ½-screen `max_height` cap GONE; the dragged edge follows the pointer via the `LayerHeightDrag` latch + `set_window_pivot_y` (egui's pivot re-anchor pinned the corner with a lagging size — the window "moved" instead; a new egui quirk). A shrunk window STAYS shrunk: the user-mode viewport caps at the offered height MINUS the measured toolbar reserve (`layer_toolbar_height`, `layers_scroll_max_height`) — the unbounded viewport grew the window +32 pt/frame forever (a new egui quirk). Edge autoscroll 240 → 480 pt/s. +7 tests (518 default / 531 mcp); tests/resize.rs split by topic; V117 born, V116 marked failed. |
| Fix: the Layers round — the thumbnail's corner specks, the height resize, the drag cursors, the insertion-line pair, the edge autoscroll, F2 rename (owner report 2026-12-15) | done — full gate green + the Xvfb GUI probes green (cutters/resize/F2 pixel-verified) | The miniature's square corner tips are CUT back to the border's arc with per-corner polygons in the ROW's own fill (`miniature_corner_cutters`; the selected row's light/dark checker specks gone, the PathShape-fan fact in egui-quirks.md). The window's HEIGHT resizes (`resizable([false, true])` + min/max brackets; the list hugs min(content, 5.5 rows, ½ screen) UNTIL the first height drag — then fills the user's size, session-lifetime flag). Row hover = the DEFAULT arrow, a live drag = the POINTER hand (grab/grabbing out). The drag paints the clamp PAIR: the hovered row's top edge + the dragged row's bottom edge. A drag within 24 pt of the viewport edge autoscrolls (240 pt/s, `scroll_with_delta` inside the scroll's own closure — no cross-window leak). F2 (§3.9) opens the inline rename of the ACTIVE layer. +15 tests (511 default / 524 mcp); SPEC §3.6+§3.9 reworded; V116 born. |
| Feat: the Layers window polish — the list scrolls, the miniature border, the drag cursors, the paint-only insertion line (owner request 2026-12-14) | done — full gate green + the headless GUI probe green | Viewport = min(content, 5.5 rows, ½ screen) (`layers_list_max_height` + the y auto-shrink; the window hugs content every frame — the Resize per-axis fact recorded in egui-quirks.md); 1 pt 0.25rem-rounded border over the miniature; Grab on row hover / Grabbing live / PointingHand on +/×; the drag paints a 2 pt selection-STROKE-colored line with end caps at the hovered row's top edge — paint-only, no layout shift. +6 tests (496/509 mcp); SPEC §3.6 reworded; F26 + V115 born. |
| Fix: the Layers thumbnail's transparency checker covers only the fitted canvas miniature (owner report 2026-12-14) | done — full gate green + the headless GUI probe green | The checker (extreme-bg ± one gray step, 4 pt squares) paints ONLY the letterboxed canvas miniature's rect — the margins keep the plain row background (the box-wide checker read as canvas pixels on 200×600 / 600×200). Pure `checker_shapes` helper + `CHECKER_SQUARE_PT`; +5 tests (490/503 mcp); SPEC §3.6 reworded; V114 born. |
| Extra: macOS builds — the CI lane ships arm64 + intel + universal .app zips (owner request 2026-12-11) | done — build-tooling/docs round; full gate green | NO Rust changes (the code compiles for macOS unchanged: the platform branches are `cfg!()` macros, `platform_label` already reports "macOS", rfd dispatches its native dialogs to the main thread itself, winit's wayland/x11 crates are target-gated away on macOS); NEW `.github/workflows/macos.yml` — manual dispatch on a macos-15 arm64 runner: pinned toolchain + both targets → unit tests native on arm64 (fail fast) → release builds aarch64-apple-darwin + x86_64-apple-darwin (cross-compiled) → lipo universal → unsigned Russet.app bundles (Info.plist + icns from build.rs's OUT_DIR icon.png) → three zips → prerelease ("create release" off = artifacts-only dry run); README gains the macOS section, SPEC §6 narrows "macOS and Linux builds/CI" to Linux-only by exception, §8 carries the lane; V113 born |
| Extra: the Layers window reworked — letterboxed per-layer thumbnails, uniform row heights, the bottom toolbar (+/×/▲▼ on the ACTIVE layer), left-drag reordering, the RMB context menu (owner request 2026-12-11) | done — full gate green (485 default / 498 mcp, +18 tests); wasm check green | rows show eye + thumbnail + name back-to-back at ONE uniform height (56 pt); the thumbnail letterboxes the layer's pixmap into a fixed 4rem × 3rem box (64 × 48 pt, the §3.11 rem convention), box-average resample in PREMULTIPLIED space over a transparency checker (the theme's extreme background ± one gray step), the texture keyed by the layer's (size, head node id) — document-wide-unique node ids make an equal key IS equal pixels; the per-row ×/▲/▼ are GONE (the bottom toolbar owns add/delete/move for the ACTIVE layer, `+` renamed from "+ Add layer", × keeps the confirm dialog); a PRIMARY-button drag reorders the stack LIVE (the decision runs POST-pass over the rendered row rects; one "Layer moved" Tool Log row per drag; the dragged layer stays active); a right-click opens the context menu at the pointer — Rename / Show-Hide / Move to Top / Move to Bottom / Delete layer, all acting on THAT row's layer; the rename editor takes focus when it appears (a fresh egui TextEdit is never auto-focused — the typing went nowhere before). Durable laws: SPEC §3.6; V112 born |
| Extra: the web release build sets the favicon — the frozen SVG rides the page via trunk's icon pipeline (owner request 2026-12-10) | done — full gate green (467 default / 480 mcp, +1 test); wasm check green; the trunk release-build proof green | `web/index.html` links the frozen `assets/made-without-ai/icon.svg` through trunk's icon pipeline — dist receives it content-hashed and byte-identical (sha256 pinned in the log), the tag rewritten to `<link rel="icon" href="/icon-<hash>.svg">` + a sha384 integrity digest; no generated binary (browsers rasterize the SVG — the no-icon-binaries law carries over); trunk serve emits the same link (no profile-conditional HTML). F24's web slice paid, the Linux slice stays; V111 carries the browser check |
| Extra: the collapsed Palette strip lost its background — the first cut's `Frame::NONE` suppressed the strip's own paint too (owner report 2026-12-10: "V110 стало хуже") | done — full gate green (466 default / 479 mcp, +1 test); wasm check green; the Xvfb GUI probes green (the collapse check + the Palette strip pixel probe) | ROOT CAUSE: egui resolves the title strip's paint frame as `title_frame.unwrap_or(window_frame)` (`window.rs::show_dyn`) — the Palette window carried no explicit `.title_frame`, so suppressing the window frame with `Frame::NONE` while collapsed erased the strip's fill+stroke too (bare title text on the desktop; at best a radius-0 strokeless topmost-highlight fill). Tools survived — its `tools_title_frame` is explicit since variant A2. FIX: `palette_window_builder` passes `.title_frame(Frame::window(&ctx.global_style()))` — byte-identical to the implicit default while expanded, the strip's paint source while collapsed; the `window_frame_unless_collapsed` suppression itself unchanged (the left-edge pixels stay fixed). Durable law amended in egui-quirks.md: a suppressed window frame REQUIRES an explicit title frame. The new strip-background test proven RED on the builder without the fix. V110 re-worded; V109+V107 verified (owner: "Проверил V109 V107") |
| Extra: the collapsed auto-sized windows' window-frame sliver — Tools/Palette grew gray pixels at the strip's left edge (owner report 2026-12-10) | done — full gate green (465 default / 478 mcp, +4 tests); wasm check green; the Xvfb visual-driver pass green | ROOT CAUSE (pixel-measured headless): `title_ui` clamps the strip's cursor advance to ZERO WIDTH for auto-sized windows, and a collapsed window has no body — the window's AREA rect degenerates to a ~stroke-width sliver ([[8 382] - [10 418]] against the strip's own painted [[8 382] - [85 418]]) and the window frame still paints fill+stroke on it: a rounded rect (radius 6) narrower than its own corner radius tessellates into a self-intersecting path whose ink lands past the strip's rounded corners at the left edge. Tool Log/Layers/History Tree (default_width, not auto-sized) never degenerate. FIX: `windows.rs::window_frame_unless_collapsed` feeds the Tools/Palette builders `Frame::NONE` while the animated openness is 0 (read BEFORE show — safe: egui's `animate_value` is pure per frame); the strip's own paint carries the same fill/stroke/rounding, so the collapsed look is pixel-identical; expanded and mid-animation frames keep the normal frame. `palette_window_builder` extracted (pure motion, mirroring `tools_window_builder`). Durable law: egui-quirks.md. Both regression tests proven RED on the un-fixed builders; V110 born |
| Extra: the release build prints the Explorer-restart hint — the owner's cache verdict (the icon bytes were correct; the shell cache drew the old picture) | done — full gate green (461 default / 474 mcp, 1 ignored); wasm skipped (nothing web-facing) | build.rs's WINDOWS+RELEASE lane prints, after winresource's compile, the embedded-icon note + the cache warning + a restart one-liner that works in BOTH cmd.exe and Windows PowerShell 5.1 (`cmd /c "taskkill /f /im explorer.exe & start explorer.exe"` — `&&` is no statement separator in PS 5.1, `;` is no command separator in cmd, so the restart rides one `cmd /c` child); cargo re-plays cached build-script warnings on every build (probed on the pinned toolchain), so the hint is not lost between icon-input changes; V109 born |
| Extra: the icon round's third pass — resvg APPROVED (F25 paid), the .gitignore icon guards REVERTED (the owner: a fixed name there could shadow his own future files), the delivery rebuilt as ONE patch, no commit | done — full gate green (461 default / 474 mcp, 1 ignored); wasm skipped (nothing web-facing) | .gitignore is back to the base `/target` `/dist` `/result` trio — and no ignore entries are NEEDED: the artifacts are written into OUT_DIR (`target/<lane>/build/russet-*/out/`), which the base `/target` rule already covers, so nothing icon-like can appear in `assets/` BY CONSTRUCTION; the generated bytes re-verified (7 PNG entries, the 256 px entry == the window PNG, the sun's stripes + the brush visible at every size down to 16 px); the owner's "exe still wrong" report traced to the pre-patch exe (the first delivery's cairosvg render — the resvg patch was not applied/built yet); V107/V108 stay the owner's look-checks |
| Extra: the icon binaries left the repo — build.rs + resvg generate them into `target` at build time (the owner's mismatch report; the render matches Chrome pixel-for-pixel) | done — full gate green (461 default / 474 mcp, +3 new icon-pipeline tests); wasm skipped (nothing web-facing) | `build.rs` renders the frozen SVG per size into OUT_DIR on every lane (rerun only on SVG changes); the exe resource stays WINDOWS+RELEASE; F25 born (the resvg approval ask), V107/V108 born; the cairosvg defect logged in PROBLEMS.md |
| Extra: the debt bookkeeping round — V96-V102 verified in one batch, V46 closed by decision (no X11 leg), V30 closed and the OWNER-LOCKED scenario suite commented out in full for the rework (F23 born) (owner verdicts 2026-12-08) | done — full gate green (471 mcp / 458 default, 1 ignored); the 8 scenario tests left both lanes BY DESIGN; wasm skipped (nothing web-facing) | `src/app/scenarios/tests.rs` is wrapped in ONE block comment byte-verbatim (725→737 lines; nothing compiles or runs from it until the owner's full rework); the shim `app/scenarios.rs` keeps `mod tests;` mounted (compiles empty) and comments its test-only `use super::App;`; AGENTS.md "Tests" rule 7 amended with one line; DEBTS-verification.md: the seven + V46 + V30 moved to Resolved (the open table holds V80 + the V32 anchor); DEBTS-functional.md: F23 born; TIMING.md: 2 rows + the 5-newest prune |
| Extra: the delivery artifacts' mode-churn fix — the owner's "все файлы поменялись когда содержимое не поменялось" (owner report 2026-12-07) | done — full gate green (479 mcp / 467 default); wasm check green | ROOT CAUSE: this sandbox's clone came up with the +x bit on all 175 tracked files (core.filemode on, umask 022), so `git diff` vs the base carried 175 pure-mode hunks (`old mode 100644 / new mode 100755`, zero content) — the user's git after `git apply` then reported EVERY file modified with unchanged content; the zip stored the same +x on 234 entries (unpacking flips the tree the same way), and BOTH old byte-compares compared CONTENT only, so nothing caught it. FIX (scripts/deliver.sh): (1) MODE HYGIENE before staging — every tracked file's mode normalized to the base's (new untracked files 0644); (2) the MODE-CHURN GUARD — a patch with a mode-only diff entry (old/new mode lines, no content hunks) fails the delivery; (3) the ZIP-MODE GUARD — +x stored on any file the base ships 0644 fails; (4) the byte-compares gained MODE twins (patched-base <-> worktree and unpacked zip <-> worktree both compare `%m %p` now) — an intended mode change must be stated to the owner, never silently shipped. The rebuilt patch: 14 files, ZERO mode lines; the zip: +x only on the five scripts the base itself ships 755. The sandbox recycle ALSO reset the worktree mid-round — the V103 edits replayed from the session history (the replay scripts persisted under /home/z/my-project/scripts/), the toolchain reinstalled, the gate re-run green. USER-SIDE RECOVERY of a tree already touched by the old artifacts: `git checkout -- .` restores the index's modes for mode-only changes (or `git reset --hard` on a clean tree), then re-apply the new patch |
| Extra: the multi-calque line preview + the unified caps painter + the size-adaptive disks + the rubber suppression during grabs (owner request 2026-12-07) | done — full gate green (479 mcp / 467 default, +10 tests); wasm check green | the owner's optimization round, four parts. (1) THE MULTI-CALQUE PREVIEW (`app/preview/layers.rs`): the pending multi-point line paints through SPLIT layers — the frozen PREFIX (head up to the split anchor; rebuilt ONCE per click) and, while a middle vertex/handle is grabbed, the frozen SUFFIX (rebuilt ONCE per grab start) as cached canvas-resolution textures, the live TAIL re-rendered per frame into a scratch whose box stays a fraction of the line's — the per-frame fill AND upload both shrink from the whole line to the tail (the owner's "перерисовывать только ту часть, которая изменяется"); a junction anchor never sits next to a moving piece (its two segments stable — the plan puts the junction one anchor beyond the unstable range), junction ends butt-cut with ONE full disk on the static side and both sides extending across smooth turns from the SAME fixed step pair (`layers::junction_steps`); translucent ink falls back to the whole-line scratch (the junction overlap would double-blend); a collapsed tail likewise; the commit untouched (one fill on the layer). (2) THE UNIFIED CAPS PAINTER (`shapes.rs::paint_open_stroke`): EVERY caps combination = ONE silhouette fill — the library-stroker lanes (both-on/both-off shortcuts) are gone, one kitchen for cap and no-cap alike (the owner's "меньше плодить разного кода"), and the stroker's fold-hole class cannot touch the open lines anymore. (3) THE SIZE-ADAPTIVE DISKS (`shapes.rs::disk_steps`): every sampled disk's chord count follows its radius — the chord sag stays under 0.1 px at ANY radius up to the 10 000 width clamp (the owner's angularity report: the fixed counts went polygonal past a manually-typed 100). (4) THE RUBBER SUPPRESSION: the presumed place of the next node does not paint while an EXISTING node or handle is grabbed (the owner's "он мешает видеть перетаскиваемое"; the pure `overlay.rs::rubber_paints`). The parity net `app/preview/layers/tests.rs` pins the contract: the split may miss no more of the library's round-join ground truth than the whole-chain render does, and beyond the junction AA overlap + the tail's fold regrouping the rasters agree structurally; the plan's junction-stability invariant is asserted for EVERY (n, grab) pair; the debt for the RGBA calque's own speedup research is filed in DEBTS-functional.md (the owner: "я уверен что можно, нужно только потом придумать как"); durable laws: SPEC §3.2; V103 born |
| Extra: the stubby-dash pass — caps are half-disks; a dash shorter than the half-width keeps its exact flat cut (owner report 2026-12-07) | done — full gate green (470 mcp / 457 default, +1 test) |
| Extra: the single-cap wedge fix (owner report 2026-12-06, two screenshots) | superseded by the returning-segment fix the same day — its seam tests stay green under the union scheme; V98 re-check stays valid |
| Extra: the history tree's line rows draw their drawn mode's icon — straight / curve / Bezier marks (owner request 2026-12-06) | done — full gate green (460 mcp / 447 default, +2 tests); wasm check green | the tree row could not say WHICH line drew it — all three modes collapsed into one `ActionKind::Line` emblem; the fix mirrors the Shape-kind payload of 2026-12-03: `ActionKind::Line(LineMode)` (Straight/Curve/Bezier), the row draws the Line panel's MODE-BUTTON mark (the unbent segment / the sharp zigzag / the smooth emblem) from the tree atlas's new trio (`TREE_LINE_ICONS`, `tree_line_texture_id`, `tree_line_preview` — the SAME pictures the panel buttons draw), the Tool Log's Line/Curve/Bezier words and the fallback labels carry the same distinction; the write sites carry the mode (the straight drag = Straight by construction, the polyline commit = the gesture's mode); +2 tests (the atlas trio: distinct textures, row size, ink; the write-side mode-on-node pin), the atlas count pins updated (41→44 uploads, the rebuild 40→43); durable law: SPEC §3.6; V97 born |
| Extra: the small-shape hole at huge widths — the fold-safe silhouette band (owner report 2026-12-06) | done — full gate green (458 mcp / 445 default, +2 tests); wasm check green | at Size 100 a shape smaller than the band rendered as a ring with a bogus uncovered middle (the owner's screenshot): tiny-skia's stroker FOLDS when the inward offset exceeds the flatter end's curvature radius — the folded inner contour excludes the interior the true band covers; the fix: `shapes.rs::stroke_folds` detects the fold and the band paints through `paint_silhouette_band` — [bounds + reach] minus [bounds − reach], exact for circles/axes, smooth everywhere, SOLID when the band swallows the shape (the owner's "no hole at small sizes"); rects and fold-free ellipses keep the exact stroked rendering (the V53-verified look unchanged); the commit and the preview share the body, so both heal together; V96 amended, re-check pending |
| Extra: the shape preview joins the commit's own raster — the size-100 ellipse's preview spikes gone (owner request 2026-12-06) | done — full gate green (456 mcp / 443 default, +3 tests); wasm check green | the screenshots' bowtie fans were egui's feathered stroke self-intersecting (the shrunk outline inverting inside the oval at width 100); the fix: the Shape preview runs `tools::shape_scratch` — the SAME fill-then-outline paint body, canvas crop and selection mask the commit runs, uploaded as the overlay texture (the line gestures' 2026-12-05 mechanism, extended); BOTH kinds covered and the diameter-circle flag mirrors the commit's corner conversion; the paint body was extracted (`paint_shape`) so the commit and the preview share one construction; durable law: SPEC §3.2; V96 born |
| Extra: the line rework — Bezier mode, pre-commit vertex editing, per-end caps, round joins, the preview = the commit's own raster (owner request 2026-12-06) | done — full gate green (453 mcp / 440 default, +13 tests); wasm check green; the icon dump looked at | the screenshots' two defects die by construction: the preview is now the COMMIT'S OWN RASTERIZER (an off-layer scratch uploaded as a texture — same path builders/painter/canvas crop/selection mask), so it cannot differ; the committed corners stroke with `LineJoin::Round` (the miter spikes gone; the Shape rectangle keeps its miter); the Bezier joins `LineMode` (click = corner anchor, press–drag = the symmetric handle pull; Enter/double-click commits); anchors and handles DRAG before the commit (the pure `grab_at`: handles first, 8-pt screen radius); the caps row = two checkbox-buttons (start/end; checked = rounded, unchecked = butt — the outward half-disk fill never overlaps the stroke body, translucent-safe); the icon swap: the Bezier button strokes the tool emblem, the polyline carries a NEW sharp zigzag; durable law: SPEC §3.2; V95 born |
| Extra: the no-op gesture rule — nothing written on the canvas records no history node (owner request 2026-12-05) | done — full gate green (443 mcp / 430 default, +16 tests, 11 proven RED before the fix) | the Fill tool's zero-written-bbox guard generalized to every gesture: pencil/brush/eraser off-canvas or fully-masked strokes, Line/Shape/Curve no-write drags, out-of-canvas/masked-out Text, the Select move's zero-offset click — all record no node and no Tool Log row now; the paint primitives report their writes honestly (`draw_segment`/`rasterize_smooth_pieces`/`composite_region`/`rasterize_text` return `None` on a no-write), the commits gate on the write; `rasterize_text`'s out-of-bounds bbox tracking (a garbage rect for an off-canvas anchor) fixed on the way; the durable law lives in SPEC §3.5/§3.6/§3.13 + the `input.rs` header; V94 born |
| Extra: the asset folder is renamed to assets/made-without-ai/ (the owner's verbatim pick); V92/V91/V85/V81 verified, V8 closed by decision, the lingering verified rows leave the open table (V32 stays as its anchor note requires) | done — rules.sh HARD-green; delivery byte-compares green; cargo gates NOT run (the owner's standing order for the asset/docs rounds) | the drawing lives at `assets/made-without-ai/icon.svg` (bytes untouched, sha256 b3b50c6e…); the ask convention drops age flags (AGENTS.md "Debts" rule 2 amended); V93 carries the name sign-off incl. the verbatim-typo flag |
| Extra: the icon drawing moves into assets/hand-drawn/ — the folder name carries the human-authorship marker, the round-1 README is dropped (owner correction: only the ICON is hand-made, not everything under assets/) | done — rules.sh HARD-green; delivery byte-compares green; the cargo gates NOT run (the owner's standing no-build/no-test order for the asset rounds — the diff carries no Rust/Cargo/web content) | the drawing now lives at `assets/hand-drawn/icon.svg` (byte-identical, sha256 b3b50c6e…); the folder name itself states the provenance, so no README rides next to it (the owner's preference); V93 amended to the new path + the naming decision |
| Extra: the owner's hand-drawn app-icon SVG lands in assets/ (asset-only round — no code, no build, no tests on the owner's order) | done — rules.sh HARD-green; delivery byte-compares green; the cargo gates deliberately NOT run (the owner's no-build/no-test round — the diff carries no Rust/Cargo/web content) | the owner's 512×512 Inkscape drawing shipped BYTE-IDENTICAL as `assets/icon.svg` (sha256 b3b50c6e…; the future APPLICATION icon — nothing consumes it yet, the wiring is a later task); the NEW top-level `assets/` dir (the AGENTS.md no-new-top-level-dirs rule — the owner's sign-off pending) carries `assets/README.md` — the durable provenance marker: the image is HAND-DRAWN BY THE OWNER, a human, NOT AI-generated; V93 born |
| Extra: the icon quads snap to the physical pixel grid — the fractional-scale blur fixed (owner request 2026-12-03) | done — full gate green (427 tests); +3 tests (the pure snap contract, the button-mesh integration, the tree-row-mesh integration), RED-before-fix proven live; both GUI probes + a 1.25× smoke green | egui's tessellator rounds TEXT and RECT shapes but passes IMAGE MESHES through VERBATIM — the icon quads landed on layout-derived fractional physical pixels and the LINEAR sampler blended neighboring texels into every edge (plus a fractional quad SIZE — 24 pt × 1.1 = 26.4 px over the 26 px raster — resampled the whole picture): the owner's blur. egui's own SVG cure studied in the installed sources (`Image::paint_at`: `rect.round_to_pixels(ppp)`, then rasterize at EXACTLY `(ppp × rect.size()).round()` pixels — "important for getting crisp SVGs"; the egui_extras loader renders through resvg at precisely the requested pixel size) and ADAPTED to the pre-rasterized atlas: the new `tool_icons::paint_icon` snaps the quad's top-left to an integral PHYSICAL pixel and its size to the raster's own pixel count — one texel per pixel at ANY scale, ≤0.75 px center drift; both icon paint sites (the buttons, the tree rows) ride it, the canvas/checker quads untouched (their zoom machinery is deliberate). The quirk lands in `docs/agents/egui-quirks.md`; V92 born |
| Extra: the history tree's icon rows gain the fill, the shapes (square/circle by the DRAWN kind), the line and the text (owner request 2026-12-03) | done — full gate green (424 tests); +2 tests (the row-icon mapping table, the tree shape-pair atlas test); the GUI probe extended and green | a shape commit now RECORDS its kind (`ActionKind::Shape(ShapeKind)` — the payload pattern, the Tool Log's Rectangle/Ellipse distinction already carried), so a shape row draws the DRAWN KIND's preview; the tree atlas grows exactly TWO textures — the Shape panel's kind-button drawings rasterized at `TREE_ICON_PT` in the same `ensure` pass (`TREE_SHAPE_ICONS` + `tree_shape_texture_id`); the fill/line/text rows take the tools' OWN emblems already in the atlas; `row_icon` returns the new `RowIcon` (Tool | Shape) and the word stays the fallback; V90/V89/V87/V86 closed as owner-verified in chat; V91 born |
| Extra: the fill icon's SEVENTH pass — the two-tone label (the shadow half darker), the drop at the mouth's left corner, the handle 7.5 -> 8.25 (owner request 2026-12-03) | done — full gate green (423 tests); the 96 px fill probes re-derived; +2 geometry tests | the band's shadow half (over the dark facet) overpaints the new `FILL_LIQUID_SHADOW` 76/136/180 — the light blue scaled by the facets' own ~0.80 ratio — the seam riding the axis line m -> base exactly where the facets part, drawn OVER the full band so the seam's AA blends blue into blue (no facet hairline; gap-free split pinned by a new geometry test); the drop's hang point = the mouth's LEFT CORNER m1 — left 1.20 / lower 0.47 vs the old pour chord ("aim at the square's corner, at the outline's center" — the tip sits in the middle of the rim ink by construction), the belly's left edge now x 1.02 (the icon's left-margin guard re-pinned at 0.80); the bail handle 7.5 -> 8.25 = 1.42x the can's radius (the root 2.6 and the lean 20 deg unchanged; the top ink y ~1.05, still short of the icon's top); V90 born |
| Extra: the fill icon's FINAL pass — the owner's pick applied (variant 2's +10 deg can, variant 1's drop), the band 1.5x thick, the parallelism pinned by a geometry test (owner request 2026-12-02) | done — full gate green (421 tests); the fill test rewritten in place (96 px probes); +1 geometry test | the owner judged the sixth round's sheet and picked variant 2, so `draw_fill` now calls `draw_fill_can(.., 10.0, 20.0)` — candidate 2's clockwise tilt (the axis 55 deg off horizontal, the handle lean 20 deg, carried rigidly) — keeping candidate 1's textbook drop unchanged; the band grows the requested 1.5x, 2.9 -> 4.35, still centered (t 3.625..7.975 about the axis midpoint 5.8) via the new pure `label_band` helper; the owner's skew suspicion RE-CHECKED: both band chords are the mouth edge translated along the axis, so the band is EXACTLY parallel to the lid and the base for any axis (cross-products pinned < 1e-4 by the NEW `draw/tools/tests.rs`), the 24 px wobble is rasterization AA; the parked sixth-pass candidates retire — no more clones, this is the final one; V88 resolved (the pick is made), V89 born |
| Extra: the fill icon's sixth pass — the clockwise re-tilt, the centered band, the drop from scratch; 3 candidates for the pick (owner request 2026-12-02) | done — full gate green; the fill test rewritten in place (96 px probes) | on top of fifth-pass candidate 1 (the owner's pick): the can+handle rotated CLOCKWISE a further +12 deg (the axis 57 deg off horizontal, the handle lean 22 deg — candidate 1's values); the band 2.2 -> 2.9 and CENTERED (t 4.35..7.25 about the axis midpoint 5.8); the fifth pass's drop deleted (its tip sat INSIDE the belly circle — a ball with a bump) and a classic teardrop drawn FROM SCRATCH, 8.0 tall (the old drop's height), the tip CLEAR of the 2.9 belly — one gently concave cubic per flank arriving tangent at the +-30 deg shoulders, via the new `cubic_pts` primitive. Candidates: 1 textbook (+12) ships, 2 plump (+10) and 3 tangent (+15) parked as ready swap-ins in the agent workspace; V88 amended |
| Extra: the fill icon's fourth pass — the standalone teardrop back, the wall-rooted bail handle (owner request 2026-12-02) | done — full gate green; the fill test rewritten in place (96 px probes) | the owner's verdict on the third pass: the fused jet+drop RUINED the drop ("like the previous iteration, only bigger; the stream stays as is; draw the drop LAST — it covers the stream's flaws") and the handle was wrong ("not reaching the can's top; a touch longer than the radius = half the top/bottom edge's length; drawn over everything — it attaches to the VISIBLE wall"). The redraw: the pour untouched; the second-pass standalone teardrop back at the doubled belly (2.8) — the pointed top hanging from the jet's end (the tip tucked 0.35 into the jet's end chord), two tangent-joined quad tapers a side, the full circular belly arc — filled AFTER the jet; the drop's bottom (20.7) ABOVE the can's lowest corner (b1 y 20.98 — the new rule); the bail strip re-rooted ON the wall (2.0 down the axis, a ~1.4 facet gap to the rim's ink), 5.1 -> 6.2 (radius 5.8 + 0.4), 10 degrees up-and-right, drawn LAST over facets/rim/jet/drop; V88 amended (the fourth-pass look) |
| Extra: the fill icon becomes the classic tilted paint-bucket pour (owner request 2026-12-02) | done — full gate green; the fill test rewritten in place | the upright pail + the four-corner diamond drop replaced by the classic old-Microsoft-Paint / Paint.NET composition: the pail TILTED 45 degrees (a rotated rectangle, mouth toward the lower left, a floating bail handle over the base side), the paint pouring from the lip toward the LOWER LEFT — the owner's right-to-left rule — into a flat unoutlined puddle; the angular drop gone entirely (the owner left the droplet's fate open — a rounded-teardrop variant is a prepared one-edit swap); the stream and puddle are flat paint, the palette keeps the set's colors; new `ellipse_pts` point-grid primitive; V88 born (the owner judges the look) |
| Extra: the Select tool gets the duplicate-press split — rect/lasso/move drags work on the phone (owner's fifth report 2026-12-02) | done — full gate green; +5 tests, RED-before-fix proven | the fourth pass taught the FREEHAND handlers the `panning`/`dispatch_suppressed` split, but the Select handler still received `dispatch_suppressed` as its `panning` and answered the web tap's duplicate press with `cancel_select_gesture` — every tap's touchstart pass killed the region/move gesture the real `pointerdown` pass had started one pass earlier: no marquee, no lasso path, no move ever began on a phone (the Wand worked because it applies at press, not on a drag). `handle_select_input` now takes BOTH flags: `panning` (the real Space/middle pan and the touch session — cancels, as before) vs `dispatch_suppressed` (gates only THIS pass's new dispatch at the press routing — the Wand stays once-per-tap, the Fill rule); the in-flight gesture arms run unsuppressed. The two-finger takeover still cancels the select gesture. V87 born (the phone retest legs) |
| Extra: the duplicate press no longer resets the stroke — pencil/brush draw on the phone (owner's fourth report 2026-12-02) | done — full gate green; +2 tests, RED-before-fix proven | the third pass's `press_duplicate` dedupe folded into `panning`, whose freehand gate RESETS the in-flight stroke: on the staggered web pipeline every tap's touchstart pass killed the stroke the real `pointerdown` pass had started one pass earlier — the press dot stayed painted on the layer with NO node (the phantom dot/circle; a later shape tool's node baked it in, undo+redo wiped it). `draw_canvas` now splits `panning` (the session poison + a real pan — resets) from `dispatch_suppressed` (`+ press_duplicate` — skips only that pass's dispatch; Fill/Eyedropper still fire once per tap); the bare press pass's stroke survives, follows the drag, commits one node. The two-finger takeover is unchanged. The dead `camera/tests/touch_pan.rs` finally removed. V86 carries the phone-retest legs |
| Extra: the takeover rides the RAW touch stream — the second finger's own landing frame (owner's second report 2026-11-26) | done — full gate green; +5 tests | the gesture-gated takeover/suppression misfired on the owner's phone (fingers land in DIFFERENT frames; egui's gesture may seed late or never): `TouchGesture` now folds the raw `Event::Touch` ids itself (`camera.rs::fold_touch_ids`, reconciled against `any_touches()`), fires the takeover on the raw 1→2 transition (`TouchGestureFrame::second_finger`), and poisons the session until the raw set empties — `multi_touch()` is ONLY the pan/zoom delta source; V86 amended (the staggered + no-gesture legs) |


## Log entries moved 2026-12-22 (compaction — the live Log keeps the newest 3)

### 2026-12-21 — `Fix:` the pending Line/Shape ink integrates into the display composite (wet display) — the in-flight preview shows the committed bytes at any layer opacity; the tinted-texture overlay path retired (F27 paid, owner bug report in chat)

- **What:** the owner reported the overlap bug — an OPAQUE second square drawn over the
  first read MORE opaque in the overlap while pending, correct at the release (the
  2026-12-18 tinted overlay stacked the pending ink OVER the canvas display, where the
  active layer's own dimmed ink beneath the pending footprint showed through; the F27
  algebra `ink·o ⊕ (layer·o ⊕ backdrop)` vs `(ink ⊕ layer)·o ⊕ backdrop` kills every
  overlay fix). The fix is the F27 wet-display integration: the frame's rasters (the
  commit's own rasterizer's scratches) stamp into a wet view of the ACTIVE layer's
  plane content and the display buffer recomposites over the ink's region with the
  active layer's pixels substituted (`layers::composite_with_wet` — the ink merges
  INTO the layer BEFORE the layer's opacity scales it) — byte-exact at any opacity,
  over any backdrop (the F27 checker residual died with the overlay path), under the
  layers above the active one. The pending ink never touches the layers' pixmaps or
  history; cancel restores the plain composite over the touched rect; Save mid-gesture
  encodes no pending ink; undo/redo and `composite_dirty` drop/restart the wet
  (stale-base safety). The multi-calque split SURVIVES as the rasters' cache — the
  per-frame render stays tail-sized, the recomposite covers the previous tail's rect ∪
  the current one. Retired: `preview_tint`, `display_alpha`, the three preview
  textures. SPEC §3.5 amended (the tint paragraph → the wet display; the multi-calque
  texture wording → rasters).
- **Files:** `src/layers/composite.rs` (+`composite_with_wet`, the blend loop shared),
  `src/layers.rs` (the re-export), `src/app/preview/wet.rs` (NEW — `WetPreview` +
  `wet_show`/`wet_clear`), `src/app/preview.rs` (the cancels clear the wet), `src/app/
  preview/overlay.rs` + `preview/layers.rs` (the wet feeding, the textures gone),
  `src/app.rs` (the wet field + the composite hooks), `src/app/document.rs` (Save
  drops the wet), tests: `layers/tests/composite.rs` (+4), `app/preview/tests/wet.rs`
  (NEW, +6, the tint topic replaced), `src/layers/tests/composite.rs` (the
  display-alpha law pinned against literals — the function is gone).
- **Dependencies:** none added, none changed.
- **Verified:** full gate green — fmt clean, rules.sh HARD-green, `cargo test
  --profile gates` 580 green (± mcp → 593; 1 ignored), clippy `-D warnings` (default +
  mcp + fill-bench) — 155 s hot; the SANDBOX.md Xvfb rider: ALL VISUAL-DRIVER
  SCENARIOS GREEN through the real mcp binary.
- **Owner-checks:** V133 born (supersedes V131's wording) — the human pass on Windows:
  the pending overlap shows the released look already in flight, the dark-checker
  residual is gone, the pending ink renders under the upper layers, Esc/tool-switch
  leave no trace, undo between a polyline's clicks restarts cleanly, Save mid-polyline
  encodes no pending ink, the affordances stay full-color. F27 paid (DEBTS-functional).
- **Commit title:** `Fix: the pending Line/Shape ink integrates into the display composite (wet display) — the preview shows the committed bytes at any layer opacity; the tinted-overlay path retired`
