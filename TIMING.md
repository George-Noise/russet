# TIMING — durations of the heavy agent commands in the agent sandbox

> **Why this file exists** (owner request 2026-11-17): the agent waits on long
> commands in bounded `sleep` chunks (AGENTS.md "Long-running and background
> commands"); sleeps much shorter than the real duration waste a step per poll,
> sleeps much longer stall the task. This log gives the agent the LAST MEASURED
> duration to pick the sleep chunk from. **Keep 5 newest rows per table** (drop
> the oldest at the next compaction, like PROGRESS.md).
>
> **Cold** = the command had no usable `target/` for its lane (fresh clone,
> recycled sandbox without `target/`, first run of a new profile/target triple)
> or the toolchain itself had to be fetched. **Hot** = `target/` carried over.
> `target/` normally persists with the project directory. The warm-target store
> (a hosted `russet-target.zip`) was RETIRED by the owner 2026-11-17 ("drop the
> warm-target idea for now — dev builds fast enough for tests"); the cold
> numbers below are the accepted cost of a fresh sandbox.
>
> Rule: **every** heavy command (> ~1 min) gets a row in the same edit that ran
> it, with HOW it was measured (`time`d exactly vs observed from a background
> log ≈). One command per row; never merge rows.

## Cold
| 2026-12-07 | the mode-churn fix round on a recycled sandbox: the delivery artifacts had carried 175 pure-mode hunks (the clone came up +x everywhere) and the owner's git reported every file modified with unchanged content; deliver.sh gained the mode normalization + three guards; the sandbox recycle ALSO reset the worktree mid-round — the V103 edits replayed from the session history, the toolchain reinstalled in-session, the full gate (cold lane) | verify.sh ≈4 min (cold gates lane after the recycle) | observed from the gate output ≈ |
| 2026-12-07 | the stubby-dash round: cap half-disks + the stubby pin; the full gate | verify.sh **43 s** | observed from the gate output ≈ |
| 2026-12-07 | the Bezier speed round: the fold + extension-bisector silhouette, the fill-cost probes (1-rect bbox base 4.6 ms, ~50 us per subpath), the reversed-chord fix; the full gate | verify.sh **42 s** | observed from the gate output ≈ |
| 2026-12-07 | the one-cap speed round on a recycled sandbox: rustup + the pinned 1.99.1 toolchain in-session (sandbox_check --warm), the sprite diagnostics and the winding-combination probe, the full gate | verify.sh **41 s** | observed from the gate output ≈ |
| 2026-12-06 | the caps round two on a recycled sandbox: rustup + the pinned toolchain in-session, the V98 patch re-applied on dce4a20, the sprite diagnostics, the full gate and the wasm check | verify.sh **42 s** | observed from the gate output ≈ |
| 2026-12-06 | the caps-wedge round on a recycled sandbox: rustup + the pinned toolchain in-session, deps fetched, plus the sprite diagnostics and the wasm check | verify.sh after the warm-up **37 s** | observed from the gate output ≈ |
| 2026-12-06 | the line-icon round on a recycled sandbox: rustup + the pinned toolchain + the warm-up in-session, plus the wasm check | verify.sh after the warm-up **35 s** | observed from the gate output ≈ |
| 2026-12-06 | the small-shape hole round on a recycled sandbox: rustup + the pinned toolchain + the gates warm-up in-session, and the wasm check (the fix touches web-facing code) | verify.sh after the warm-up **40 s** | observed from the gate output ≈ |
| 2026-12-06 | the ellipse-preview-fix round on a recycled sandbox: rustup + the pinned toolchain in-session, the detached gates warm-up, and the wasm target download + `cargo check --target wasm32-unknown-unknown` (the fix touches web-facing code) | verify.sh after the warm-up **33 s**; the wasm check ≈45 s (cold target) | observed from the gate/log output ≈ |
| 2026-12-06 | this round's recycled sandbox: rustup + the pinned 1.99.1 toolchain installed in-session, then the detached gates warm-up: `cargo clippy` + `cargo test --no-run` on the cold gates lane (whole dep graph) | **≈3m10s** | observed from the warm-up log's start/finish timestamps (07:32:18 → 07:35:28) |
| 2026-12-06 | the wasm target downloaded in-session + `cargo check --target wasm32-unknown-unknown` (the line rework touches web-facing code — the check ran once, cold wasm target) | **≈45s** | observed from the background task log ≈ |
| 2026-12-05 | this round's fresh clone: rustup + the pinned 1.99.1 toolchain installed in-session (the first install left a broken cargo component — `rustup component add` repaired it), then the detached gates warm-up: `cargo clippy` + `cargo test --no-run` on the cold gates lane (whole dep graph) | **≈3m15s** | observed from the warm-up log's start/finish timestamps (20:30:28 → 20:33:43) |
| 2026-12-03 | this round's fresh clone: `cargo check` (native dev, whole dep graph — the dev lane had no target/; the gates lane warmed in the background separately) | **1m20s** | `time`d |
| 2026-12-03 | the seventh-pass round's recycled sandbox: rustup + the pinned 1.99.1 toolchain + the wasm target installed in-session, `cargo check` (native dev, whole dep graph) | **1m22s** | `time`d |
| 2026-12-02 | the fill-icon round's recycled sandbox: rustup + the pinned 1.99.1 toolchain installed in-session, `cargo check` (native dev, whole dep graph) | **1m34s** | `time`d |
| 2026-12-02 | the round's first `cargo test --profile gates -- --ignored icons_dump` (the COLD gates-lane test build + the dump run) | **2m01s** | `time`d |
| 2026-12-02 | the phantom-dot round's recycled sandbox: rustup + the pinned 1.99.1 toolchain + the wasm target reinstalled in-session (the first trunk install attempt was killed by a 10-min tool-call cap and the retry MUST pass the toolchain explicitly — `cargo +1.99.1 install trunk` — a background shell has no default toolchain), `cargo check` (native dev, whole dep graph) 1m 23s | **1m23s** | cargo's print |

## Hot
| 2026-12-03 | `cargo build` (native dev lane, incremental after the round's checks — the GUI probe's binary) | **1m37s** | `time`d |
| 2026-12-03 | `bash scripts/verify.sh` (this round's full gate — the warm-up-heated gates lane: rules + fmt + clippy ×3 lanes + `cargo test` ×2; 424 tests, the biggest test lane 9.6 s) | **34 s** | verify.sh print |
| 2026-12-03 | `bash scripts/verify.sh` (the seventh-pass round's full gate — the gates lane pre-heated by the round's icon-test builds: rules + fmt + clippy ×3 lanes + `cargo test` ×2; 423 tests, the biggest test lane 9.7 s) | **92 s** | verify.sh print |
| 2026-12-02 | `bash scripts/verify.sh` (the fill-icon round's full gate — the gates lane pre-heated by the round's icons_dump builds: rules + fmt + clippy ×3 lanes + `cargo test` ×2; 420 tests, the biggest test lane 9.8 s) | **92 s** | verify.sh print |
| 2026-12-02 | `bash scripts/verify.sh` (the select-split round's full gate — the warm-up-heated gates lane: rules + fmt + clippy ×3 lanes + `cargo test` ×2; 420 tests, the biggest test lane 9.6 s) | **27 s** | verify.sh per-stage print |

## Reading the numbers

- The done-gate (`verify.sh`) after an ACTUAL code change recompiles the
  `russet` crate itself per stage (clippy, test, mcp-clippy, mcp-test — deps
  stay cached): a small change (a couple of files) costs ~20 s total; bigger
  change sets cost proportionally more (the magnet round: clippy 59 s, tests
  ≈ 3–4 min). ~10 s means cargo saw nothing new.
- A COLD session (fresh sandbox, no `target/`) costs ~15–20 min of dep
  compilation before the first useful command; the store that used to skip it
  is retired (owner decision 2026-11-17) — a warm `target/` carried over from
  the previous session gives the hot numbers above. Since owner decision
  2026-11-18 the dev profile is FULLY unoptimized, so the dep-compile share
  shrank (first measured point: cold `cargo check` 1m31s vs 3m51s optimized,
  same morning — see the cold rows).
- Sleep chunk guidance: start with ~1/3 of the last measured duration, then
  poll in ~60–120 s chunks. Never poll more often than needed (every poll is a
  step).

## 2026-11-23 — the wand/fill/Esc round (fresh sandbox: cold toolchain + cold target)

| Command | Duration | Note |
|---|---|---|
| `cargo build` (cold target/, 9th tool + wand icons) | 1 m 41 s | the first full build after the clone |
| `cargo test --profile gates` | 6.5 s | 346 tests |
| `verify.sh` (clippy + tests + mcp + wasm + driver) | 20 s | ALL GATES GREEN |
| `gui_wand_fill_check.sh` (3 runs: calibration + fixes) | ~45 s each | the wand/fill/Esc probe |

Sandbox notes: the toolchain re-installed (rustup 1.99.1), `/tmp/xkbfix` rebuilt,
`/tmp/xdotool` rebuilt — needs THREE lib debs now (libxtst6 + libxi6 joined libxdo3,
SANDBOX.md trap 13: with only libxdo3 every xdotool call dies on libXtst and the
probe's pointer never moves).

## 2026-11-23 — the tolerance-slider round (second recycle in one day: toolchain + /tmp rebuilt, tree restored from the delivery zip)

| Command | Duration | Note |
|---|---|---|
| `cargo build` (cold target/) | 1 m 39 s | the slider round's first full build |
| `verify.sh` | 82 s first / 15 s warm | ALL GATES GREEN (351 default / 364 mcp) |
| `gui_wand_fill_check.sh` | ~45 s ×2 | the calibration run + the 100 % pour-over assert |

## 2026-11-23 — the fill-confinement round (fourth recycle: full restore + rebuild)

| Command | Duration | Note |
|---|---|---|
| `cargo build` (cold target/) | 1 m 59 s | after the restore |
| `verify.sh` | (see the round log) | the full gate before the delivery |
| `gui_cut_fill_check.sh` | ~65 s | the extended probe: the outside-click step added, PASS |

## 2026-11-23 — the fill-bench round (fifth recycle: full restore + rebuild)

| Command | Duration | Note |
|---|---|---|
| restore + rustup + warm-up | ~6 min | background |
| `cargo build --release --features fill-bench` | 5 m 45 s | cold release |
| the dev bench suite | 21 s | 10 cases, the log in benchmarks/ |
| the release bench suite | 2.9 s | the gap measurement |
| `verify.sh` | (the round log) | the new fill-bench clippy stage |

## 2026-11-23 — the span-rewrite round (sixth recycle: full restore + rebuild)

| Command | Duration | Note |
|---|---|---|
| restore + rustup + warm-up | ~7 min | background |
| `cargo build --release --features fill-bench` | 5 m 47 s | cold release |
| the dev bench after the rewrite | 4.3 s | was 21 s pre-rewrite |
| the release bench after the rewrite | ~1 s | was 2.9 s |
| `verify.sh` | 18 s | 359 tests green |
