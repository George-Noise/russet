# PROGRESS — Russet

> **Why this file exists.** `.git` reaches the agent only when the owner includes it in the
> delivery, and it is gone once the agent sandbox is recycled. Git is therefore NOT a
> progress channel in this setup. **This file is the substitute for the git history**: read
> it before starting work, append to it after every finished, verified task
> (see AGENTS.md "Git & progress log" for the exact routine). Entries older than the
> newest 3–5 live in `PROGRESS-archive.md` (grep it for history).

## Status snapshot — update in the same edit as a log entry

| Milestone | Status | Notes |
|---|---|---|
| Feat: the paste floats first — the pending paste seeds on Ctrl+V/the Edit menu/the Select panel, the piece hovers above the canvas until the user places it (the DEBTS-functional F18 drag-after-paste half, owner request 2026-12-22) | done — full gate green (605 default / 618 mcp, +10 tests net); the wasm check not re-run (no web-facing code — the §Commands economy rule) | `App::paste_drag` (`app/selection/paste_drag.rs`, NEW) + the `PasteDrag` type: the clipboard's piece floats as the Foreground overlay + a dashed rect loop at the old stamp position (viewport-centered, canvas-clamped); while it waits the canvas dispatch stands down (the modal contract) and the ladder's GLOBAL Esc stands down; commit = a drag's release / any canvas press / Enter (the lazy fit + the stamp + the bounds-only sync + the clipped pasted-rect selection + ONE `paste` node + "Paste"); a fully-off drop falls back to the cancel; cancel = Esc/pan/tool switch/resizes/crops/resets/touch takeover (a PURE STATE DROP — the piece never touched a pixel); a re-paste restarts at the seed; the clipboard survives everything; the cursor shows the MOVE arrow over the piece. SPEC §3.9 row + §3.13 bullet; V136 born |
| Feat: the Delete key erases the selection like a cut but saves NOTHING — the clipboard-less delete op, ONE `delete` node, the selection stays (owner request 2026-12-21) | done — full gate green (595 default / 608 mcp, +3 tests net); the wasm check not re-run (no web-facing code touched — the §Commands economy rule) | `App::delete_selection` (`app/selection/ops.rs`, next to the cut) — the cut's exact machinery minus the extract: the canvas-space mask, the lazy-fit draw gate, the bounds-only composite/texture sync, ONE `ActionKind::Delete` node (the tree row prints "delete"), the selection STAYS, the in-app clipboard keeps whatever it held (an empty one stays empty); the §3.9 ladder's Delete branch — GLOBAL like the clipboard combos (any tool; no-op on an empty selection inside the op; the wants-keyboard gate keeps the Text tool its own delete-a-character). SPEC §3.9 row + §3.13 bullet; V135 born |
| Feat: the startup prompt "Edit last screenshot?" — a screenshot written within the last minute (the Windows folder probe) offers itself for editing at app open, Enter=Yes/Esc=No; debts F29 (the Linux/macOS reach) + F28 (the Bezier optimization) born | done — full gate green (592 default / 605 mcp, +12 tests net); wasm check green | The probe (`file_io/screenshots.rs`, NEW — `std::fs` only, no dependency) runs ONCE in `App::new_with`: the newest image (the §3.7 extensions) with an mtime within the inclusive 60-s window in `Pictures\Screenshots` + the OneDrive redirect (a future mtime saturates to fresh); Windows only (the non-Windows stub answers None — F29). The modal (`dialogs::startup_prompt_dialog`, §3.7 helpers) renders the question as its whole text, Yes rightmost with the ONE-TIME default focus; Enter=Yes opens through the Open route (`file_io::open_image_at`, the worker-thread decode → `apply_loaded`), Esc/No/✕ decline; the §3.9 hotkey ladder stands down while the modal is open. SPEC §3.15 added + the §6 exception; V134 born (the Windows pass). |
| Fix: the pending Line/Shape ink integrates into the display composite (wet display) — the in-flight preview shows the committed bytes at any layer opacity (the owner's overlap bug, F27 paid) | done — full gate green (580 default / 593 mcp, +10 tests net); the Xvfb visual-driver pass green through the real mcp binary | The pending ink stamps into the wet view of the active layer's plane content (`app/preview/wet.rs`) and the display recomposites with the layer's pixels substituted (`layers::composite_with_wet`) — byte-exact at any opacity, over any backdrop, under the upper layers. The layers' pixmaps and history stay pristine (the commit remains the single writer); cancel restores the plain composite over the touched rect; Save mid-gesture encodes no pending ink; undo/composite_dirty drop or restart the wet. The multi-calque split survives as the rasters' cache. `preview_tint`, `display_alpha` and the three preview textures are retired. SPEC §3.5 amended; V133 born (supersedes V131's wording). |
| Feat: layer duplication — the toolbar's "Dup" button copies the ACTIVE layer right above itself, the clone's history is its OWN fresh Start root at the clone point (no tree cloning, no shared nodes; owner request 2026-12-18) | done — full gate green (572 default / 585 mcp, +3 tests); the Xvfb visual-driver pass green + an x11grab frame eyeballed the toolbar (+ \| Dup \| × \| ▲ \| ▼) | The Layers window's bottom toolbar gains "Dup" (right after `+`; a short WORD for now, no icon — the "Duplicate layer" tooltip names it). The copy lands directly ABOVE its original, takes the active slot, and carries the original's CURRENT pixels, plane position, visibility and opacity; "<name> copy" naming; ONE "Layer duplicated" Tool Log row; composite re-blend + dirty. THE HISTORY IS NOT CLONED (the owner's rule): the copy's tree is ONE fresh Start root begun at the clone point — a deep copy of the original's HEAD-node snapshot (own bytes, own document-wide id, the head's placement as the root's `pos` via the new `LayerTree::new_at`). Clone and original keep PERSONAL nodes — no `TreeNode`/snapshot shared — so a future node-edit feature changes either side without the other ever moving. SPEC §3.6 amended; V132 born. |
| Fix: the in-flight Line/Shape preview draws at the ACTIVE layer's opacity — the pending ink shows the transparency the committed pixels will (owner request 2026-12-18) | done — full gate green (569 default / 582 mcp, +3 tests); the Xvfb visual-driver pass green + a scripted xdotool probe (slider to ~61, a held mid-drag frame vs the released frame — the pending and the committed ink read the same bytes at the same points) | The preview-then-commit gestures' pending paint (the straight/curve/Bezier line, the shape) drew at FULL opacity over a dimmed layer — the ink jumped at the release. The overlay's texture draws now tint by `App::preview_tint` = `layers::display_alpha(active.opacity())` (the composite's own `(255·op + 50)/100` display alpha) — the GPU multiplies every premultiplied channel of the scratch and the frozen multi-calque textures, so the in-flight ink shows the layer's transparency live; 100 = byte-exact former WHITE, 0 = hidden like the composite hides the layer; the tint reads live; the anchor/guide affordances stay full-color; the freehand wet path was already exact. RESIDUAL (F27): over the canvas view's DARK checker squares the pending ink sits ≤ ~12/255 lighter than the committed look at mid opacities (the overlay's alpha blend cannot be exact over a non-white backdrop — the exact path is the wet-display integration, owner-gated); over light squares and at 100 byte-exact. SPEC §3.5 amended; V131 born. |
| Feat: the layer transparency slider — the row's name column stacks the name and the slider below it (the name field's width, 0..=100, no labels, the hover tooltip names it), the composite scales the layer's premultiplied pixels by opacity/100 (owner request 2026-12-18) | done — full gate green (566 default / 579 mcp, +7 tests); the Xvfb visual-driver pass green through the real mcp binary + the screenshot probe | `Layer::opacity` (u8 0..=100, default 100) is DISPLAY state, not history — like visibility, undo/redo never touch it. The row's name column stacks TWO bands: the name on top, the bare slider below (`row_paint::opacity_slider_rect` — at the row's midline, the NAME FIELD's exact width, `show_value(false)` — no value, no caption) and the hover tooltip names it ("Layer opacity"); a slider click/drag never selects/renames/reorders the row (the eye's own-click rule). The composite multiplies every premultiplied byte by opacity/100 (one integer rounding factor, the premultiplied invariant survives): 100 = bit-exact identity, 0 skips the layer; thumbnails stay UNDIMMED; Save/MCP export see it through the composite; a change re-blends + dirties. SPEC §3.6 amended; V130 born. |
| Debts: the bookkeeping round — V119–V129 verified in one chat batch (owner 2026-12-17) | done — docs-only gate (rules.sh HARD-green, delivery byte-compares green; no cargo per the docs-only shortcut) | The eleven rows left DEBTS-verification.md's open table for the Resolved list in the same edit (one batch note groups them). The open table keeps V106 (nix build after the winresource/resvg lock bump) and V80 (the permission-locked fill/wand bench) + the verified V32 anchor row; DEBTS-functional.md untouched — F26..F5 all open. The 4-newest ask: V106, V80, F26, F24. |
| Feat: the still-drawable layer row reads a SECONDARY highlight — while the canvas-size pseudo-row holds the selection the paint-active row paints a dimmed selection tint (owner request 2026-12-17) | done — full gate green (559 default / 572 mcp, +2 tests); the Xvfb visual-driver pass green through the real mcp binary | The exclusive selection left the paint-active row PLAIN while the pseudo-row held it — the "I can still draw on this layer" state was invisible. Now the active row reads `row_paint::drawable_row_fill`: the theme's selection fill at HALF its alpha — a different, secondary color, the same hue family (no hand-picked constant to chase theme changes), visible in BOTH themes (the selection fills are opaque, so the halved one reads as a tinted strip against the window fill and stays distinct from the dragged row's pressed gray). The activeness reaches `layer_row` HONEST again (the call site passes `index == active`); the fill decision branches inside: the primary fill normally, the secondary tint while `canvas_row_selected`, the pressed fill for a dragged row, the window fill elsewhere. The pseudo-row keeps the primary fill, so the two highlights never read as the same state. SPEC §3.6 amended; V129 born. |
| Fix: the History Tree's horizontal scroll — the pins jump only vertically and tend left, a wider graph snaps back left, the floating thumb reserves its zone so it never covers the bottom node (owner report 2026-12-17) | done — full gate green (557 default / 570 mcp, +7 tests); the Xvfb visual-driver pass green through the real mcp binary | THE SHIFT-RIGHT BUG: egui's `Response::scroll_to_me_animation` applies ONE align to BOTH scroll axes — every Pin::End in the default top-down direction (Align::Max) threw the viewport hard right, past the node dots, on every switch/clone/reset. The pins now scroll through `Ui::scroll_to_rect_animation` with an INSET target rect (`paint.rs::pin_target_rect`) whose X spans the VIEWPORT width (the X delta lands at offset 0 — TEND LEFT, the dots hug the left gutter) and whose Y lands exactly where the old align did — the tree's TRUE end on End pins (the old Align::Max aimed the HEAD row's bottom, above the end whenever a redo chain hangs below). THE THUMB-OVER-NODE BUG: egui paints floating bars ON TOP of the content — `paint_graph` appends a trailing spacer of exactly the bar's covered zone (`floating_bar_zone` = `bar_outer_margin + bar_width`, 10 pt on the floating defaults) whenever the graph overflows the viewport — egui's own bar-visibility condition (`needs_bottom_reserve`, the ceiled viewport vs the content) — both directions. TEND LEFT ON GROWTH: content wider than last frame by >0.5 pt → the next frame snaps X to 0 (`TreeView::snap_x_left` one-shot → `horizontal_scroll_offset(0)`); the user's own X survives otherwise; the width baseline clears on wholesale swaps. The OWNER'S right-dots mark lives in the code (paint.rs + tree_window.rs). V128 born. |
| Feat: the canvas-size pseudo-row is SELECTABLE — the click highlights it like a layer, the MAIN History Tree window follows to the canvas's resize-only tree and undo/redo step the canvas tree (owner request 2026-12-17) | done — full gate green (550 default / 563 mcp, +5 tests); the Xvfb visual-driver pass green + an xdotool pass: the click moved the highlight onto the pinned row (the layer row lost it), the main tree window turned to "Canvas: W × H", the 800×600→1000×800 resize landed rows "start" + "resize canvas 800×600→1000×800" with their own labels, Ctrl+Z returned 800×600 and Ctrl+Y the 1000×800 — no layer recalculated | `App::canvas_row_selected` + `LayerRequest::select_canvas` → `App::select_canvas_row` (the main window's subject flips, the scroll resets); the row paints the SAME selection fill, EXCLUSIVE; undo/redo gates `can_undo_now`/`can_redo_now` + the branch inside `undo`/`redo` (`layers::canvas_undo/redo` wrappers; `canvas_head_moved` — the shared jump/removal/undo follow-up); F2 a no-op on the row; New/Open reset. BUG FIX: canvas tree windows read their row nodes through the SUBJECT's tree (the "action" fallback never fires). V127 born, V124 amended. |
| Feat: the 3×3 anchor grid returns to the Canvas-mode resize — the canvas rect repositions over the layers' plane, the layers' pixels never move (owner request 2026-12-16) | done — full gate green (545 default / 558 mcp, +8 tests); the Xvfb visual-driver pass green + an xdotool-driven dialog pass grabbed the grid, moved the content per the BottomRight anchor (+200,+200 with the +200,+200 growth) and eyeballed the fit node in the layer's tree | `history_tree.rs::ResizeAnchor` restored, `ResizeInfo.anchor` + `TreeNode.pos` (the commit-time plane placement) ride every node; `Layer::pos` + the composite read the moved rect; `reanchored_origin`/`scaled_origin` resolve the placement; the canvas ORIGIN derives from the canvas tree's head pos — a node click restores size AND placement, no layer recalculated; the lazy fit re-anchors onto the moved rect (size AND placement gate), visually neutral. Default anchor CENTER (agent decision). V126 born, V125's clause (a) amended. |
| Refactor: the size model — the canvas lives its own life (owner request 2026-12-16, the §3.6 Sizes law repealed) | done — full gate green (537 default / 550 mcp, +6 tests); wasm check green; the Xvfb visual-driver pass green + a frame grab eyeballed the pinned row | `layers.rs::CanvasState` owns the size (a resize-only personal tree; the size derives from the head). Canvas-mode resize = the size + ONE canvas-tree node, layers untouched; Image mode adds the per-layer rescale nodes; the 3×3 anchor and the base-choice dialog are GONE. The pseudo-row sits AFTER the scroll; its "History Tree" item opens the canvas-subject window — a node click jumps the size and touches no layer. THE LAZY FIT: every write path first crop/pads a mismatched layer top-left (visually nothing changes — composite byte-equality test), ONE `resize` node in THAT LAYER's tree, the gesture's node on top. V125 born, V124 amended. |
| Feat: the Layers window's canvas-size pseudo-row — the canvas becomes the list's pinned, text-only bottom row whose double-click and one-item RMB menu open the same Resize Canvas dialog (owner request 2026-12-16) | done — full gate green (532 default / 545 mcp, +8 tests); wasm check green; the Xvfb visual-driver pass green + a frame grab eyeballed the row | The canvas size decouples from the bottom layer's ROW in the Layers list: the list ends UNDER the bottom layer with one PINNED pseudo-row (36 pt = about 2/3 of the 56-pt layer row, `CANVAS_ROW_HEIGHT` — no thumbnail to house, never cramped) that carries NO eye and NO thumbnail, only the label "Canvas size: <width> × <height>" reading the LIVE canvas (`canvas_row_label`; it follows every resize). The text starts at the row's CONTENT column (`THUMB_LEFT_INSET` — the same x the previews start at, the eye/thumb offsets became shared EYE_* constants) and is CENTERED vertically. The row is inert toward the stack: its rect never joins `layer_row_rects` (the drag's row mapping cannot see it — unmovable, no insertion line lands inside it), a click never selects, it never becomes ACTIVE (so F2 rename cannot reach it), and no rename path exists. A double-click and its ONE-item context menu ("Resize Canvas…") both open the SAME dialog the Canvas menu opens (`LayerRequest::resize_canvas` → `open_resize_dialog`). The size MODEL untouched — the bottom layer still owns the canvas (SPEC §3.6 Sizes law); the pseudo-row is the list's display of it plus the resize entry point. SPEC §3.6 Layers bullet; V124 born |
| UX: the Layers window's first-open position drops to the zoom % label's breathing room — the gap above the label equals its inset below (owner request 2026-12-16) | done — full gate green (524 default / 537 mcp, +1 test); the Xvfb pixel probe green (9 px below the label vs 10 px above) | The static 36-pt bottom gap (0.5rem + 1.75rem, owner request 2026-11-10) becomes LABEL-DERIVED: `layers_first_open_lift` reads the label's painted galley rect (`App::zoom_label_rect` — `draw_canvas` stores it before the windows render) and pins the window's bottom edge exactly one `ZOOM_LABEL_INSET_BOTTOM` (6 pt) above the label's top edge — symmetric breathing room, font-change-proof; the static 1.75rem stays as the None-fallback; the label's font/insets became shared constants (the two literal call sites could drift before). First-open bottom gap 36 → 28 pt; the smartphone flush-0 rule and every §3.11 mechanic untouched. SPEC §3.11 "First-open positions" paragraph; V123 born |
| UX: the Tool Log window starts hidden by default on every platform — View ▸ Tool Log stays the lever (owner request 2026-12-16) | done — full gate green (523 default / 536 mcp, +1 test) | `history_window_open` flips to FALSE in `App::build` — every platform and viewport, the former smartphone-only compact rule made global; the phone branch of `latch_smartphone_session` is GONE (redundant) while the latch itself stays — the frozen verdict still drives the compact first-open flush-0 gaps (SPEC §3.11); View ▸ Tool Log stays live (the user's only lever), the window's ✕ closes it back, and the ActionLog keeps recording every row underneath while the window is closed. +1 headless test (a fresh app starts with ONLY the Tool Log closed, the log records a theme row while closed, the View toggle re-opens it); the smartphone-latch test updated for the new semantics. SPEC §3.1 View row + §3.6 log bullet + §3.11 smartphone paragraph; V122 born |
| Build: the release web build minifies the favicon in place — a trunk post_build hook runs the self-rooted scripts/svgmin helper (owner request 2026-12-16) | done — full gate green (522 default / 535 mcp, the root crate untouched); the helper's 10 tests green; both trunk lanes verified | The staged favicon is rewritten as a ONE-LINE usvg document (the SAME usvg 0.45 line build.rs rides through resvg; coordinates/transform precision 9 = the FIRST precision re-rendering the frozen icon PIXEL-EXACT at 512/256/128/64/32/16 px — precision 8 already drifts ±1/255, lower drifts visibly): 21740 → 10109 bytes (−53.5 %); the Inkscape editor baggage (sodipodi/inkscape/namedview, the display:none layer, unreferenced defs/ids) drops, masks/gradients/groups stay; the file renames to its own sha384 content hash (icon-9025726d34037fd5.svg in the measured build) and the staged index.html's href + sha384 integrity are recomputed (the old file removed; the page's comment — which itself mentions the tag pattern — untouched, the patcher keys on the exact href). RELEASE-ONLY by the helper's TRUNK_PROFILE gate: the dev trunk build verified byte-identical (21740 B, original hash name, silent no-op hook) — the intermediate dev unlock the owner offered was never needed. Deps ADDED sha2 0.10 + base64 0.22 (digest recompute only, the helper's OWN lock — the main crate's manifests untouched, no flake change); svgo/svg-hush NOT added — the zero-new-crate round-trip already lands pixel-exact. SPEC §1 row + §8; V121 born |
| Fix: the web build explains a missing WebGL instead of reporting a crash — a pre-flight probe stops the startup with the soft explainer (owner report 2026-12-16) | done — full gate green (522 default / 535 mcp, +3 tests); wasm check + trunk dev build green; the headless-Chromium pass green (both paths) | eframe 0.37's glow painter fails WebGL-less browsers as `JsValue("WebGL isn't supported")` and the old entry reported it as a CRASH ("The app has crashed…") + panic. Now: the wasm entry probes a DETACHED canvas for webgl2/webgl (eframe's default BestFirst order) BEFORE `WebRunner::start`; no context → the page's loading text gets the SOFT explainer (cause + "most likely disabled" + enable/reload), a clean stop, no panic; a start error that still mentions WebGL (GPU blocklist etc.) gets the SAME explainer, no panic; every OTHER failure keeps the crash note + panic. `#loading_text` gained wrapping CSS. `HtmlCanvasElement` web-sys feature gate added (zero new crates); SPEC §3.10 row; V120 born |
| M0 Scaffold | done | |
| M1 Canvas + zoom/pan | done | pan: wheel / Shift+wheel / middle / Space+LMB / WASD (physical keys) |
| M2 Dirty-region texture updates | done | |
| M3 Tools + history | done | |
| M4 Menu + windows + §3.11 placement | done | §3.11 reworked once — see PROGRESS-archive.md, 2026-11-09 "magnetism rework" |
| M5 Files (native, Windows) | done | |
| M6 Undo/Redo + hotkeys | done | |
| M7 Resize Canvas + New | done | |
| M8 Web (WASM) | built + headless Firefox check (2026-11-09) | wasm32 check/clippy green; `trunk build --release` OK (wasm 5.0 MB + 77 KB JS; page `web/index.html` + `Trunk.toml`); `trunk serve` + Firefox: UI renders, canvas draws, WebGL2 — a headless smoke test, not a human pass. Owner must click through drawing/zoom/pan/Open/Save with a real mouse |
| M9 Acceptance + release | pending (owner) | §7 checklist is manual, on the owner's Windows machine; `cargo build --release` is run by the owner |

| Extra: the Windows app icon (owner 2026-12-09) | done — gates green, 42 s | the frozen SVG becomes the exe resource (`assets/icon.ico` 16-256 px → the NEW build.rs + winresource 0.1.34, WINDOWS target + RELEASE profile only) AND the window icon (`assets/icon.png` 256 px → `main.rs::window_icon` → egui `with_icon`, `cfg(all(windows, not(debug_assertions)))` — dev shows the default icon BY DESIGN); +2 asset tests in the new `src/tests.rs` (main.rs's crate-root tests home); winresource approved via the dependency flow (default-features OFF — no toml stack, 2 pure-Rust crates); the SVG generator lives OUTSIDE the repo; V104-V106 born, F24 born |

**Verification stamp:** fmt clean, rules.sh HARD-green, clippy `-D warnings` (default + mcp + fill-bench), `cargo test --profile gates` 605 green (± `--features mcp` → 618; 1 ignored) — 2026-12-22, the floating-paste round.

## Warnings — open issues deliberately NOT fixed yet

- 2026-11-13 — No active warnings. Resolved items moved to PROGRESS-archive.md;
  open HUMAN checks live in DEBTS-verification.md, open functional debts in
  DEBTS-functional.md (the agent must ask about them per AGENTS.md "Debts").

## Log — newest first. Insert a new entry directly under this heading. The
## older entries live in PROGRESS-archive.md (compacted FIFTEEN times 2026-12-15..21;
## the fifteenth moved the 2026-12-18 layer-duplication entry).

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


### 2026-12-21 — `Feat:` the Delete key erases the selection like a cut but saves NOTHING — the clipboard-less delete op with ONE `delete` node (owner request in chat)

- **What:** the owner's ask: "Delete does almost the same as Ctrl+X but does not save the selected
  anywhere". The §3.9 `Delete` hotkey runs the NEW §3.13 op `delete_selection`: the selected pixels
  of the ACTIVE layer erased through the cut's exact machinery (the canvas-space mask, the lazy-fit
  draw gate, the bounds-only composite/texture sync) — ONE `delete` history node (the NEW
  `ActionKind::Delete`, the tree row prints "delete", the white swatch like the cut's), the
  selection STAYS (Paint.NET-style, the cut's rule), the Tool Log gets "Delete" — and NOTHING is
  saved anywhere: no extract runs, the in-app clipboard keeps whatever it held (an empty one stays
  empty; a later Ctrl+V still pastes the pre-delete content). GLOBAL like the clipboard combos
  (the selection is document state, any tool's Delete runs it); a no-op with an empty selection
  (inside the op — no node, no Tool Log row, the clipboard-ops convention); the ladder's
  `egui_wants_keyboard_input` gate keeps a focused text field its own delete-a-character (and the
  startup prompt's stand-down covers the §3.15 modal). The key branch sits right after the
  clipboard ops in the ladder. SPEC §3.9's table grew the row; §3.13 grew the Delete bullet.
- **Files:** `src/history_tree.rs` (`ActionKind::Delete` + the "delete" label), `src/app/
  selection/ops.rs` (`delete_selection` next to the cut + the module doc), `src/app/input/
  hotkeys.rs` (the ladder's Delete branch + the module doc), tests: `src/app/selection/tests.rs`
  (+2: the erase/clipboard-survival round with the byte-identical clipboard, the empty-selection
  no-op), `src/app/input/tests/key_events.rs` (+1: the plain Delete key event through the real
  ladder), SPEC.md, TIMING.md (+2 cold rows, the table trimmed back to 5), PROGRESS.md (this
  entry + the snapshot + the stamp).
- **Dependencies:** none added, none changed.
- **Verified:** full gate green (`bash scripts/verify.sh`: HARD rules green, fmt clean, clippy
  default/mcp/fill-bench `-D warnings`, cargo test **595 default / 608 mcp**, +3 tests net, 1
  ignored) — 248 s COLD (the sandbox recycled: the repo re-cloned, the gates lane had no
  target/). The wasm check NOT re-run (no web-facing code touched — the §Commands economy rule).
  The Xvfb visual-driver pass NOT re-run (no rendering/window change — the pixels ride the cut's
  already-human-verified machinery, and the headless passes exercise the real op + the real
  ladder).
- **Owner-checks:** V135 born — the human pass on Windows: Delete erases the selected pixels, the
  ants stay, ONE "delete" tree row, Ctrl+Z restores; Copy then Delete-elsewhere then Ctrl+V still
  pastes the copied thing; nothing selected = a silent no-op; no new menu/panel button anywhere.
- **Commit title:** `Feat: the Delete key erases the selection like a cut but saves nothing — the clipboard-less delete op with one delete history node (owner request in chat)`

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

