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
| V96 | 2026-12-06 | The shape-preview fidelity pass (Windows `cargo run` and/or the web build). AMENDED 2026-12-06 after the owner's first click-through: the OLD artifacts (the bowtie fans) are gone and the preview matches the commit — but a NEW defect surfaced: at Size 100 a shape SMALLER than the band rendered as a ring with a bogus uncovered middle (the owner's second screenshot; the folded inner contour of tiny-skia's stroker excluding the interior). THE FIX (same day): the fold-safe silhouette band — when the stroker would fold on the ellipse's curvature, the band renders as [bounds + reach] minus [bounds − reach]; when the band swallows the shape it paints SOLID (the owner's "no hole at small sizes"). RE-CHECK: 1. Shape, Ellipse, Size 100, a SMALL circle/ellipse (diameter under ~100) — the result is a SOLID blob, no hole, in all three placements (Outside keeps its true ring look for big shapes, but a small shape under Outside shows the band around it — check it reads sensibly). 2. The same at a normal size (~200 wide ellipse) — a clean ring/lens, smooth, no ripples. 3. Rectangle at Size 100 small — solid. 4. The preview == the commit as before. 5. Normal widths (1-30) — the classic ring look unchanged. | 2026-12-06 owner report in chat (V96's first pass: the old artifacts gone, the small-shape hole found; "должно быть что при маленьком размере без дырки") | open |
| V97 | 2026-12-06 | The per-mode line icons in the History Tree (Windows `cargo run` and/or the web build). A line commit now records its DRAWN MODE on the history node (`ActionKind::Line(LineMode)`), and the tree row draws the Line panel's mode-button mark: the unbent segment for Straight, the sharp zigzag for Curve, the smooth emblem for Bezier — the same pictures the Line panel's mode buttons draw, rasterized at the row size. RE-CHECK: 1. Draw a STRAIGHT line (press-drag-release) — its tree row shows the unbent-segment mark. 2. Draw a CURVE polyline (click vertices, Enter) — the sharp-zigzag mark. 3. Draw a BEZIER (click anchors, Enter) — the smooth emblem. 4. The three marks differ from each other and match the Line panel's mode buttons the user drew with. 5. The Tool Log rows still read Line/Curve/Bezier. 6. The fallback words (the frame before the atlas paints) read line/curve/bezier. | the owner's request in chat 2026-12-06 ("добавить разные иконки на разные линии в инструменте Line чтобы в дереве истории было точно понятно какая именно линия использовалась") | open |
| V98 | 2026-12-06 | The single-cap wedge fix (Windows `cargo run` and/or the web build). A line with ONLY ONE cap checked used to leave a thin white gap (a wedge) between the cap and the line body — worst on Bezier ends, where the body's butt cut and the cap's chord plane fanned apart. The fix paints ONE round stroke and clips every uncapped end at its own cap plane. RE-CHECK: 1. Line panel: uncheck the LEFT cap only (start flat, end rounded); draw a straight line — the start end is flat, the end cap meets the body with NO gap at any zoom. 2. Same with the RIGHT cap unchecked — mirrored. 3. Draw a curved Bezier (two anchors, handles pulled) with one cap — no wedge, no thin seam at the rounded end. 4. Draw a polyline (Curve) with one cap — clean. 5. Both caps unchecked — a plain flat-ended line (no round caps hiding at the ends). 6. Both caps checked — the fully rounded look, unchanged. 7. Translucent color with one cap — the body and the cap read the SAME translucency (no darker seam line). | the owner's report in chat 2026-12-06 ("Когда выбран только один Cap то происходит какой-то белый зазор между Cap и линией, когда выбраны все 2 Cap то нормально всё"), two screenshots | open |
| V99 | 2026-12-06 | The returning-segment cut fix (Windows `cargo run` and/or the web build). A kinked polyline or a Bezier whose SECOND segment comes back (the owner's screenshot: a wide V) used to lose body wherever it passed behind an uncapped end's cut plane — the V98 half-plane clips were infinite. The caps now paint a butt stroke plus the rounded end's half-disk with coverage ADDED (no clips). RE-CHECK: 1. Line panel: draw a wide kinked polyline (the second segment returns toward the start); uncheck ONE cap — every part of the body survives, only the chosen end's shape changes (flat vs round). 2. Same with both caps unchecked — a plain flat-ended kink, no round caps hiding at the ends, no cut-out wedge near the kink. 3. Same with the curved Bezier and a Bezier whose end curls back — nothing eaten. 4. One cap on a straight line at any zoom — no wedge between the cap and the body (the V98 re-check still holds). 5. Translucent color with one cap — the body and the cap read the SAME translucency. | the owner's report in chat 2026-12-06 ("обнаружил баг с ломаной и безье когда возвращаю в обратную сторону второй сегмент, то есть отключение Cap обрезает и то что не следовало бы"), one screenshot | open |
| V100 | 2026-12-07 | The one-cap SPEED pass (Windows `cargo run` and/or the web build). Drawing a line with ONE cap checked used to lag the preview on long strokes: the V99 lane built a padded scratch, stroked into it, added the cap disk and blitted the box back every frame. The one-cap shape now paints as ONE silhouette fill straight on the layer (the same look, measured 4.1× faster — the same speed class as the both-caps stroke). RE-CHECK: 1. Line panel: one cap checked; draw LONG polylines and Beziers (100+ px wide, big curls) — the preview follows the pointer with no extra lag versus both-caps drawing. 2. The look is UNCHANGED: flat end where unchecked, round cap where checked, no wedge, no seam at any zoom. 3. Translucent color with one cap — uniform translucency. 4. A returning kink with one cap — the body stays whole (the V99 re-check still holds). | the owner's report in chat 2026-12-07 ("Последнего бага нет, но теперь алгоритм когда один из Cap выключен очень неэффективен, нужно сделать чтобы работало быстро") | open |
| V101 | 2026-12-07 | The Bezier speed + caps pass (Windows `cargo run` and/or the web build). Drawing Beziers with one cap checked used to lag the preview badly AND toggling a cap off looked like it did nothing (per-sample disks painted over the uncapped butt plane). The silhouette now folds the chain into ~0.15 px-sag chords (3.7× faster on the bench), the uncapped ends are exact butt cuts, and the dirty rect no longer inflates by far-pulled handles. RE-CHECK: 1. Bezier, one cap on: drag a handle on a LONG curve — the preview follows with no extra lag versus a polyline. 2. Toggle each cap off/on on a Bezier — the ends visibly switch round/flat. 3. Long handles pulled far off the curve — the preview stays responsive. 4. The V99/V100 re-checks still hold (returning kinks, wedge-free seams, translucent one-blend). | the owner's report in chat 2026-12-07 ("очень медленно работает алгоритм в безье и при этом не работает отключение Cap в безье если хотя бы один Cap включён") | open |
| V102 | 2026-12-07 | The stubby-dash fix (Windows `cargo run` and/or the web build). Draw a SHORT line/curve (shorter than the brush width) with one cap on — the uncapped end must be a clean FLAT cut the full stroke width, with no round bulge past it and no notch in the cut; with both caps on — a clean capsule. RE-CHECK: 1. A 5-10 px straight dash, width 30, one cap: flat cut + round cap. 2. The same with both caps: capsule. 3. A short CURVE/Bezier — the same ends. 4. Long lines unchanged (caps identical to V101). | the owner's screenshot 2026-12-07 ("[когда рисуется маленькая чёрточка то получается что-то корявое") | open |
| V80 | 2026-11-23 | The fill/wand flood benchmark exists and is permission-locked: it compiles only under the cargo feature `fill-bench` (the default build has none of it), triggers on RUSSET_BENCH_FILL=1, REFUSES to run without RUSSET_BENCH_ALLOWED=1 (exit 2 with a pointer to the rule), then writes `benchmarks/fill_bench_<dev\|release>_<YYYYMMDDHHMMSS>.log` — the UTC timestamp digits-only down to the second, the mode IN the name — carrying the machine specs (CPU model, cores, RAM, kernel, rustc, git HEAD) and per-case nanosecond timings (min/median/mean/p95 of the flood read and the fill write) over 10 deterministic canvases. The agent must not run it without the owner's explicit chat instruction. | 2026-11-23 owner request in chat (the bench + the logging + the agent-lock) | open |
| V46 | 2026-11-20 | The smooth-stroke Linux pass (NixOS, BOTH backends — X11 AND Wayland), the flake's native lanes (`nix run` release / `nix run .#russet-dev`): draw SLOW and FAST diagonals and curves with the pencil — the 1 px trail is an EVEN staircase, the SAME pattern for the same gesture regardless of speed or machine; fast strokes stay smooth on the pencil, brush and eraser (no polygon runs); translucent colors do not darken at the joints; a single click sets exactly one pixel; the stroke ends exactly on the release pixel; undo still records one node per gesture. Run both backends: the Wayland session AND X11 (an X11 session or `WINIT_UNIX_BACKEND=x11`). | 2026-11-20 owner request in chat (V45's pass covered Windows + Web; the Linux legs stayed unchecked) | open — the Wayland leg verified 2026-11-21 via chat (owner: "checked V46 Wayland on GNOME"); the X11 leg remains |
| V32 | 2026-11-17 | The first-open placement fix (Windows `cargo run`; FRESH launch, no drags): resize the main window — every window KEEPS its first-open gaps (Tools: 8 pt from the left edge + the 40/60 vertical ratio; Palette: 8 pt left+bottom; Tool Log: bottom edge flush; Layers: 8 pt right and 36 pt above the bottom — the zoom % label stays clear; History Tree: 8 pt right, 8 pt below the menu bar). Before the fix the never-dragged windows drifted off these boundaries on the first resize and only a manual re-drag re-anchored them. Dragging a window to a boundary afterwards still anchors the dropped gap, as before. | 2026-11-17 first-open anchors entry (PROGRESS-archive.md) | verified in chat by the owner 2026-11-17 ("checked the windows") — kept as an anchor row |
| V30 | 2026-11-17 | Approve the 8 whole-app scenarios ONE BY ONE (in chat): every scenario in the OWNER-LOCKED suite `app/scenarios/tests.rs` carries an `OWNER STATUS: NOT YET CONFIRMED` marker and the header holds the confirmation ledger (0 of 8 approved) — the owner's word flips each marker to CONFIRMED <date>. Before approving, note the three code-corrected steps from the chat round: the BR crop lands the dab at (100,100); scenario 5 needs THREE undos to reach 800×600; scenario 3's fork hangs off the mark's node (see the 2026-11-17 scenario-suite entry in PROGRESS-archive.md). | 2026-11-17 launch-args + markers entry (PROGRESS-archive.md) | **parked by the owner 2026-11-17** (owner: "V30 is on pause, I'm tired of checking it, we're on lighter tasks/edits now") — re-ask only when he returns to it |

Resolved (kept until the next compaction, then dropped):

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
