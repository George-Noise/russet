### 2026-12-28 — Re-running `cargo test` ad-hoc right after verify.sh paid a full codegen rebuild and hit the 5-minute tool timeout

- What happened (expected vs actual): after the green gate the agent wanted the
  exact per-lane test counts and ran `cargo test --profile gates` +
  `--features mcp` ad-hoc — expected seconds on a warm lane; actual: the
  clippy/`--all-targets` stages had re-fingerprinted the test targets, so each
  ad-hoc lane paid a full codegen rebuild again (the exact trap TIMING.md
  "Reading the numbers" warns about), the combined command hit the 300 s tool
  timeout and was killed with NOTHING captured.
- How it showed up: a killed command mid-build, ~5 minutes wasted, and one more
  full verify.sh pass needed afterwards to get the counts cleanly.
- Cost: ~6 minutes total.
- Could improve: none, one-off — the rule is already written in TIMING.md; the
  fix is behavioral: capture the counts from verify.sh's own output the FIRST
  time (tee the whole gate log to a file, never `| tail` it away).

### 2026-12-23 — GUI probe round-trip: the mcp_smoke.Russet client spawns the binary BARE

- what: the checker-contrast probe drove the app through `mcp_smoke.Russet` (for the MCP
  `set_active_layer 0` call) and then xdotool-dragged the canvas expecting an ERASER pass —
  but `Russet.__init__` runs `Popen([binary])` with NO launch arguments, so the app came up
  with the default Pencil and drew a 1-px black line along the drag row instead of erasing;
  the x11grab probe read a uniform (0,0,0) strip and went RED.
- how it showed: the verdict line + the frame's strip; the unerased control pixel stayed
  pure white, so the screen coordinates were right and the TOOL was wrong — the black line
  is a Pencil stroke (`draw_segment` at size 1.0 is also the MCP `add_stroke` signature).
- cost: one probe round (~1 min) + a small edit; the fix — a ~20-line inline JSON-RPC
  handshake spawning `[BIN, "--tool", "eraser"]` — lives in the probe script (outside the
  repo, per the delivery-ritual hygiene).
- what could improve: `mcp_smoke.Russet` could take extra argv (a second constructor
  argument), or SANDBOX.md could carry one line — "the smoke client cannot pass launch
  args; hand-roll the handshake when a probe needs `--tool`". None urgent: the standard
  `visual_driver.py` lane never needs launch args.

### 2026-12-22 — The standard visual_driver ran stale against master (the two-layer round never updated it)

- What happened: the text-tool round's done-gate includes a green `visual_driver.py` run — the run FAILED at `layers_independent` before any of the round's own probes. Expected: a fresh layer at index 2 holding root + its own stroke; actual: the previous scenario's fork tree.
- Why: the scenario still encoded the ONE-layer startup's index arithmetic (`set_active 0` = "the drawing layer"), while the two-layer-startup round (master HEAD, the same day) made index 0 the Background — that round updated 21 Rust test files but not the Python driver.
- Cost: ~15 min of forensics (a state probe replaying the exact MCP sequence to separate "stale scenario" from "MCP surface regression") plus a fix pass; the standard driver had silently been red since the two-layer round landed.
- What could improve: rounds that change the STARTUP/document shape should grep `scripts/visual_driver.py` in the same edit (the driver is the done-gate for GUI-visible features — a stale scenario makes every later round's gate look broken).

### 2026-12-22 — the floating-paste GUI probe: three input/pixel traps cost ~40 min

- **What happened:** the new Xvfb probe for the floating-paste feature kept failing
  against a CODE-PASSING implementation: (1) the xdotool press/move/release sequence
  issued back-to-back coalesced into ONE egui frame — the Select handler consumed the
  press and returned, the release was dropped, the select drag never engaged, and every
  later combo no-op'd silently against the empty selection; (2) the calibration scan
  matched the raw X root cursor (a bold dark ✕ at the parked pointer) instead of the
  drawn mark, so the probe "verified" geometry against a phantom; (3) the canvas
  snapshot checks read RGB darkness — erased (alpha-0) pixels convert to black, so the
  cut hole read as ink.
- **How it showed up:** green checks that contradicted each other (the piece "floating"
  while the cut never fired), then a mouse-drag commit that landed the ink exactly right
  while the tree check reported no node (the tree text is one-line JSON; the line-based
  kind parser returned one kind for the whole tree).
- **What it cost:** ~40 min of probe iterations plus one wasted full-delivery cycle;
  no rebuilds (the code was green the whole time).
- **What could improve:** done in the same round — SANDBOX.md pitfall 14 carries all
  three traps + the deterministic window-pinning recipe; a future canvas-drag probe
  copies the working paste_probe.py pattern (sleeps between pointer calls, the pointer
  parked off-canvas before detection shots, alpha-channel snapshot checks).

### 2026-12-21 — the recycled sandbox triple cost: re-clone + rustup + the mcp lane's first compile

- What happened: the session started from a RECYCLED sandbox (AGENTS.md's standing
  expectation), and this round's costs stacked three deep: the repo was gone (a fresh
  `git clone` — seconds, harmless), rustup + the pinned 1.99.1 toolchain were gone
  (the install ran before anything else, as `sandbox_check.sh` prescribes), and every
  cargo lane was cold.
- How it showed up: the first `cargo check` cost ≈1m 22s, the detached gates warm-up
  ≈1m 39s — both fine and recorded in TIMING.md. The real bite: the MCP feature's
  FIRST gates-lane compile (clippy + the mcp test binary) ran past TWO 600-s command
  timeouts — the tool calls were killed mid-compile both times, and the work only
  completed when re-issued (once as a foreground retry, once as a detached background
  job whose log the session polled). No work was lost — cargo resumed where the kills
  left it — but two 10-minute tool calls looked like failures and cost two waiting
  rounds.
- What it cost: ~25 minutes of wall-clock across the session, two killed tool calls,
  one manual background-log detour.
- What could improve: none actionable on the repo's side — the cold-vs-hot economics
  are the accepted cost (the warm-target store is retired by owner decision), and the
  mcp lane's first compile is simply heavier than 600 s from zero on this sandbox.
  The working pattern (issue the heavy lane DETACHED from the start, poll the log)
  sidesteps the timeout entirely and is what the next sessions should do by default
  on a cold sandbox.

### 2026-12-17 — re-running the gate lanes back-to-back after verify.sh cost a 300 s timeout for nothing

- What happened: after `verify.sh` finished ALL GATES GREEN (41 s, both test lanes hot), the
  agent re-ran `cargo test --profile gates` and then `cargo test --profile gates --features mcp`
  in one shell command just to READ the exact pass counts for the PROGRESS.md entry (the
  tail of verify.sh's output had scrolled past the default lane's line). The first lane
  flipped the feature fingerprints, so the mcp lane went into a recompile, and the whole
  command was killed at the 300 s tool timeout with nothing to show.
- Expected vs actual: expected — counts for free (the lanes were just run); actual — a
  5-minute black hole and a killed process, then the counts recovered from arithmetic
  instead (the filtered run's "63 passed; 497 filtered" + the mcp tail = 559/572, which the
  delta +2 against the previous round's 557/570 confirmed).
- Cost: ~5 minutes of wall time, one wasted kill; nothing else material (no state corrupted).
- What could improve: verify.sh could print a final `counts: default N / mcp M` summary line
  at the very end of its output (after all lanes), so the tail always carries the numbers the
  PROGRESS entry needs — no lane re-runs, no arithmetic. One-off for now; no fix applied.

### 2026-12-17 — the xdotool GUI pass: two blind clicks on the dialog's OK missed

- Expected vs actual: the Resize Canvas dialog pass (the pseudo-row round) typed 1000×800 fine, but
  the first OK click at an ESTIMATED coordinate (offset from the field row) landed right of the
  button — the dialog stayed open and the "resize applied" screenshot showed the old size. A second
  attempt with a fresh frame grab found the real button rect; the retry cost ~2 minutes and one
  extra screenshot round.
- How it showed up: only in the post-click screenshot (the row still read 800 × 600) — no tool
  error, the click simply hit dead space.
- What could improve: crop-and-read the dialog's OWN screenshot before every scripted click on a
  dialog's buttons (the same crop-then-act loop the Layers row pass used) instead of deriving
  coordinates from a neighboring widget's rect — dialogs center on the main window, so their rects
  shift with the content height.

### 2026-12-16 — recycled sandbox wiped the toolchain + the GUI lane before the zoom-label round

- Expected: unpack the delivered .zip, run the baseline, start editing within minutes.
- Actual: the recycle kept the files but dropped the environment — no rustup/cargo at all, /tmp/xkbfix gone (SANDBOX.md's GUI recipe needs a re-download), xdotool absent. The rustup + 1.99.1 + wasm32 target + clippy/rustfmt restore took ≈4 m before the first cold `cargo check` (2m17s) could even start; the xkbfix .deb block another ~1 m.
- Cost: ~5-6 minutes of pure environment work before any task code ran, plus the gates lane from zero (verify.sh 104 s cold vs the 27-46 s hot runs of the two previous rounds).
- What could improve: none, one-off — the cold cost is the accepted one (the warm-target store is retired by owner decision 2026-11-17), and the SANDBOX.md recipe worked first-try verbatim.

### 2026-12-15 — the icon-compression round: capturing test counts after the gate pays a full rebuild

- What happened (expected vs actual): after verify.sh finished green, I re-ran `cargo test
  --profile gates` ad-hoc to capture the exact counts for the PROGRESS entry — expected a hot
  ~35 s run like inside the gate; actual: the clippy `--all-targets` stages had re-fingerprinted
  the test targets, so the ad-hoc run paid a full codegen rebuild and was killed twice (5- and
  10-min Bash timeouts, zero output captured).
- How it showed up: two killed commands, the counts unknown until a full hot verify.sh rerun
  (27 s) printed them in its own output.
- What it cost: ~15 min of sandbox minutes + two wasted steps.
- What could improve: recorded in TIMING.md "Reading the numbers" — capture the counts from
  verify.sh's own printout, never re-run cargo test ad-hoc after a gate. Beyond that: none,
  one-off.

### 2026-12-15 — this sandbox's umask 0002 broke deliver.sh's patched-base mode compare

- Expected: `deliver.sh` passes its four compares; actual: "MODE MISMATCH patched-base <-> worktree (content matches, modes do not)" on the first run — the tree was green and mode-clean.
- How it showed up: this session's shell runs umask 0002, so the script's `git archive | tar -xf` extracted the base as 664 while the staged worktree files were 644; git itself ignores the group-write bit, so every git-level mode check stayed green and only the filesystem compare caught it. (A second sandbox fact the same session: the rustup install raced when `sandbox_check.sh --warm` ran detached while the baseline ran in the foreground — the pinned toolchain half-installed and cargo reported "binary not applicable"; a full uninstall/reinstall fixed it. Lesson: serialize the toolchain-touching steps.)
- Cost: ~10 minutes (one failed delivery + the diagnosis loop).
- What could improve: a `umask 022` line inside `deliver.sh` itself (repo tooling — owner's call, not made this round); running deliver.sh under `umask 022` works today. The sandbox_check race is avoidable by waiting for the warm-up before the first foreground cargo command.

### 2026-12-14 — recycled sandbox: the rustup install fights the tool-call timeouts

- What happened: session start on a fresh sandbox (no rustup, no registry). The documented
  one-liner `sh <(curl ...)` is unavailable here (a download piped into a shell is blocked),
  and a plain `curl -o /tmp/rustup.sh && sh /tmp/rustup.sh` run inside ONE tool call died at
  its own 180 s timeout TWICE (the install itself takes ~9 min on this network) — the kill
  left the install half-done and the second attempt restarted from scratch.
- How it showed up: two burned tool calls (~8 min) before switching to the background
  pattern (`nohup ... >/tmp/toolchain.log &` + poll), which ran clean end to end.
- What it cost: ~10 minutes and two timeout kills; nothing material besides.
- Could improve: a one-line note in SANDBOX.md's session-start block — "rustup install:
  run detached in the background and poll, never inline; curl the script to /tmp first"
  would save the next fresh-sandbox session the same two kills.

### 2026-12-10 — the regression test's red-proof unexpectedly PASSED — a size-only paint assert caught egui's topmost highlight, not the strip

- What happened: the new collapsed-strip-background test (the V110 amendment
  round) was expected to FAIL on the builder without the fix; it PASSED.
  Expected "no strip-sized paint at all"; actual: egui's
  `window_highlight_topmost` path (`title_ui`'s `active` branch) fills the
  strip's atoms rect with `widgets.open.weak_bg_fill` THROUGH the suppressed
  `Frame::NONE` header frame — at radius 0 with no stroke — a strip-SIZED
  rect, so the size-only assert (`width >= 40 && height >= 20`) matched the
  highlight and never saw the missing strip background.
- How it showed up: a throwaway rasterizing probe dumping every painted rect
  (fill colors included) found the lone radius-0 166x22 fill; the headless
  assertion was then tightened to the ROUNDED paint (radius >= 4), and the
  red-proof re-run went RED as expected.
- Cost: ~15 min + one rebuild; no delivery damage (tightened before shipping).
- What could improve: prove a NEW regression test RED before trusting it —
  the previous round proved ITS tests red, but the test added the NEXT round
  reused that suite's size-only pattern without its own red-proof until after
  the fix. Pin a paint's SHAPE (rounding), never just its size. The durable
  fact moved to docs/agents/egui-quirks.md (the explicit-title-frame rule +
  the topmost-highlight trap).

### 2026-12-09 — The first icon delivery shipped a WRONG render: cairosvg cannot draw the SVG

- What happened: the owner rejected the delivered icon ("the .ico image does not match the .svg — it must be generated correctly, like when I open it in a browser or Inkscape"). Expected: the frozen `assets/made-without-ai/icon.svg`'s look; actual: the sun's stripe MASK was lost and the whole BRUSH group (reached through a `<use xlink:href>` copy) was missing — cairosvg's spec gaps (masks, gradient inheritance, use) silently dropped parts of the drawing.
- How it showed up: a pixel diff between the old cairosvg PNG and the correct render disagrees on 11 % of the 256 px canvas; visually the brush is simply absent from the committed icon.ico/icon.png. A resvg 0.45 render of the same SVG matches a CHROME screenshot pixel-for-pixel (365/65536 px, anti-aliasing only) — the renderer, not the SVG, was at fault.
- What it cost: the whole icon round re-worked the same day — the generator moved INTO the repo (build.rs + the shared src/icon_ico.rs packer), the renderer swapped to resvg (a build-dependency per the approval flow, F25), the committed icon binaries deleted.
- What could improve: pick spec-complete renderers for derived assets (resvg over cairosvg), and diff every rendered asset against a BROWSER screenshot before shipping — "the SVG parses" is not "the SVG renders".

### 2026-12-09 — the recycled sandbox came up with umask 0002 and deliver.sh's mode-compare failed on every file

- What happened: the first delivery run failed with "MODE MISMATCH patched-base
  <-> worktree (content matches, modes do not)". Cause: this sandbox's shell
  umask is 0002 (the previous session's was 022), so deliver.sh's
  `git archive | tar -xf` extracted the base tree 0664 while the mode-hygiene
  pass had healed the worktree to 0644 — the mode list differed on EVERY
  tracked file.
- How it showed up: exit 1 with no artifact; the diagnosis cost one
  manual reproduction of the compare steps (the git diff itself carried no
  mode hunks, so the worktree side looked innocent).
- Cost: ~5 minutes + one re-run.
- What could improve: run deliver.sh under `(umask 022; ...)` on a recycled
  sandbox; the pitfall is now documented in deliver.sh's MODE HYGIENE comment
  (next to the 2026-12-07 mode-churn fix it extends).

### 2026-12-09 — the batched clarifying-questions UI glitched on the owner's side and auto-answered

- What happened: the session-start batched ask (the icon scope + the winresource
  approval + the 4-newest debts) rendered for the owner as a "Confirm
  Preferences" prompt that ERRORED in the chat and auto-selected answers
  without showing him the questions; he reported it ("У тебя почему-то
  случилась ошибка в чате... оно само за меня решило ответить") and re-stated
  his real decisions in the remarks field.
- How it showed up: the tool result carried selections he says he did not
  make; only his free-text remarks are trustworthy for the round's decisions.
- Cost: one round-trip; the answers were recoverable from the remarks (no
  rework).
- What could improve: for decision-heavy asks (dependency approvals, debts),
  prefer a short plain-chat question list over the structured batcher, or
  re-echo the received answers back for a one-word confirm when the batcher
  misbehaves.

### tar in this sandbox restores git-archive files as 664 under umask 002 — deliver.sh failed on a mode mismatch that was pure environment — 2026-12-08

- Expected vs actual: `git archive origin/master | tar -xf` must reproduce the
  tree's own modes (644/755); in this sandbox (GNU tar 1.35, umask 0002) the
  patched-base extraction came up **664 on every file** — group-write ADDED
  over the stored 644, a bit umask can only remove, so the tar here is not
  restoring the stored modes the way the previous sessions' sandboxes did.
- How it showed up: the delivery byte-compares — content MATCH, then
  `MODE MISMATCH patched-base <-> worktree` on the FIRST deliver.sh run of the
  round; the worktree itself was clean 644/755 (the clone was mode-clean, git
  status empty) and the patch carried zero mode lines.
- What it cost: one failed delivery run + one diagnose round (re-archive +
  mode diff vs the worktree pinned every file at 664), ~10 minutes, no
  rebuilds.
- Fix used: ran deliver.sh under `umask 022` — the extraction then restores
  the exact 644/755 and all compares MATCH. No repo file was touched for
  this; deliver.sh itself is correct on a normal host (and the zip/patch
  artifacts were right even on the failed run — the guards did their job).
- Could improve: sandbox template, not the repo — either ship umask 022 in
  the agent image or pin `umask 022` in the session bootstrap before any
  git-archive/tar staging. The 2026-12-07 mode-churn incident (the +x clone)
  and this one are both "the sandbox's default modes are untrustworthy" —
  one environment rule would close the whole class.

### 2026-12-04 — Round 1's mandatory reads arrived truncated, and the reply's debt ask carried an ungrounded item

- What happened: the Read tool cut every long file of the round (AGENTS.md at line
  42 of 182; both DEBTS files mid-table), and the round-1 chat reply went out before
  the loss was noticed. Expected: the rulebook and the live debt lists read in FULL
  before anything is quoted from them.
- How it showed up: the round-1 reply's "4 newest" ask named V85 with details never
  actually read from DEBTS-verification.md — the item sat below the truncation cut
  (the content happened to match the file, but only by luck). The rules cited in that
  round came from the first 42 lines plus file conventions.
- Cost: one chunked re-read of AGENTS.md plus sed dumps of the DEBTS files (the giant
  table rows overflow the Read tool too) — a few minutes; no repo damage.
- Improvement: a "…[truncated]" marker on a MANDATORY read is a stop signal — finish
  the read in chunks (or fall back to sed for giant-line files) before quoting rules
  or surfacing debt items.

### 2026-12-02 — the phantom-dot round: a pipeline test asserted the end state and missed the mid-pipeline reset its own comment described

- What happened: the third pass's fix (the web tap's duplicate press
  dedupe) folded `press_duplicate` into `draw_canvas`'s `panning` flag —
  whose freehand branch RESETS an in-flight stroke. Every tap's
  touchstart pass therefore killed the stroke the real pointerdown pass
  had started one pass earlier: pencil/brush on the phone drew only the
  press dot (the owner's "phantom dot and circle"), the line never
  followed, no node ever committed; a later shape tool's node baked the
  phantom pixels in, and undo+redo wiped them.
- How it showed up: the round's own staggered-pipeline test even carries
  the comment "the emulated press is a duplicate — no double dot, the
  stroke just continues" — while the code reset it two lines below, and
  the test asserted only the END state (after the takeover reverts
  everything anyway), so the mid-pipeline contradiction passed green.
  Expected vs actual: "the stroke just continues" vs "the stroke is
  reset on that very pass".
- Cost: a fourth owner round-trip on the same bug family (his fourth
  phone report), plus a sandbox rebuild (~10 min of toolchain + gate
  time on a recycled sandbox). The fix itself was small (split `panning`
  from `dispatch_suppressed` in draw_canvas).
- What could improve: when a pass-shape quirk fix is pinned by a
  pipeline test, assert the INTERMEDIATE state the fix claims (here:
  `is_stroking` right after the duplicate-press pass), not only the
  final revert; a claimed behavior in a test comment deserves its own
  assert. Done this round — the two-finger test now asserts the stroke
  survives the duplicate pass, and two new full-draw tests pin the
  pencil and brush paths end to end (RED was proven on the pre-fix
  code before going green).

### 2026-11-26 — A bare `cargo test --features mcp` outside verify.sh hung 10 min in the recycled sandbox

- What happened: after the tests-green checkpoint I ran `cargo test --profile gates --features mcp` as a BARE command (to compare the mcp suite count against the previous round's 392) and the tool call hit its 10-minute cap — killed. Expected: the suite runs green in ~10 s (the previous round's log); actual: a silent hang.
- How it showed up: exactly SANDBOX.md's trap 10 / the verify.sh header's own warning — in a recycled sandbox the session stdin is an open pipe, every mcp test binary spawns the MCP stdin reader on it, and EOF never comes; verify.sh avoids it with `exec </dev/null` at the top, which my bare command bypassed. The trap is documented; I ran into it anyway by muscle memory ("run the tests") instead of going through verify.sh.
- Cost: one 10-minute tool call, killed and re-issued; the gates-lane target stayed warm (the hang was in the test binary, not the compile).
- What could improve: none, one-off — the rule was already written down and verify.sh is the sanctioned path; the only lesson is to never run the mcp suite bare, which the docs already say.
