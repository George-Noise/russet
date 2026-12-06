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
| V95 | 2026-12-06 | The line rework (Windows `cargo run` and/or the web build): (a) the Line tool's panel shows THREE mode buttons — Straight / Polyline (a NEW sharp zigzag icon) / Bezier (the old smooth emblem) — and a "Caps:" row of two checkbox-buttons (left = the line's START cap, right = its END; checked = rounded, unchecked = flat); (b) with the Polyline mode: click a placed point and DRAG it — the point moves live BEFORE anything lands on the canvas; the committed corners are SMOOTH (round) — the old miter spikes from the screenshots are gone; (c) with the Bezier mode: click-drag on empty canvas pulls a symmetric handle pair out of the new anchor; the curve bends toward the handles; click an anchor or a handle and drag to adjust it before the commit; Enter/double-click commits, Esc cancels, Backspace pops the last anchor; (d) the caps: both checked = the fully-rounded look (the startup state), one checked = that end rounded and the other flat, none checked = both ends flat (a single-point line draws NOTHING then); (e) THE PREVIEW NOW LOOKS EXACTLY LIKE THE COMMIT (the commit's own rasterizer paints the preview) — the screenshots' oversized start circle and missing end cap cannot recur; (f) the drawing outside the canvas and the Fill/Eyedropper/Select tools behave exactly as before. | 2026-12-06 owner request in chat (line editing, Bezier curves, icon swap, smooth corners, per-end caps) | open |
| V94 | 2026-12-05 | The no-op gesture rule (Windows `cargo run` and/or the web build): with pencil, brush and eraser — click OUTSIDE the canvas and drag a stroke entirely outside it: the History Tree and the Tool Log gain NOTHING (before the fix every stray click recorded a "Pencil/Brush/Eraser stroke" node); a stroke that ENTERS the canvas records exactly one node as before; with the Line and Shape tools — a drag entirely outside the canvas records nothing, an on-canvas drag records as before; with the Text tool — an anchor placed outside the canvas (click outside the canvas, type, Apply) records nothing, on-canvas text records as before; with an active selection — a pencil/brush/eraser stroke entirely OUTSIDE the selection (but on the canvas) records nothing and leaves the canvas untouched, the same for a Line/Shape drag fully outside the selection and for text anchored outside it; with the Select tool — a plain CLICK inside the selection (no drag) records no "Selection moved" node and the pixels stay (before the fix the click recorded a move node), a real drag still records ONE move node; the Fill/Eyedropper/Select-region tools behave exactly as before. | 2026-12-05 owner request in chat ("pencil and brush create a history node even when nothing changed on the canvas — a click or stroke outside the canvas; almost all tools do it; fill/eyedropper/selection don't") | open |
| V93 | 2026-12-04 | The asset round's sign-off (nothing to build or run): approve the FINAL folder name — applied VERBATIM as the owner typed it, `assets/made-without-ai/` (the reply flags that "whithout" reads as a typo of "without"; one word renames it to `made-without-ai` if he wants the corrected spelling) — the folder name itself is the durable marker that its contents are made WITHOUT AI by the owner (a human); the round-1 README stays deleted (the provenance record lives in PROGRESS.md + this debt); also open the shipped SVG once in a viewer and confirm it is exactly the drawing he made (byte-identical to the uploaded drawing.zip's icon.svg — sha256 b3b50c6e…, printed in full in the delivery reply). | 2026-12-04 owner decisions in chat (translated: folder name made-without-ai; same round rules — no builds/tests) | open |
| V84 | 2026-11-25 | The web touch + smartphone round (the web build, `trunk serve`/`trunk build --release`, ideally a REAL phone; plus one native `cargo run`): (a) two-finger drag pans smoothly (the content follows the fingers), AND a two-finger pinch SPREAD/PINCH zooms continuously anchored at the pinch midpoint — the content between the fingers stays under them (the zoom and the pan ride the SAME gesture; amended 2026-11-26), one finger still paints, and a second finger landing (STAGGERED — the fingers land in different frames, owner's second report 2026-11-26) takes over — the touch session's tool marks are REVERTED (amended 2026-11-26, see V86: the painted part no longer stays — the attempt must leave no marks, and the trigger is the RAW Touch stream, not the gesture) — and nothing paints for the rest of the touch session — the leftover finger pans only, painting resumes after every finger lifts; (b) on a phone-width viewport (~360-430 pt wide): the Tool Log window starts HIDDEN but the View ▸ Tool Log item IS there — turning it on shows the window (amended 2026-11-26: the hiding is STARTUP-only), every floating window first-open FLUSH against its edges (Tools/Palette/Layers/History Tree), and the compact rules hold after a phone rotation too — rotating must NOT show, hide or re-hide any window (the startup latch never re-runs; whatever the user toggled stays); (c) a desktop-width web session is unchanged (8 pt gaps, the Tool Log shows), and the native legs: the MIDDLE-BUTTON drag and Space+LMB pans MOVE the view again (the drag-delta line lost in the 2026-11-13 split, restored 2026-11-25 — on the previously delivered build they did nothing). | 2026-11-25 owner request in chat (multitouch pan in web, web-only for now, no native Android build planned; the Tool Log hidden on smartphone web; every window flush to the edges at 0 on smartphones) | open |
| V80 | 2026-11-23 | The fill/wand flood benchmark exists and is permission-locked: it compiles only under the cargo feature `fill-bench` (the default build has none of it), triggers on RUSSET_BENCH_FILL=1, REFUSES to run without RUSSET_BENCH_ALLOWED=1 (exit 2 with a pointer to the rule), then writes `benchmarks/fill_bench_<dev\|release>_<YYYYMMDDHHMMSS>.log` — the UTC timestamp digits-only down to the second, the mode IN the name — carrying the machine specs (CPU model, cores, RAM, kernel, rustc, git HEAD) and per-case nanosecond timings (min/median/mean/p95 of the flood read and the fill write) over 10 deterministic canvases. The agent must not run it without the owner's explicit chat instruction. | 2026-11-23 owner request in chat (the bench + the logging + the agent-lock) | open |
| V66 | 2026-11-21 | The selection-clip pass (Windows `cargo run` AND the web build): with a selection active, EVERY painting tool paints only INSIDE it — make a rect (and a lasso) selection and draw across its boundary with the pencil, the brush, the eraser, the Line/Curve, the Shape and the Text: nothing outside the selection changes, everything inside works normally (the eraser erases only inside; the live previews also stop at the selection's bounds); with NO selection the behavior is exactly as before; the selection's own ops (move/copy/cut/paste/crop) are unchanged. | 2026-11-21 owner request in chat ("the selection confines the canvas changes to its own area") | open |
| V46 | 2026-11-20 | The smooth-stroke Linux pass (NixOS, BOTH backends — X11 AND Wayland), the flake's native lanes (`nix run` release / `nix run .#russet-dev`): draw SLOW and FAST diagonals and curves with the pencil — the 1 px trail is an EVEN staircase, the SAME pattern for the same gesture regardless of speed or machine; fast strokes stay smooth on the pencil, brush and eraser (no polygon runs); translucent colors do not darken at the joints; a single click sets exactly one pixel; the stroke ends exactly on the release pixel; undo still records one node per gesture. Run both backends: the Wayland session AND X11 (an X11 session or `WINIT_UNIX_BACKEND=x11`). | 2026-11-20 owner request in chat (V45's pass covered Windows + Web; the Linux legs stayed unchecked) | open — the Wayland leg verified 2026-11-21 via chat (owner: "checked V46 Wayland on GNOME"); the X11 leg remains |
| V32 | 2026-11-17 | The first-open placement fix (Windows `cargo run`; FRESH launch, no drags): resize the main window — every window KEEPS its first-open gaps (Tools: 8 pt from the left edge + the 40/60 vertical ratio; Palette: 8 pt left+bottom; Tool Log: bottom edge flush; Layers: 8 pt right and 36 pt above the bottom — the zoom % label stays clear; History Tree: 8 pt right, 8 pt below the menu bar). Before the fix the never-dragged windows drifted off these boundaries on the first resize and only a manual re-drag re-anchored them. Dragging a window to a boundary afterwards still anchors the dropped gap, as before. | 2026-11-17 first-open anchors entry (PROGRESS-archive.md) | verified in chat by the owner 2026-11-17 ("checked the windows") — kept as an anchor row |
| V30 | 2026-11-17 | Approve the 8 whole-app scenarios ONE BY ONE (in chat): every scenario in the OWNER-LOCKED suite `app/scenarios/tests.rs` carries an `OWNER STATUS: NOT YET CONFIRMED` marker and the header holds the confirmation ledger (0 of 8 approved) — the owner's word flips each marker to CONFIRMED <date>. Before approving, note the three code-corrected steps from the chat round: the BR crop lands the dab at (100,100); scenario 5 needs THREE undos to reach 800×600; scenario 3's fork hangs off the mark's node (see the 2026-11-17 scenario-suite entry in PROGRESS-archive.md). | 2026-11-17 launch-args + markers entry (PROGRESS-archive.md) | **parked by the owner 2026-11-17** (owner: "V30 is on pause, I'm tired of checking it, we're on lighter tasks/edits now") — re-ask only when he returns to it |

Resolved (kept until the next compaction, then dropped):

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
