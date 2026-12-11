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
| 2026-12-11 | the `--warm` gates-lane warm-up on a fresh sandbox (clippy + `cargo test --no-run`, the gates lane's deps from zero; rustup 1.99.1 installed first) | **1m 41s** | the warm-up log's own print (`/tmp/russet_warm_build.log`) ≈ |
| 2026-12-10 | `trunk build --release` (the favicon round: the wasm release lane from zero on a fresh clone + trunk's first-use wasm-bindgen 0.2.130 / wasm-opt downloads) | **3m 11s** | `time`d |
| 2026-12-10 | `cargo install trunk --locked --version 0.22.1` (fresh sandbox; the pinned toolchain already in place — the crate compiles from source) | **14m 04s** | trunk's own `Finished release profile ... in 14m 04s` print |
| 2026-12-10 | `cargo check --target wasm32-unknown-unknown` (the favicon round: fresh clone, the wasm lane's deps from zero) | **1m 23s** | `time`d |
| 2026-12-10 | this round's cold `cargo test --profile gates the_web_page_links…` (the gates lane's deps compiled from zero on the fresh clone; the new favicon-wiring test's first run) | **4m 44s** | `time`d |
| 2026-12-10 | this round's cold `cargo check` (fresh clone, the native dev lane's deps from zero) | **3m 07s** | `time`d |

## Hot
| 2026-12-11 | this round's full gate (rules + fmt + clippy default/mcp/fill-bench + cargo test default/mcp; 485 default / 498 mcp, +18 layers-window tests, 1 ignored) — the gates lane warmed by the `--warm` warm-up | verify.sh **36 s** | verify.sh print |
| 2026-12-11 | `cargo check --target wasm32-unknown-unknown` (the shared layers-window change; the wasm32 target installed first) | **42 s** | cargo print |
| 2026-12-10 | this round's full gate (rules + fmt + clippy default/mcp/fill-bench + cargo test default/mcp; 467 default / 480 mcp, +1 favicon-wiring test, 1 ignored) — the gates lane warmed by the round's own test run | verify.sh **97 s** | verify.sh print |
| 2026-12-10 | this round's full gate (rules + fmt + clippy default/mcp/fill-bench + cargo test default/mcp; 466 default / 479 mcp, +1 strip-background test, 1 ignored) — the gates lane recompiled the crate per stage | verify.sh **40 s**; a warm re-run **19 s** | verify.sh print |
| 2026-12-10 | this round's full gate after the warm-up (rules + fmt + clippy default/mcp/fill-bench + cargo test default/mcp; 465 default / 478 mcp, +4 collapse-frame tests, 1 ignored) | verify.sh **30 s** | verify.sh print |
| 2026-12-10 | `cargo build --features mcp` (the dev lane, for the Xvfb visual-driver run) | **1m39s** | build print |
| 2026-12-10 | `cargo check --target wasm32-unknown-unknown` (the shared windows.rs change) | **41 s** | cargo print |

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
