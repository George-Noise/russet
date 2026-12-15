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
| V118 | 2026-12-15 | A Windows `cargo run` SMOKE after the split round (pure code motion, gate counts byte-identical): the app opens and draws, a pencil/brush stroke works, undo/redo work, the Layers window shows rows + thumbnails and reorders by drag, the Select tool's rectangle/lasso/wand still select, and the Shape/Line tools commit as before — nothing behavioral changed, this is the "behaves exactly as before" pass (the same shape V4 carried after the 2026-11-13 splits). | PROGRESS.md 2026-12-15 (the split round) | open |
| V117 | 2026-12-15 | The Layers follow-up round clicked through on Windows `cargo run`: a light miniature (an opaque white layer, the light checker squares) shows NO stray pixels past the border in EITHER theme — the corner reads as a crisp rounded ring, content inside, row fill outside (the ring and the cutters are hard-edged meshes now); dragging the Layers window's BOTTOM edge grows it DOWNWARD following the pointer with the top edge staying (and past half the screen — no cap), dragging the TOP edge grows it upward with the bottom staying; a SHRUNK window stays shrunk (no self-re-expansion; the list scrolls inside it); the edge autoscroll during a drag visibly faster (~8.5 rows/s). Folds into the V115/V112/V114 Layers passes if those haven't run yet. | PROGRESS.md 2026-12-15 (the follow-up round) | open |
| V116 | 2026-12-15 | FAILED 2026-12-15 by the owner's own Windows report the same day: stray pixels still poked past the selected miniature's border (the feathered shapes' ~50 %-alpha arc + the cutters' inward fringe — the round was re-cut the same day as hard-edged meshes, see V117); the height drag stopped at half the screen and moved the window body; a shrunk window re-expanded by itself; the autoscroll read slow. The round's OTHER behaviors (the cursors, the insertion-line pair, F2) drew no complaint — they fold into V117's pass. | PROGRESS.md 2026-12-15 (the follow-up round) | open |
| V115 | 2026-12-14 | The Layers polish pass clicked through on Windows `cargo run`: with 8+ layers the list viewport shows FIVE AND A HALF rows and scrolls (the cut-off row hints the scroll), with fewer layers the window hugs its content (no empty stretch below the toolbar, no stuck-tall window after deletions); every canvas miniature carries the thin rounded border; a row hover shows the grab hand and a live drag the grabbing hand (the +/× toolbar buttons the pointer); during a drag the insertion line marks the hovered row's top edge WITHOUT shifting the rows, sits distinct from the selection fill, and disappears on release. Folds into the V112/V114 Layers passes if those haven't run yet. | PROGRESS.md 2026-12-14 (the polish round) | open |
| V114 | 2026-12-14 | The thumbnail checker-area fix clicked through on Windows `cargo run`: a New document 200×600 and one 600×200 show the checker ONLY inside the canvas miniature (the letterbox margins = the plain row background, like under the name); a fresh (white) Layer 1's thumbnail shows NO checker at all — just the miniature strip; a transparent layer (the `+` button) shows the checker strip strictly within the miniature; the other thumbnails (square/4:3 canvases) look unchanged (the miniature fills the box there). Folds into the V112 Layers-rework pass if that hasn't run yet. | PROGRESS.md 2026-12-14 (the checker-area round) | open |
| V113 | 2026-12-11 | The macOS lane's first real run + the friend's M-chip Mac: (1) once the delivery lands on master, Actions → "macOS builds" → Run workflow finishes GREEN (unit tests native on arm64, three release builds, the lipo universal, the --help smoke tests) and publishes the prerelease carrying Russet-macos-arm64.zip / Russet-macos-intel.zip / Russet-macos-universal.zip; (2) on the friend's Apple-silicon Mac: the arm64 zip unzips to Russet.app, launches after the Gatekeeper bypass (Open Anyway / `xattr -cr`), and the app draws, undoes (Cmd+Z / Cmd+Shift+Z), opens/saves via the native dialogs, and the Layers window works (thumbnails, the bottom +/×/▲▼ bar, drag reorder, the right-click menu); the About window shows Platform: macOS; (3) optional: the Intel zip launches through Rosetta 2 on the same Mac. | PROGRESS.md 2026-12-11 (the macOS builds round) | open |
| V112 | 2026-12-11 | The Layers-window rework clicked through on Windows `cargo run`: every row shows the letterboxed thumbnail over the transparency checker (4rem × 3rem; a wide canvas letterboxes vertically, a tall one horizontally; the thumbnail follows the layer's pixels) and EVERY row keeps the same height; the bottom toolbar — `+` adds a layer, `×` deletes the ACTIVE layer with the confirm dialog, ▲/▼ move the ACTIVE layer; a LEFT-button drag of a row reorders the stack live (the dragged layer stays selected, one "Layer moved" Tool Log row per drag); a right-click on a row opens the menu with Rename / Show-Hide / Move to Top / Move to Bottom / Delete layer, and every item acts; the rename editor takes keyboard focus as it appears. | PROGRESS.md 2026-12-11 (the Layers rework round) | open |
| V106 | 2026-12-09 | `nix build` still passes after Cargo.lock gained `winresource` 0.1.34 (+ its `version_check`) and now ALSO `resvg` 0.45 (+ its pure-Rust tree: tiny-skia/usvg and friends — no C libs, so the vendoring story is unchanged in kind); if nixpkgs' vendoring reports a hash mismatch, paste the new hash into flake.nix's `cargoLock` (the flake carries no explicit vendor hash today — expected to be a no-op). | 2026-12-09 the Windows-icon round | open |
| V80 | 2026-11-23 | The fill/wand flood benchmark exists and is permission-locked: it compiles only under the cargo feature `fill-bench` (the default build has none of it), triggers on RUSSET_BENCH_FILL=1, REFUSES to run without RUSSET_BENCH_ALLOWED=1 (exit 2 with a pointer to the rule), then writes `benchmarks/fill_bench_<dev\|release>_<YYYYMMDDHHMMSS>.log` — the UTC timestamp digits-only down to the second, the mode IN the name — carrying the machine specs (CPU model, cores, RAM, kernel, rustc, git HEAD) and per-case nanosecond timings (min/median/mean/p95 of the flood read and the fill write) over 10 deterministic canvases. The agent must not run it without the owner's explicit chat instruction. | 2026-11-23 owner request in chat (the bench + the logging + the agent-lock) | open |
| V32 | 2026-11-17 | The first-open placement fix (Windows `cargo run`; FRESH launch, no drags): resize the main window — every window KEEPS its first-open gaps (Tools: 8 pt from the left edge + the 40/60 vertical ratio; Palette: 8 pt left+bottom; Tool Log: bottom edge flush; Layers: 8 pt right and 36 pt above the bottom — the zoom % label stays clear; History Tree: 8 pt right, 8 pt below the menu bar). Before the fix the never-dragged windows drifted off these boundaries on the first resize and only a manual re-drag re-anchored them. Dragging a window to a boundary afterwards still anchors the dropped gap, as before. | 2026-11-17 first-open anchors entry (PROGRESS-archive.md) | verified in chat by the owner 2026-11-17 ("checked the windows") — kept as an anchor row |

Resolved (kept until the next compaction, then dropped):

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
