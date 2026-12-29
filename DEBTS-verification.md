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
| V148 | 2026-12-28 | The CLOSE-MODAL pass (Windows `cargo run`, SPEC §3.7): draw ONE stroke (the title shows `*Untitled - Russet`), then close the window every way — the title bar's **✕**, **Alt+F4**, **File ▸ Exit** — each opens the centered "Unsaved Changes" dialog reading "You have unsaved changes. Discard them and close?"; **Cancel** closes the dialog and the app STAYS OPEN (the stroke intact); **OK** quits the app discarding the changes (nothing is written); a FRESH never-touched document closes silently — no dialog, the app quits at once. The scripted Xvfb probe (`scripts/gui_close_modal_probe.py`, 8 frames) covered the same loop headless. | the 2026-12-28 close-modal round (owner request in chat: "добавь модалку при закрытии если файл не сохранён") | NEW |
| V147 | 2026-12-28 | The GRAYED-KNOB pass (Windows `cargo run`, SPEC §3.7): open the Save dialog and flip through the formats — **PNG** and **JPEG** look exactly as before (the "Compression" slider with its live caption, the "Quality" slider with its live caption, the locked Lossless rows); **BMP** and **WebP** now show a THIRD row between the locked-ON Lossless row and the one-line reason: "Compression / Quality" — a GRAYED (disabled) slider with NO number — dragging or clicking it changes nothing; the composed name still flips with the format (Untitled.bmp / Untitled.webp); the dialog still hugs its content (one row taller than before for BMP/WebP). The scripted Xvfb probe covered the same rows headless (PNG unchanged, BMP/WebP grayed). | the 2026-12-28 grayed-knob round (owner request in chat: "не скрыта, а задизейблина") | NEW |
| V146 | 2026-12-28 | The MERGE-DOWN + ARCHIVE pass (Windows `cargo run`, SPEC §3.6): the toolbar row reads `+ | Dup | Merge | × | ▲ ▼` with `Archive` on the second row; **Merge** on the bottom layer is DISABLED (grayed), on any other it blends the ACTIVE layer into the one below — the canvas keeps showing the same bytes (both opacities baked in: try a half-transparent top layer, the look must not change); the survivor's History Tree gains ONE "merge" row (no color chip) and undo (Ctrl+Z) walks the merge back pixel-wise (the upper layer does NOT come back on undo — it lives in the archive); the archived layer appears in the toolbar's **Archive (1)** button — the click flips the SAME window to the archive list (the canvas row and the layer toolbar swap for `Back | Restore | Delete`, Restore/Delete disabled while nothing is selected); a click on an archived row highlights it (multi-select — click several), **Restore** returns EVERY selected layer to the stack's top (the newest archived ends topmost, active) with ONE "Layer restored" log row, **Delete** drops every selected layer for good with ONE "Archived layer deleted" row (no confirm dialog yet); **Back** returns to the layer list; the restored layer keeps its own pixels/plane position/name/opacity/visibility AND its own history tree; a New/Open resets the archive view. The scripted Xvfb probe (`scripts/gui_merge_archive_probe.py`, 6 frames) covered the same loop headless. | the 2026-12-28 merge-down + archive round (owner request in chat — the first iterative cut) | NEW |
| V145 | 2026-12-28 | The WEBP PASS (Windows `cargo run`, SPEC §3.7): the Save dialog's format dropdown offers "WebP image" — the Lossless row shows locked-ON "(always — the WebP save is lossless)" with the one-line reason and NO knob (NOTE: the 2026-12-28 grayed-knob round superseded the NO-knob detail — the knob slot is now a DISABLED "Compression / Quality" row; see V147); a WebP save lands `name.webp` that reopens correctly (transparency intact — the save is lossless); a LOSSY WebP file (from the web or a converter) OPENS fine; the Open dialog's filter lists .webp; a copied .webp FILE in Explorer pastes via Ctrl+V (the CF_HDROP probe's new extension); the PNG/JPEG/BMP saves are unchanged. | the 2026-12-28 WebP round (F17 paid; owner request in chat) | NEW |
| V143 | 2026-12-23 | The OS-CLIPBOARD BRIDGE pass (Windows `cargo run`, SPEC §3.9): Copy a piece (Ctrl+C) — pasting into NOTEPAD lands a 16-character random string (the token), NOT the pixels; Copy in PAINT, Ctrl+V in russet — the image floats at the viewport center (drag/click/Enter commits it, ONE paste node); a SCREENSHOT larger than the canvas — the "Paste Image" modal asks (the sizes read both figures): **Scale to fit** floats the piece INSIDE the canvas (the aspect kept), **Full size** floats it native and the commit keeps only the on-canvas strip, **Cancel**/✕ places nothing; foreign text on the clipboard (copy a word from anywhere) — Ctrl+V still pastes the in-app piece; nothing copied anywhere and nothing in-app — Ctrl+V does nothing; the in-app Copy→Paste loop still works as before (the token match path); the web build still pastes in-app as before. | the 2026-12-23 OS-clipboard round (owner request in chat: the token protocol + the image paste + the oversized modal) | NEW |
| V137 | 2026-12-22 | The WINDOWS RELEASE LANE's first run (GitHub Actions, `.github/workflows/windows.yml`): on master, **Actions → Windows builds → Run workflow** goes green end to end — the unit tests, the fat-LTO release build, the `--help` smoke, the zip packed; the prerelease carries `Russet-windows-x64.zip`; the zip unzips on a Windows 10/11 machine to `russet.exe` + INSTALL.txt; the FIRST launch shows SmartScreen's "Windows protected your PC" and **More info → Run anyway** clears it (once per copy); the exe carries the app icon (title bar / taskbar / Alt-Tab — the .ico embedded by build.rs on Windows release); the window opens, draws, and the basics work (Open/Save dialogs, drawing, undo/redo). The dry-run variant: "create release" OFF produces only a workflow artifact, no prerelease. | the 2026-12-22 Windows-release-lane round (owner request in chat) | NEW |

Resolved (kept until the next compaction, then dropped):

- V80 — closed 2026-12-28 by the owner's explicit chat instruction ("запусти у
  себя V80 один раз сейчас и запиши результаты и закрой долг"): ONE release-lane
  run in the agent sandbox (`RUSSET_BENCH_FILL=1 RUSSET_BENCH_ALLOWED=1 cargo
  run --release --features fill-bench`, HEAD dfd7c81) —
  `benchmarks/fill_bench_release_20261228081054.log` (Intel Xeon, 2 cores,
  ~4 GB RAM, rustc 1.99.1; 10 deterministic canvases, ns min/median/mean/p95).
  Reference medians: full-HD solid fill ≈ 8.57 ms flood + 4.48 ms write (a full
  click ≈ 13.0 ms); 800×600 solid ≈ 1.97 + 1.04 ms (≈ 3.07 ms); the blob disc ≈
  450 + 214 µs; the V78 all-masked path ≈ 1.97 ms + 0.18 ms; a single pixel ≈
  18 µs. THE POLICY (owner clarification the same message): the bench is the
  AGENT-SIDE measuring tool — the owner asks the agent to run it when HE wants
  numbers, because the sandbox is roughly reproducible run to run while the
  owner's machines differ; the agent-run logs are the shared comparable
  reference (the durable wording lives in `fill_bench.rs`'s doc; F31 measures
  against them).

- V32 — closed 2026-12-28: the owner re-confirmed the first-open placement
  pass in chat ("Проверил V32"); the row had been verified 2026-11-17 and kept
  as an anchor row — the anchor retires with his word. The open table now
  holds ONLY V143, V137 and V145.

- V144, V142, V141, V140, V139, V138, V136, V135, V134, V133, V132, V130, V106 —
  verified 2026-12-24 via chat, ONE batch (owner: "Проверил V144 V142 V141 V140
  V139 V138 V136 V135 V134 V133 V132 V130 V106"): the Explorer file-copy pass
  (V144), the checker contrast (V142), the resize dialog's new UI (V141), the web
  launch (V140), the text entry (V139), the two-layer startup (V138), the floating
  paste (V136), the delete-selection pass (V135), the startup prompt (V134), the
  wet preview (V133), the layer duplication (V132), the transparency slider (V130)
  and the nix build over winresource+resvg (V106). V143 and V137 were NOT in the
  batch and stay open (re-asked 2026-12-24).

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
