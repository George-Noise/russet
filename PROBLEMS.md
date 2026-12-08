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
