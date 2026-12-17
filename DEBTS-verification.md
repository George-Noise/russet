# DEBTS-verification — checks awaiting a HUMAN

> **Why this file exists.** Verification debts are checks only the OWNER can do:
> Windows `cargo run` click-throughs, browser passes, `nix build` on a Nix machine,
> doc wording sign-offs. They used to live only as `Owner-checks` / `Owner must check`
> lines inside `PROGRESS.md` log entries, where they silently accumulated — nobody
> was reminded, and the owner forgot what is still unverified (owner request
> 2026-11-13: "ask whether things are hand-verified so they don't pile up").
>
> **Rules (AGENTS.md "Debts"):**
> - The agent reads this file at session start and at task end and MUST ask the
>   owner, in ONE batched list, which open items are now human-verified.
> - A verified item gets `Status: verified <date>` (and how: chat / commit check)
>   and is dropped at the next compaction; the historical record stays in the
>   `PROGRESS.md` log entry — this file only tracks what is STILL open.
> - Every new verification debt lands here in the SAME edit as the task that
>   creates it, with the date it was born.
> - Open items are sorted: V checks first, then F debts (functional), then
>   anything else — NEWEST birth date first within each group (owner request
>   2026-11-16, AGENTS.md "Debts" rule 6). A closed row leaves the table for
>   the Resolved list in the same edit.
> - Presenting (owner request 2026-11-18): the batched ask lists ONLY the 4
>   newest open items, newest first — the table keeps every open item (AGENTS.md
>   "Debts" rule 7); nothing is dropped, only the ask stays scannable.
> - `scripts/rules.sh` reports PROGRESS.md size and live owner-checks as a
>   report-only reminder, so nothing hides.
> - Milestones (M8/M9) keep their Status-snapshot rows; only their still-open
>   human checks are mirrored here.

| # | Opened | What the human must check | Source (PROGRESS.md log) | Status |
| V129 | 2026-12-17 | The still-drawable layer row's SECONDARY highlight (Windows `cargo run`): with the canvas-size pseudo-row selected, the STILL-ACTIVE layer's row (the one drawing keeps writing) must stay clearly visible — in a DIFFERENT, secondary color, not the primary selection fill. (a) The pseudo-row keeps the primary selection fill; the paint-active layer's row reads a DIMMED version of it (the selection fill at half alpha — the same hue, secondary weight): dark theme = the teal strip against the dark rows, light theme = the soft blue strip against the near-white rows. (b) THE AGENT'S DECISIONS to verify: the color is the THEME'S OWN selection fill at HALF its alpha (`row_paint::drawable_row_fill`) — no hardcoded constant, it follows any theme or selection-color change; say the word if a different secondary (a distinct hue, a stronger/weaker weight) is wanted. (c) The rest of the row states are untouched: the plain rows stay plain, the dragged row's pressed gray is unchanged, an active row being dragged while the pseudo-row is selected keeps the secondary tint (the active-row fill priority as before), a layer click returns the PRIMARY fill to that row and the secondary disappears, New/Open reset. (d) The layer's behavior is untouched: drawing keeps writing the still-active layer, the toolbar keeps acting on it, F2 stays a silent no-op while the pseudo-row holds the selection. | 2026-12-17 the still-drawable-highlight round | open |
| V128 | 2026-12-17 | The History Tree's horizontal-scroll cosmetics (Windows `cargo run`; a tree wide enough for a horizontal scrollbar — deep branches or a long resize/crop summary row): (a) THE BOTTOM NODE IS NEVER COVERED — with the horizontal scrollbar visible the bottom-most row sits ABOVE the thumb (the content carries a pad of exactly the bar's covered zone, 10 pt on egui's floating defaults), and when the graph is short the window simply grows that pad; without the bar nothing is padded. (b) NO SHIFT RIGHT — every pin (selecting the canvas-size row, switching layers, undo/redo subject flips, the direction toggle, Clone, the debug "-" retarget) lands the intended row / the tree's end and never scrolls horizontally EXCEPT to the LEFT edge (offset 0): the node dots stay visible without dragging the thumb. (c) TEND LEFT ON GROWTH — when the graph grows WIDER than the last frame (a fresh side lane, a longer row), the horizontal scroll snaps back to the left edge on the next frame; the user's own horizontal position survives when nothing grows and on pure vertical scrolling. (d) THE END-FOLLOW unchanged — while at the end, new nodes keep being followed; after an End pin the view lands ON the true end and the follow re-engages. THE AGENT'S DECISIONS to verify: the X reset to 0 fires on EVERY pin (including the per-generation Node re-pins in the "New at top" mode) and on every content-width growth > 0.5 pt (half a point of jitter slack); the reserve rides egui's own bar-visibility condition (the CEILED viewport width vs the content), so the pad appears exactly when the bar does, in BOTH reading directions; the End pin's vertical landing is now the TRUE content bottom — the old Align::Max aimed the HEAD row's bottom, which sits above the end whenever a redo chain hangs below the head (the pin and the end-follow bookkeeping agree now); a canvas-subject window's spawn jump is now EXPLICIT (the old End hit-test compared the ACTIVE layer's head id against canvas rows and never fired — born-stuck carried those windows; the visible behavior is unchanged, the mechanism is honest now). | 2026-12-17 the history-tree scroll-cosmetics round | open |
|---|---|---|---|---|
| V127 | 2026-12-17 | The canvas-size pseudo-row's SELECTION (Windows `cargo run`): (a) a single LMB click on the pinned "Canvas size" row highlights it with the SAME selection fill a layer row paints, and the ACTIVE layer's row loses its highlight while the row holds the selection (exclusive); clicking a layer row hands the highlight back; the row still never starts a drag and never renames. (b) THE AGENT'S DECISIONS to verify: the paint-ACTIVE layer is deliberately UNTOUCHED by the row click — a drawing gesture keeps writing the layer that was active before the click, the toolbar keeps acting on it, and F2 is a silent no-op while the row holds the selection (the row cannot be renamed and the still-active layer is not the highlighted one); a double-click opens the Resize Canvas dialog AND selects the row (the first click of the pair selects — the same pattern as a layer row's double-click). (c) The MAIN History Tree window's subject follows the selection: "Canvas: W × H" with the resize-only rows while the row holds it, back to "Layer: <name>" on a layer click; clones keep their own subjects; a CLOSED main window is retargeted silently, NOT auto-opened (agent decision — the same way a layer click retargets a closed window); New/Open reset the subject and the selection. (d) THE BUG FIX to verify: canvas-subject tree windows previously read their ROW nodes through the ACTIVE layer's tree — every row degraded to the "action" fallback; now the rows read their own kind words + summaries ("start", "resize canvas 800×600→1000×800 (center)"), the hover explains the node, and the icons/chips decide per the canvas node. (e) Undo/redo follow the selection: Ctrl+Z / Ctrl+Y / Ctrl+Shift+Z / the Edit menu / Mouse4-Mouse5 step the CANVAS tree one resize node at a time while the row holds the selection — the size AND the placement follow the head, pending gestures drop and the selection clears (like a history jump), NO layer's pixels or tree ever move, the Tool Log reads "Undo"/"Redo"; the MCP undo/redo tools stay layer-bound (they never click the row). (f) After Ctrl+Z the redo path returns the size; drawing right after (the row still selected) writes the previously-active layer and fires the lazy fit as before. | 2026-12-17 the selection round | open |
| V126 | 2026-12-16 | The 3×3 anchor grid's return (Windows `cargo run`): (a) Canvas ▸ Resize Canvas… in CANVAS mode shows the nine-cell painted grid under "Anchor — the part that stays in place", the CENTER cell pre-selected, hover labels name the cells; a click moves the selection ring; IMAGE mode has no grid (aspect + resampling, as before). (b) THE SEMANTICS (the agent's decision to verify — the owner asked the grid back after the rework had dropped it): a Canvas-mode resize repositions the canvas rect over the picture so the content's point AT the anchor keeps its canvas position — e.g. grow 800×600 → 1000×800 anchored bottom-right and the picture lands at the rect's bottom-right (the vacated top-left corner shows the transparency checker); anchored top-left keeps the picture where it was; center re-centers it; the LAYERS' PIXELS NEVER MOVE (the History Tree of the drawn-on layer gains nothing from the resize itself). (c) The size pseudo-row reads the new size; the action log names the anchor ("canvas resized to 1000×800 (bottom-right)"). (d) A canvas-tree node click on an OLDER node returns the size AND the placement to that node's state without touching any layer; drawing right after a moved-rect state fires ONE "resize canvas …→…" node in THAT LAYER's tree (the lazy fit re-anchoring onto the rect) with the gesture's row on top, and NOTHING moves visually. (e) An Image-mode resize scales the picture and its placement together (a fitted layer stays glued to the rect). (f) The anchor default is CENTER — the agent's choice (the Paint.NET convention and the pre-rework default); say the word if another default is wanted. | 2026-12-16 the anchor-restoration round | open |
| V125 | 2026-12-16 | The size-model rework (Windows `cargo run`): (a) Canvas ▸ Resize Canvas… in CANVAS mode shows NO anchor grid — just Width/Height and the mode note; OK resizes ONLY the canvas (the Layers window's pinned row states the new size; the layers' pictures and their trees are untouched); (b) the row's "History Tree" item opens a window titled "Canvas History Tree" labeled "Canvas: W × H" whose rows are ONLY resizes (+start); clicking an older node's dot returns the canvas to that size WITHOUT touching any layer; (c) drawing on a layer left in an old size fires ONE "Layer fit to canvas W×H" Tool Log row, gains ONE `resize` row in THAT LAYER'S tree with the stroke row on top of it, and the visible picture does not move by a single pixel; (d) Ctrl+Z after that undoes the stroke, again — the fit (the layer regains its old size, the canvas stays); (e) IMAGE mode still rescales every layer (each layer's tree gains its own `resize` row); (f) deleting the bottom layer of a mixed-size stack asks NOTHING (the old "Keep canvas size / Use layer as base" dialog is gone — the canvas keeps its size); (g) crop-to-selection resizes the canvas (the canvas tree gains a `resize` row without a filter detail). AMENDED 2026-12-16 (the anchor restoration, V126): clause (a) is SUPERSEDED — the Canvas mode shows the restored 3×3 grid again (V126 (a)-(b) covers it); the rest stands. | 2026-12-16 the size-model rework round | open |
| V124 | 2026-12-16 | The Layers window's canvas-size pseudo-row (Windows `cargo run`; AMENDED 2026-12-16 the size-model rework — the row moved): the pinned "Canvas size: 800 × 600" row sits AFTER the scroll (always on screen between the list and the toolbar; with a long list it does NOT scroll away) — NO thumbnail, NO eye, the text starts where the previews above start and sits vertically centered, the row reads about two thirds of a layer row; a LEFT-click does nothing (never selects — SUPERSEDED 2026-12-17: a single LMB click now SELECTS the row, V127 covers it), a drag from it never reorders anything, and a right-click offers ONLY "Resize Canvas…" and "History Tree" (no Rename / Show-Hide / Move / Delete) — the first item AND a double-click open the SAME dialog as Canvas ▸ Resize Canvas… (prefilled, defaults reset); a rename is impossible on the row, and after a real resize the label states the NEW size. | 2026-12-16 the canvas-size pseudo-row round | open |
| V123 | 2026-12-16 | The Layers window's new first-open position (Windows `cargo run`, FRESH launch): the window opens with the zoom % label's breathing room SYMMETRIC — the gap from the label's top edge UP to the window ≈ the label's own gap DOWN to the screen edge (≈9-10 px with the default fonts; the former 36-pt bottom gap is now 28 pt); after dragging the window and resizing the main window the §3.11 anchoring/repositioning behaves as before. | 2026-12-16 the zoom-label-lift round | open |
| V122 | 2026-12-16 | The Tool Log window's hidden-by-default pass (Windows `cargo run`, FRESH launch): (a) the window is CLOSED at startup — Tools/Palette/Layers/History Tree still open as before; (b) View ▸ Tool Log OPENS it and the window's ✕ closes it back; (c) after a few actions while it is closed (a stroke, undo/redo, a theme switch) opening the log shows those rows — the ActionLog kept recording underneath; (d) the web build behaves the same on ANY viewport (a desktop browser AND a phone-width one — the phone keeps its flush-0 first-open gaps, nothing else changed there). | 2026-12-16 the tool-log-hidden round | open |
| V121 | 2026-12-16 | The minified release favicon in a REAL browser (the agent-side proof: the helper's resvg pixel-exactness test + the dist digest re-verified against the file bytes): (a) `trunk build --release` (or `nix run .#web-build-release`) ships a dist whose favicon is the MINIFIED one-line SVG (~10109 bytes, renamed `icon-<hash>.svg`, the link's integrity matches the file); (b) the tab icon LOOKS exactly as before; (c) `trunk serve` (dev) keeps the byte-identical original favicon. | 2026-12-16 the favicon-minification round | open |
| V120 | 2026-12-16 | The WebGL-explainer pass in a REAL browser (the agent-side pass rode headless Chromium 143 over CDP): (a) with WebGL disabled in the browser (or a browser/GPU that cannot provide it) the page shows the soft explainer "This app can't run without WebGL…" INSTEAD of the crash text, the console carries the probe's info line WITHOUT a panic; (b) with WebGL enabled the app starts unchanged (loading text removed, canvas focused, a stroke draws); (c) the explainer wraps cleanly on a narrow (phone-width) viewport, no horizontal overflow | the web build's missing-WebGL round (owner report 2026-12-16) | open |
| V119 | 2026-12-15 | A Windows `cargo run` SMOKE after the SECOND split round (pure code motion again, gate counts byte-identical 518/531): the app opens and draws, a pencil/brush stroke works, undo/redo work, Ctrl+C/X/V + Ctrl+A + Esc + the bracket size nudges + WASD pan + Ctrl+wheel zoom + the wheel pan behave as before, the Select tool's rectangle/lasso/wand/move still work, the Fill and the Eyedropper act as before, and (if a touch device is at hand) a two-finger gesture still reverts cleanly. | PROGRESS.md 2026-12-15 (the second split round) | open |
| V106 | 2026-12-09 | `nix build` still passes after Cargo.lock gained `winresource` 0.1.34 (+ its `version_check`) and now ALSO `resvg` 0.45 (+ its pure-Rust tree: tiny-skia/usvg and friends — no C libs, so the vendoring story is unchanged in kind); if nixpkgs' vendoring reports a hash mismatch, paste the new hash into flake.nix's `cargoLock` (the flake carries no explicit vendor hash today — expected to be a no-op). | 2026-12-09 the Windows-icon round | open |
| V80 | 2026-11-23 | The fill/wand flood benchmark exists and is permission-locked: it compiles only under the cargo feature `fill-bench` (the default build has none of it), triggers on RUSSET_BENCH_FILL=1, REFUSES to run without RUSSET_BENCH_ALLOWED=1 (exit 2 with a pointer to the rule), then writes `benchmarks/fill_bench_<dev\|release>_<YYYYMMDDHHMMSS>.log` — the UTC timestamp digits-only down to the second, the mode IN the name — carrying the machine specs (CPU model, cores, RAM, kernel, rustc, git HEAD) and per-case nanosecond timings (min/median/mean/p95 of the flood read and the fill write) over 10 deterministic canvases. The agent must not run it without the owner's explicit chat instruction. | 2026-11-23 owner request in chat (the bench + the logging + the agent-lock) | open |
| V32 | 2026-11-17 | The first-open placement fix (Windows `cargo run`; FRESH launch, no drags): resize the main window — every window KEEPS its first-open gaps (Tools: 8 pt from the left edge + the 40/60 vertical ratio; Palette: 8 pt left+bottom; Tool Log: bottom edge flush; Layers: 8 pt right and 36 pt above the bottom — the zoom % label stays clear; History Tree: 8 pt right, 8 pt below the menu bar). Before the fix the never-dragged windows drifted off these boundaries on the first resize and only a manual re-drag re-anchored them. Dragging a window to a boundary afterwards still anchors the dropped gap, as before. | 2026-11-17 first-open anchors entry (PROGRESS-archive.md) | verified in chat by the owner 2026-11-17 ("checked the windows") — kept as an anchor row |

Resolved (kept until the next compaction, then dropped):

- V118, V117, V116, V115, V114, V113, V112 — verified 2026-12-15 via chat,
  ONE batch (owner: "Проверил V112 V113 V114 V115 V116 V117 V118"): the
  split-round smoke (V118 — the app behaves exactly as before after the
  six-file split), the whole Layers family (V112 the letterboxed rework,
  V114 the checker area, V115 the polish pass, V116 the FAILED round whose
  report opened V117, V117 the follow-up fixes — borders, height drag, no
  self-re-expansion, the faster autoscroll) and the macOS lane's first run
  + the friend's Apple-silicon Mac (V113). V116 closes through V117's
  verified fix.
- V111, V105, V104 — verified 2026-12-11 via chat, ONE batch (owner:
  "Проверил долги V111 V105 V104"): the web favicon in a real browser
  (V111), the release build's title bar / taskbar / Alt-Tab icon (V105)
  and the release exe's Explorer / shortcut / properties icon (V104).
- V108, V110 — verified 2026-12-10 via chat, ONE batch (owner: "Проверил
  V108, V110"): the build-time icon-generation story on Windows (V108 — a
  fresh clone / `git clean -xdf` regenerates the icons into `target`,
  nothing icon-like committed, no `.gitignore` entries) and the collapsed
  strips' SECOND round on his Windows build (V110 — the Palette strip keeps
  its white background with the normal title text, no left-edge gray
  pixels, no artifacts across collapse/expand cycles; Tools and Tool Log
  unchanged).
- V109, V107 — verified 2026-12-10 via chat, ONE batch (owner: "Проверил
  V109 V107"): the release build's Explorer-restart hint (the four `warning:`
  lines + the one-liner restarting Explorer from both shells — V109) and the
  icon LOOK after the renderer switch (the generated icon matches his own
  view of the SVG — V107).
- V96, V97, V98, V99, V100, V101, V102 — verified 2026-12-08 via chat, ONE
  batch (owner: "Проверил V102 V101 V100 V99 V98 V97 V96"): the fold-safe
  shape-preview band (V96 — the small shape paints SOLID, no hole, the normal
  sizes keep the classic ring), the per-mode line icons in the History Tree
  (V97), the single-cap wedge fix (V98), the returning-segment cut fix (V99),
  the one-cap speed pass (V100 — no extra lag, the look unchanged), the
  Bezier speed + caps pass (V101 — responsive handles, the cap toggles visibly
  switch the ends) and the stubby-dash fix (V102 — the clean flat cut /
  capsule).
- V46 — closed 2026-12-08 by owner decision: he will NOT check the X11 leg
  ("Я не буду проверять на X11 в V46 этот долг можно закрыть"); the
  smooth-stroke surface stays covered by V45 (Windows + Web, 2026-11-20) and
  this row's own Wayland leg (verified 2026-11-21, GNOME). Nothing left to
  verify.
- V30 — closed 2026-12-08 by owner decision: the scenario suite will be FULLY
  REWORKED ("По V30 там полностью надо будет переделывать сценарии,
  закомментируй те тесты") — the one-by-one approval round is superseded, and
  the OWNER-LOCKED suite is commented out in full in the same edit (the
  rework is F23 in DEBTS-functional.md; the rework will open its own
  born-with-the-task checks).
- Bookkeeping note 2026-12-08: the open table now holds ONLY V80 (open) and
  V32 (its anchor note keeps it); the seven-rows batch above closed with it.

- V94 — verified 2026-12-06 via chat (owner: "V94, V84, V66 проверил"): the no-op gesture
  rule — stray clicks outside the canvas (and outside an active selection) record nothing.
- V84 — verified 2026-12-06 via chat (the same batch): the web touch + smartphone round —
  the two-finger pan, the pinch zoom at the midpoint, the staggered takeover with the
  revert, the phone-width startup rules, the rotation latch, the native middle-button /
  Space+LMB pans.
- V66 — verified 2026-12-06 via chat (the same batch): the selection-clip pass — every
  tool paints only inside the selection.

- V95 — verified 2026-12-06 via chat (owner: "Проверил V95"): the line rework clicked
  through — the three mode buttons with the new icons, the pre-commit vertex/handle
  editing, the smooth committed corners, the per-end caps, the preview == commit.
- V93 — resolved 2026-12-06 by the OWNER'S OWN fix: he corrected the folder-name typo
  himself (the shipped tree carries `assets/made-without-ai/` — the corrected spelling he
  wanted; the row's remaining SVG-look sub-check rides the same sign-off: the asset is his
  own drawing, unchanged since the upload).

- V92, V91, V85, V81 — verified 2026-12-04 via chat (owner batch): the crisp-icons-at-
  fractional-scaling pass (V92), the history tree's extended icon rows (V91), the BMP +
  pinch/rotation pass (V85) and the span-scanline fill speedup (V81).
- V8 — closed 2026-12-04, owner decision: he will neither check it nor use MCP (MCP stays
  the agent-side development convenience) — the row leaves the table, nothing to verify.
- V67-V75, V26, V28, V29, V31, V33, V34, V35, V37, V40 — bookkeeping move 2026-12-04: the rows'
  Status columns already read verified via chat (2026-11-17..2026-11-23, dates recorded on the
  rows) but they lingered in the open table against the debt-ordering rule; the full texts stay
  in the PROGRESS history. V32 STAYS in the table (its row's own note: kept as an anchor row);
  V30 stays parked.
- V90, V89, V87, V86 — verified 2026-12-03 via chat (owner: "Отлично. Я проверил
  V87, V89, V90, V86" — one batch: the fill icon's seventh pass (V90), the fill
  icon's final look (V89), the Select-tool phone touch pass (V87) and the
  touch-takeover revert pass (V86)).
- V88 — resolved 2026-12-02 via chat (the owner judged the sixth pass's
  three-candidate sheet and PICKED: candidate 2's +10 deg look for the
  can+handle, candidate 1's textbook drop; the pick is applied and
  continues as the final pass, tracked as V89).
- V83, V82, V79, V78, V77, V76 — verified 2026-11-25 via chat (owner batch:
  the Ctrl+A/Ctrl+S pan-tail latch (V83), the Ctrl+A Select All (V82), the
  fill-only-inside-selection gate (V79) and the cut-hole crash guard (V78),
  the fill/wand Tolerance slider (V77), and the wand/fill/Esc round (V76)
  all clicked through on Windows).

- V65 — verified 2026-11-21 via chat (owner: "checked V65, V64, ..." in one batch): the redrawn outline-placement icons read as the outline — thicker segments running past the icon's edge, the click dot untouched.

- V64 — verified 2026-11-21 via chat (the same batch): the Tools window's two-column order reads Pencil+Brush / Eraser+Eyedropper / Select+Text / Shape+Line; hotkeys and tooltips match.

- V63 — verified 2026-11-21 via chat (the same batch): the diameter guides — the dashed chord + the center dot on a Shift drag with the Ellipse kind and the box ON, gone at release, never for Rectangle/Line/no-box.

- V62 — verified 2026-11-21 via chat (owner: "we keep the checkbox, checked") — the verdict is KEEP: the `Diameter circle (Shift)` checkbox STAYS as the Ellipse panel's toggle, overriding the probe design's "when the verdict lands, the checkbox goes away" clause; the TESTING framing is closed.

- V61 — verified 2026-11-21 via chat (the same batch): a partially off-canvas selection stays clipped (the healed shape does not return), fully off-canvas deselects.

- V60 — verified 2026-11-21 via chat (the same batch): the clipboard_shortcuts-off pass — the combos arrive as plain Key events, one op each; Ctrl+S no longer pans; the move drag rides the overlay; the lasso mark is the five-lobe blot.

- V59 — verified 2026-11-21 via chat (the same batch): no per-frame move ghosts; Ctrl+C/X/V copy/cut/paste; the paste lands centered and selects.

- V58 — verified 2026-11-21 via chat (the same batch): the whole Select package — the mode-aware icon, the cycle clicks, the MODE/OPS rows, add/subtract, the move drag, the in-app clipboard, crop + the history rows.

- V57 — verified 2026-11-21 via chat (the same batch): a manually entered size above 100 reaches the drawing on every tool; the bracket keys step from the typed value; the slider stays 1..=100.

- V56 — verified 2026-11-21 via chat (the same batch): the Size block — the label above, the narrowed slider, the number box right of it, the 12-pt gap.

- V53 — verified 2026-11-21 via chat (the same batch): the three outline placements — the corner icons and the Outside/Centered/Inside behavior on rectangles and ellipses.

- V55 — verified 2026-11-20 via chat (the owner opened his next message with
  "Excellent" — no defect reported). His three follow-ups the same message — the
  Size block's rows gap, the label above the slider and the manual entry
  above 100 — opened V56.
- V54 — verified 2026-11-20 via chat (the owner opened his next message with
  "checked V54"). His follow-up the same message — the Line panel's Mode
  radio as icon buttons in the Shape panel's style — opened V55.
- V52 — verified 2026-11-20 via chat (the owner opened his next message with
  "Excellent — now there is a feature-addition task" — an approval of the
  delivered MODE radio, no defect reported). His follow-up the same message —
  the three outline placements — opened V53.
- V51 — verified 2026-11-20 via chat (the owner: "Checked V51"). His follow-up
  the same message — the MODE row as a THREE-way radio over the Shape tool's
  icon — opened V52 (and his "checked V48" the same message closed V48).
- V48 — verified 2026-11-20 via chat (the owner: "checked V48") — the
  compression checklist (file-size-vs-pixels, the locked Lossless rows, the
  reopen persistence) re-run on the newest build, which also covers the V50
  layout note.
- V50 — verified 2026-11-20 via chat (the owner: "checked how the Save window looks —
  far better now" — the layout pass approved). His next request the
  same message — the Shape panel's icon buttons — opened V51.
- V49 — verified 2026-11-20 via chat (the owner: "looked at the captions" — he reviewed
  the captions; no wording complaints). His follow-up on the same dialog — the
  layout/grouping pass — opened V50 the same day.
- V47 — verified 2026-11-20 via chat (the owner: "I checked V47"): the web
  direct-download pass — the Save dialog downloads the image immediately, no
  fallback window, both formats land with the composed names.
- V45 — verified 2026-11-20 via chat (owner checked the pass in BOTH Windows and the
  Web build): the pencil's 1 px trail is an even staircase at any speed, the pattern
  machine-independent, brush/eraser smooth. His remaining platform leg — the same
  checklist on Linux, X11 AND Wayland — opened as V46 the same day.
- V44 — **failed 2026-11-20** (the owner's ragged-pencil report with a screenshot:
  the smoothed pencil drew extra pixels — double-covered columns and holes — and
  the pattern differed between computers): the brush/eraser smoothing itself held
  up; the pencil's per-run Bresenham restarts were the defect, replaced by the
  drifting pen the same day. Superseded by V45 (which re-covers the whole
  smooth-stroke surface on the fixed pencil).
- V43 — verified 2026-11-19 via chat (owner: "checked V43, V42, V41"): the flake's
  trunk lanes re-passed on NixOS after the four same-day fixes. NOTE: V43's row had
  never landed in the open table (the flake round's bookkeeping gap — its log entry
  said "Open: V43" but no row existed here); closed by the owner's word this session.
- V42 — verified 2026-11-19 via chat (owner: "checked V43, V42, V41"): the Save
  Image dialog pass on Windows.
- V41 — verified 2026-11-19 via chat (owner: "checked V43, V42, V41"): the lenient
  hex pass on Windows.
- V39 — verified 2026-11-19 via chat (owner: "checked V39"): the header pass
  clicked through on Windows — the title strip fits the window (variant A2),
  both the ▼ and the ✕ kept.
- V38 — verified 2026-11-19 via chat (owner: "checked V38"): the collapse-hide
  pass clicked through on Windows — the panel vanishes with the collapsed
  window and returns on expand.
- V36 — verified 2026-11-19 via chat (owner: "checked the V36 icons and the
  text-less header too"): the icons pass AND the v5 label-less header both
  checked; the owner's follow-up (the strip still overflows the window) became
  the header task and V39.
- V1, V2, V3 — verified 2026-11-13 via chat (owner: "verified V1 V2 V3"): the six
  tools, the six UX-fix items, the §3.11 magnetize/shadow pass — all clicked through
  on Windows.
- V5, V6 — verified 2026-11-13 via chat: the owner tried the History Tree by hand and
  is satisfied for now ("tried it by hand, it suits me for now"). Improvement
  ideas may come later — those will be NEW tasks, not reopened checks.
- V10 — closed 2026-11-13, owner decision: he builds/runs on Nix periodically himself
  ("almost everything is fine") — not a debt, stop reminding.
- V11 — verified 2026-11-13 via chat (About window checked on Windows).
- V12 — verified 2026-11-13 via chat, partial read: the owner skimmed the docs;
  development is stable and good, no wording fixes requested.
- V4, V7 — verified 2026-11-13 via chat (owner: "checked V4, V7"): one `cargo run`
  each — after the toolchain pin + `gates` profile and after the file splits; behaves
  exactly as before.
- V13, V14, V17, V18, V19, V20, V21, V22 — verified 2026-11-16 via chat (owner:
  "checked V22, V21, V20, V19, V18, V17, V14, V13"): the real-layers / History-tree
  click-through, the Layers-window width + white initial layer, the Tool Log restyle,
  the dialog button rows, the centered content-hugging dialogs, Shape RMB's inverted
  wells without a swap, the two-color history chips, the Shift-proportional shapes.
- V15 — checked 2026-11-16 via chat: the ×2 bump works, but the owner wants wheel pan
  ANOTHER ×5 faster — the follow-up is born as F11 in DEBTS-functional.md (owner:
  "record it as something to do later"); the check itself is closed.
- V9 — verified 2026-11-16 via chat (owner: "checked V9"): the owner clicked through
  the web build in a browser with a real mouse — draw, zoom, pan, Open/Save; the pass
  surfaced two platform gaps, born as F12 (wheel-pan parity) and F13 (floating-window
  jitter on main-window resize) in DEBTS-functional.md — the M8 human check itself is
  done.
- V16 — closed 2026-11-15 (superseded by the owner's own request: Shape RMB no longer
  swaps the wells at all; the replacement behavior was born as V19 and verified
  2026-11-16). The closed row sat in the open table; it moved here on 2026-11-16 when
  the debt-ordering rule (AGENTS.md "Debts" rule 6) landed — bookkeeping only.
- V23, V24 — verified 2026-11-16 via chat (owner: "checked V23, V24"): the F12-B
  wheel-pan feel (one notch = the same fixed 15 pt on Windows, Firefox after the
  Line÷3 retune, Chrome, and the Linux/Wayland leg — testable only once the winit
  Adwaita CSD frame made the Linux window usable) and the F13-A resize pass (no
  floating-window jitter on Wayland, Windows unchanged). V24's pass satisfied F13's
  documented last pending condition → F13 paid in DEBTS-functional.md the same edit;
  F12 stays open as the final-design decision.
- V27, V25 — verified 2026-11-17 via chat (owner: "checked V27, V25"): V27 — the release
  web build after the `strip` fix: the owner's local `trunk build --release` logs NO
  wasm-bindgen `target_features` warning and the release page passed the browser smoke
  (page loads, a stroke draws, zoom/pan); V25 — the GNOME Wayland pass of the winit
  Adwaita CSD frame (title text follows New/Open/Save/dirty, double-click
  maximize/restore, close/minimize buttons, light and dark shell themes). Nothing else
  rode on these two — V23/V24 and F13 were already closed 2026-11-16.
