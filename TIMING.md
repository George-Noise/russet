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
| 2026-12-28 | the merge/archive round's `cargo build --features mcp` for the GUI probe (the dev lane's FULL codegen, cold — the session-start warm-up built only the gates lane) | **2m 06s** | the cargo print |
| 2026-12-28 | this round's detached gates-lane warm-up at session start (clippy + `cargo test --no-run`; fresh sandbox — rustup + the pinned 1.99.1 installed first, target/ absent; the `test --no-run` half alone printed 2m 18s) | **≈6 min** | observed from the warm-up log timestamps ≈ |
| 2026-12-28 | the V80 bench's cold release build + run (`cargo run --release --features fill-bench` under the two env gates; fresh sandbox — rustup + the pinned 1.99.1 installed first, target/ absent; the bench itself ran 0.2 s) | **≈14 min** | observed from the background-log timestamps ≈ |
| 2026-12-23 | this round's `cargo build --features mcp` for the checker GUI probe (the dev lane's FULL codegen, cold — the cargo check below warmed metadata only) | **1m 35s** | the cargo print |
| 2026-12-23 | this round's first `cargo check` after the edits (fresh clone — the dev lane had nothing compiled: the dependency graph + the crate codegen-free; the session's detached warm-up built only the gates lane) | **1m 24s** | the cargo print |
| 2026-12-23 | this round's detached gates-lane warm-up at session start (clippy + `cargo test --no-run`; fresh clone, no target/, the pinned 1.99.1 installed just before) | **≈7 min** | observed from the warm-up log timestamps ≈ |

## Hot
| 2026-12-28 | this round's full gate (merge-down + archive), green FIRST pass (rules + fmt + clippy default/mcp/fill-bench + cargo test 675 default / 675 mcp, +14 tests net, 1 ignored) — the gates lane warmed by the session-start detached warm-up; the wasm32 check NOT run (no web-facing code — the §Commands economy rule) | verify.sh **88 s** | verify.sh print |
| 2026-12-23 | this round's full gate (the unsafe-ban rework + clipboard-win probe), green pass (rules INCL. the new unsafe grep + fmt + clippy default/mcp/fill-bench + cargo test 645 default / 658 mcp, −4 net, 1 ignored) — hot; the windows-msvc `cargo check` ran hot at 0.2 s and the wasm32 one at 0.8 s (sub-minute, no rows) | verify.sh **82 s** | verify.sh print |
| 2026-12-23 | the Explorer-file-copy round's full gate, green pass (rules + fmt + clippy default/mcp/fill-bench + cargo test 649 default / 662 mcp, +8 tests net, 1 ignored) — the gates lane warmed by the session-start detached warm-up; the wasm32 `cargo check` ran hot at 0.5 s (sub-minute, no row) | verify.sh **68 s** | verify.sh print |
| 2026-12-23 | this round's full gate, green pass (rules + fmt + clippy default/mcp/fill-bench + cargo test 641 default / 654 mcp, +22 tests net, 1 ignored) — the gates lane warmed by the session-start detached warm-up; the wasm32 `cargo check` ran cold at 41 s (sub-minute, no row) | verify.sh **70 s** | verify.sh print |
| 2026-12-23 | this round's full gate, green FIRST pass (rules + fmt + clippy default/mcp/fill-bench + cargo test 619 default / 632 mcp, +1 test net, 1 ignored) — the gates lane warmed by the session-start detached warm-up | verify.sh **73 s** | verify.sh print |
| 2026-12-23 | the resize-dialog round's full gate, green FIRST pass (rules + fmt + clippy default/mcp/fill-bench + cargo test 618 default / 631 mcp, +4 tests net, 1 ignored) — the gates lane warmed by the session-start detached warm-up | verify.sh **68 s** | verify.sh print |

## Reading the numbers

- The done-gate (`verify.sh`) after an ACTUAL code change recompiles the
  `russet` crate itself per stage (clippy, test, mcp-clippy, mcp-test — deps
  stay cached): a small change (a couple of files) costs ~20 s total; bigger
  change sets cost proportionally more (the magnet round: clippy 59 s, tests
  ≈ 3–4 min). ~10 s means cargo saw nothing new.
- Capture the test counts from verify.sh's own output — do NOT re-run
  `cargo test` ad-hoc after the gate: the clippy `--all-targets` stages
  re-fingerprint the test targets, so an extra run pays a full codegen
  rebuild (measured 2026-12-15: two count-capture attempts killed at 5 and
  10 min; their cache made the NEXT gate run 27 s hot).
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
