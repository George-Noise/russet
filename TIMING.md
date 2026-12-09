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
| 2026-12-09 | the icon round's third pass on a recycled sandbox: rustup + the pinned 1.99.1 installed in-session (the components ride rust-toolchain.toml), the gates lane's target cache reused as-is | **≈35 s** | observed from the installer's file timestamps ≈ |
| 2026-12-09 | the third pass's full gate (rules + fmt + clippy default/mcp/fill-bench + cargo test default/mcp; 461 default / 474 mcp, 1 ignored) — the code byte-identical to the second round, everything warm | verify.sh **19 s** | verify.sh print |
| 2026-12-09 | the Windows-icon round's full gate after the warm-up (rules + fmt + clippy default/mcp/fill-bench + cargo test default/mcp; 460 default / 473 mcp, +2 asset tests) | verify.sh **42 s** | verify.sh print |
| 2026-12-09 | the round's first cold `cargo check` — the target-gated build-dep attempt: the lock resolved (winresource + a toml stack) but build.rs failed (`winresource` unresolved on a non-Windows target — the dependency was not compiled for the host); fixed by the plain `[build-dependencies]` move | **83 s** | `time`d |
| 2026-12-09 | this round (the Windows app icon) on a recycled sandbox: rustup + the pinned 1.99.1 + the wasm target installed in-session, then the detached gates warm-up (clippy + cargo test --no-run) | **≈3m** (started ≈11:39, finished 11:41:58) | observed from the warm-up log's finish stamp + the command start ≈ |
| 2026-12-08 | this round (the debt bookkeeping + the scenario-suite park) on a recycled sandbox: rustup + the pinned 1.99.1 toolchain installed in-session, then the detached gates warm-up (clippy + cargo test --no-run, the cold lane) | **≈3m** (started 13:06:15, finished 13:09:23) | observed from the warm-up log's start/finish stamps ≈ |
| 2026-12-08 | the same round's full gate after the warm-up (rules + fmt + clippy default/mcp/fill-bench + cargo test default/mcp; the suite park removed 8 tests from both lanes) | verify.sh **28 s** | verify.sh print |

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
