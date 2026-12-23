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
|---|---|---|---|---|
| V144 | 2026-12-23 | The EXPLORER FILE-COPY pass (Windows `cargo run`, SPEC §3.9): copy a .png FILE in Explorer — Ctrl+V in russet floats it on the canvas at the viewport center (drag / click / Enter commits it, ONE paste node); an image file LARGER than the canvas opens the "Paste Image" modal — **Scale to fit** / **Full size** / **Cancel** behave as V143's modal pass; copy a .txt (or any non-image file) — Ctrl+V does NOTHING when the in-app clipboard is empty (the rules 3/4 fallback, the old behavior) and pastes the IN-APP piece when it holds one; a file RENAMED .png→.txt does not paste (the extension gates the disk read — only png/jpg/jpeg/bmp are picked up); the token loop is untouched (Copy in russet → paste into Notepad lands the 16-char string; the in-app Copy→Paste still floats the piece — V143's pass). | the 2026-12-23 Explorer-file-copy round (owner report in chat: a valid .png copied in Explorer pasted nothing) | NEW |
| V143 | 2026-12-23 | The OS-CLIPBOARD BRIDGE pass (Windows `cargo run`, SPEC §3.9): Copy a piece (Ctrl+C) — pasting into NOTEPAD lands a 16-character random string (the token), NOT the pixels; Copy in PAINT, Ctrl+V in russet — the image floats at the viewport center (drag/click/Enter commits it, ONE paste node); a SCREENSHOT larger than the canvas — the "Paste Image" modal asks (the sizes read both figures): **Scale to fit** floats the piece INSIDE the canvas (the aspect kept), **Full size** floats it native and the commit keeps only the on-canvas strip, **Cancel**/✕ places nothing; foreign text on the clipboard (copy a word from anywhere) — Ctrl+V still pastes the in-app piece; nothing copied anywhere and nothing in-app — Ctrl+V does nothing; the in-app Copy→Paste loop still works as before (the token match path); the web build still pastes in-app as before. | the 2026-12-23 OS-clipboard round (owner request in chat: the token protocol + the image paste + the oversized modal) | NEW |
| V142 | 2026-12-23 | The CHECKER CONTRAST pass (Windows `cargo run`): erase a patch on the white Background (or open an image with alpha) — the transparency checker's LIGHT cells read slightly darker than pure white (`#EEEEEE`, 238/238/238 — the former glaring `#FFFFFF` is gone) while the DARK cells stay `#CCCCCC`; the checker reads as a softer two-tone at every zoom (the ~16 screen px tile intact, Nearest-crisp at 100%); the layers' thumbnails and the canvas-size pseudo-row are untouched (their checkers are theme-derived, a different feature). | the 2026-12-23 checker-contrast round (owner request in chat: «белые клетки чуть темнее, тёмные не трогать») | NEW |
| V141 | 2026-12-23 | The RESIZE DIALOG'S NEW UI pass (Windows `cargo run`, Canvas ▸ Resize Canvas…): at the very TOP two PADDED mode buttons — "Canvas size" paints the SELECTION fill (the chosen mode reads at a glance) and "Stretch image" is GRAY and unclickable (hover shows "The image-stretching resize is not available yet"); the old "Mode" radio row is GONE. Under the Width/Height fields the row "Canvas: /4 /3 /2 x1 x2 x3 x4" — clicking each sets BOTH fields from the CURRENT canvas size with Rust integer truncation (800×600: /4 → 200×150, /3 → 266×200, /2 → 400×300, x1 → 800×600, x2 → 1600×1200, x3 → 2400×1800, x4 → 3200×2400; a second click recomputes from the canvas again, not from the fields); the values stay whole numbers, OK commits a normal Canvas-mode resize (anchor grid follows below as before). Both themes read fine; the dialog still opens centered and hugs its content. | the 2026-12-23 resize-dialog round (owner requests in chat: the ratio buttons + the padded mode switch + the disabled unverified Image-size mode, F30) | NEW |
| V140 | 2026-12-22 | The WEB LAUNCH pass (a real browser — `trunk serve` from the repo root or the deployed build): the page loads and the app RUNS — the console shows NO `panic` ("time not implemented on this platform") and NO "Uncaught RuntimeError: unreachable executed", the canvas renders and takes a stroke, zoom/pan work; the startup prompt never fires on web (no filesystem probe there — same "nothing"). | the 2026-12-22 web-launch-crash round (owner report in chat: Firefox died at launch with exactly that panic) | NEW |
| V139 | 2026-12-22 | The TEXT ENTRY pass (Windows `cargo run`): with the Text tool, click the canvas — the Text window opens; type `ab`, press **Ctrl+Enter** (and Shift+Enter, Alt+Enter) — a line break lands IN THE FIELD (the field grows with the content), nothing commits, no history node; type `cd` and press Enter — BOTH rows commit at the anchor as two lines of pixels (the on-canvas preview shows both lines live while typing); a BARE Enter still commits a single-line text as before (and Enter repeats stack breaks while held); with text pending, press-hold on the canvas and DRAG — the anchor (the crosshair, the text preview AND the Text window) follows the pointer while held, clamped at the canvas edges; the release keeps the drop point and Enter commits at the MOVED position (nothing at the click point); a plain click still re-anchors at the click point; the LMB/RMB color choice is unchanged; Esc / Cancel / the window's ✕ still discard; the hints read "Click or drag on the canvas to move the text;" + "Enter places, Ctrl/Shift/Alt+Enter breaks the line, Esc cancels." and the Tools panel's Text hints say "Click or drag on the canvas to place text;" | the 2026-12-22 text-tool round (owner requests in chat) | NEW |
| V138 | 2026-12-22 | The TWO-LAYER STARTUP pass (Windows `cargo run`): the app opens with the Layers window showing TWO rows — "Layer 1" (the checker thumb, selected/highlighted, its History Tree window titled "Layer: Layer 1") ABOVE "Background" (the WHITE thumb); the canvas reads white; a stroke lands on Layer 1 (undo/redo/Tool Log rows work there) and the Background's thumbnail stays pure white; File ▸ New builds the same two-layer document at the dialog's size; `--canvas-size WxH` scales both layers; add/duplicate/reorder/delete behave as before with the extra row; saving a fresh document still encodes a white image (the composite flattens the transparent Layer 1 over the Background); Open keeps its ONE-layer loaded picture. | the 2026-12-22 two-layer-startup round (owner request in chat) | NEW |
| V137 | 2026-12-22 | The WINDOWS RELEASE LANE's first run (GitHub Actions, `.github/workflows/windows.yml`): on master, **Actions → Windows builds → Run workflow** goes green end to end — the unit tests, the fat-LTO release build, the `--help` smoke, the zip packed; the prerelease carries `Russet-windows-x64.zip`; the zip unzips on a Windows 10/11 machine to `russet.exe` + INSTALL.txt; the FIRST launch shows SmartScreen's "Windows protected your PC" and **More info → Run anyway** clears it (once per copy); the exe carries the app icon (title bar / taskbar / Alt-Tab — the .ico embedded by build.rs on Windows release); the window opens, draws, and the basics work (Open/Save dialogs, drawing, undo/redo). The dry-run variant: "create release" OFF produces only a workflow artifact, no prerelease. | the 2026-12-22 Windows-release-lane round (owner request in chat) | NEW |
| V136 | 2026-12-22 | The FLOATING PASTE pass (Windows `cargo run`, SPEC §3.13): Cut a piece (Ctrl+X) and press Ctrl+V — the piece does NOT stamp: it FLOATS at the viewport center (the piece + its dashed rect ants, the canvas under it unchanged, ONE cut row only in the History Tree); drag the piece — it follows the pointer and the RELEASE stamps it there (ONE "paste" tree row, the ants now around the pasted rect); a plain CLICK (inside or outside the piece) accepts it where it floats; ENTER accepts in place; ESC discards (nothing stamped, no node, the selection stays — the next Esc deselects); a re-paste while floating restarts the piece at the viewport center; the piece stays visible PAST the canvas bounds while floating; Ctrl+S mid-float encodes no piece; with the piece waiting the brush cannot paint (the modal contract) but paints right after the commit; a partially-off-canvas drop clips the selection to the surviving strip, a fully-off drop discards the piece with no node; the Edit menu's Paste and the Select panel's Paste button seed the same float; repeated pastes still work (the clipboard survives) | the 2026-12-22 floating-paste round (owner request in chat) | NEW |
| V135 | 2026-12-21 | The DELETE SELECTION pass (Windows `cargo run`, SPEC §3.13): draw something, select a piece of it (any tool selects — the selection is document state) and press **Delete** — the selected pixels vanish, the marching ants STAY, the active layer's History Tree gains ONE row reading "delete" and Ctrl+Z restores the erased pixels; the in-app clipboard is UNTOUCHED — Copy something, Delete a DIFFERENT selection, Ctrl+V still pastes what was copied (nothing landed in the clipboard during the delete); with NOTHING selected Delete is a silent no-op (no node, no Tool Log row); the Edit menu and the Select panel stay as they were (Delete is the KEY only — no new button anywhere) | the 2026-12-21 delete-selection round (PROGRESS.md log) | NEW |
| V134 | 2026-12-21 | The STARTUP PROMPT pass (Windows `cargo run`, SPEC §3.15): take a screenshot within the minute (Win+PrintScreen or a Snipping Tool shot WITH auto-save — a clipboard-only shot is deliberately invisible) and launch the app — the "Edit last screenshot?" modal appears CENTERED on the main window with the question as its whole text, Yes sits RIGHTMOST of the row and the focus sits on Yes (the key outline); ENTER opens the shot like an Open (the title reads the file's name, no dirty star, history = one start node); launch again with NO fresh screenshot — nothing asks; ESC and the ✕ close both decline silently (no open, no error); the No button declines the same way; a screenshot OLDER than a minute (wait one, launch) never asks; while the modal is open NO §3.9 hotkey fires (P/B/E switch nothing, Esc does not deselect); after Yes the file-task machinery behaves (the app is responsive during the decode); on a second screenshot within the minute the NEWEST one is offered. | 2026-12-21 the startup-prompt round (owner request in chat) | open |
| V133 | 2026-12-21 | The WET PREVIEW pass (Windows `cargo run`) — SUPERSEDES V131's wording (the 2026-12-18 tint mechanism is retired by the wet display; the same checks plus the fixed overlap): with a layer's slider at a mid opacity (try ~50), dragging a Line/Curve/Bezier or a Shape shows the PENDING ink at the layer's transparency live and BYTE-EXACT against the released look — the owner's bug is the headline: draw an OPAQUE square, then drag a second OPAQUE square OVER it — the overlap must show the released look ALREADY IN FLIGHT (no extra opacity, no bleed of the first square), and the release must change nothing; over the canvas view's dark checker squares the pending ink now matches the release too (the old ≤12/255 residual is gone); on a MULTI-LAYER document the pending ink renders UNDER the layers above the active one; Esc mid-drag / a mid-gesture tool switch leaves no trace and no history node; undo/redo BETWEEN a polyline's clicks restarts the preview cleanly; Save (Ctrl+S) with a polyline pending encodes NO pending ink; the anchor dots / handle guides / diameter guides stay FULL-COLOR; with the slider at 100 the preview behaves exactly as before; opacity 0 hides the pending paint. | 2026-12-21 the wet-display round (F27 paid) | open |
| V132 | 2026-12-18 | The LAYER DUPLICATION pass (Windows `cargo run`): the Layers toolbar reads `+ \| Dup \| × \| ▲ \| ▼`; hovering Dup shows the "Duplicate layer" tooltip; clicking it inserts a copy directly ABOVE the active layer (it becomes active, its name "<name> copy") carrying the original's current pixels, plane position, visibility and opacity; the clone's History Tree window shows ONE "start" node only (the original's tree is untouched — no ancestors cloned); strokes/undo/redo/jumps on the clone never move the original's tree and vice versa; duplicating a layer mid-history (after a node jump) starts the clone at THAT node's state; an out-of-range click path cannot happen from the UI but the op refuses silently. | 2026-12-18 the layer-duplication round | open |
| V130 | 2026-12-18 | The layer TRANSPARENCY SLIDER pass (Windows `cargo run`): every Layers-window row carries the slider BELOW the name at the name field's width, bare 0..=100 (no value text, no captions) with the hover tooltip "Layer opacity"; dragging it dims/brightens that layer on the canvas LIVE (the other layers and the thumbnails stay undimmed), 0 hides the layer's contribution like an eye-off, 100 restores it; the change marks the document dirty (the title gains `*`, Save writes the dimmed composite); a slider click/drag never selects, renames or reorders the row; undo/redo do not touch the opacity; both themes read fine. | 2026-12-18 the transparency-slider round | open |
| V106 | 2026-12-09 | `nix build` still passes after Cargo.lock gained `winresource` 0.1.34 (+ its `version_check`) and now ALSO `resvg` 0.45 (+ its pure-Rust tree: tiny-skia/usvg and friends — no C libs, so the vendoring story is unchanged in kind); if nixpkgs' vendoring reports a hash mismatch, paste the new hash into flake.nix's `cargoLock` (the flake carries no explicit vendor hash today — expected to be a no-op). | 2026-12-09 the Windows-icon round | open |
| V80 | 2026-11-23 | The fill/wand flood benchmark exists and is permission-locked: it compiles only under the cargo feature `fill-bench` (the default build has none of it), triggers on RUSSET_BENCH_FILL=1, REFUSES to run without RUSSET_BENCH_ALLOWED=1 (exit 2 with a pointer to the rule), then writes `benchmarks/fill_bench_<dev\|release>_<YYYYMMDDHHMMSS>.log` — the UTC timestamp digits-only down to the second, the mode IN the name — carrying the machine specs (CPU model, cores, RAM, kernel, rustc, git HEAD) and per-case nanosecond timings (min/median/mean/p95 of the flood read and the fill write) over 10 deterministic canvases. The agent must not run it without the owner's explicit chat instruction. | 2026-11-23 owner request in chat (the bench + the logging + the agent-lock) | open |
| V32 | 2026-11-17 | The first-open placement fix (Windows `cargo run`; FRESH launch, no drags): resize the main window — every window KEEPS its first-open gaps (Tools: 8 pt from the left edge + the 40/60 vertical ratio; Palette: 8 pt left+bottom; Tool Log: bottom edge flush; Layers: 8 pt right and 36 pt above the bottom — the zoom % label stays clear; History Tree: 8 pt right, 8 pt below the menu bar). Before the fix the never-dragged windows drifted off these boundaries on the first resize and only a manual re-drag re-anchored them. Dragging a window to a boundary afterwards still anchors the dropped gap, as before. | 2026-11-17 first-open anchors entry (PROGRESS-archive.md) | verified in chat by the owner 2026-11-17 ("checked the windows") — kept as an anchor row |

Resolved (kept until the next compaction, then dropped):

- V129, V128, V127, V126, V125, V124, V123, V122, V121, V120, V119 — verified
  2026-12-17 via chat, ONE batch (the owner listed all eleven IDs in his message):
  the canvas-size pseudo-row family (V124 the pinned row's look and menu, V127 its
  selection + the canvas-tree row-reading fix + the canvas-tree undo/redo, V129 the
  paint-active row's secondary half-alpha highlight), the size-model rework with the
  returned 3×3 anchor grid (V125, V126), the History Tree's horizontal-scroll
  cosmetics (V128), the Layers window's first-open position (V123), the Tool Log
  hidden-by-default pass (V122), the web passes (V121 the minified release favicon,
  V120 the WebGL explainer) and the post-split Windows smoke (V119).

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
