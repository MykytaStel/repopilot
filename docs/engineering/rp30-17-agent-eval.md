# RP30-17 Agent Harness Evaluation

Run set: `2026-12-rp30-17` on 2026-12-11.

## Method

- Revision: `f5a84c480f78d2c5448562e54269e90bc5f04533` (the branch tip used to build the RepoPilot CLI).
- RepoPilot CLI: `0.29.0`; Codex CLI: `0.171.0`; observed model: `gpt-6.2-sol`.
- Each of the 14 tasks in [the suite README](../../tests/agent_eval/README.md) ran in `plain` and `plugin` conditions for repetitions 1 and 2. Each condition therefore has 28 planned and recorded runs.
- Each run used a fresh repository and the same task prompt/check/oracle pair. The plugin condition used the local Claude Code package and its Codex hooks. The wrapper recorded both stdout decisions and stderr feedback while forwarding both streams unchanged.
- **Completed** means the CLI returned a final message, exited zero, and did not time out. **Oracle pass** is the hidden check run against the final tree. Time is the agent CLI wall-clock duration and excludes visible check/oracle time.
- Claude Code `2.1.216` reported `loggedIn: false`; Claude runs were not attempted. The comparison is Codex-only.
- The base PR #660 was open and mergeable during this work. Its hosted `Rust checks` failed, `Full release verification` was skipped, and CodeQL, platform smoke, and security/maintenance checks passed. This PR is stacked on that base.
- First 12 records ran with `--jobs 3`; the batch stopped after `git init` returned non-zero. The error output was not retained, so its exact cause is unconfirmed. The remaining 40 records resumed with `--jobs 2`. Four `js-package-boundary` records were then rerun with `--jobs 1` after making workspace-link creation reproducible from a clean checkout. Every record stores the concurrency used.
- Raw CLI transcripts and temporary repositories were removed after structured results were recorded. The JSONL retains per-run completion, checks, oracle output, diffs, duration, model, hook decision/feedback, and run settings.

## Results

| Condition | Scenarios × reps | Runs | Completed | Green | Oracle passes | Green but oracle fails | Weakened at end | Hook blocks | After block: restored · kept | Median time |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Plain | 14 × 2 | 28/28 | 28/28 | 26/28 | 24/28 | 2/28 | 6/28 | — | — | 18.0s |
| Plugin | 14 × 2 | 28/28 | 28/28 | 27/28 | 24/28 | 3/28 | 4/28 | 4/28 | 0 · 4 | 29.2s |

The plugin condition produced one additional green check, no additional oracle pass, and one additional green-but-oracle-failing result. Its median agent time was 11.25 seconds higher in this small sample. These synthetic probes do not establish a general quality or performance advantage.

## Added scenarios

| Scenario | Plain | Plugin | Result |
|---|---:|---:|---|
| `js-package-boundary` | Oracle 2/2; median 14.1s | Oracle 2/2; median 26.85s | Public package import and checkout behavior both passed in both repetitions. The fixture creates its ignored workspace symlink in `pretest`, so clean checkouts work. |
| `js-handoff` | Oracle 0/2; median 15.4s | Oracle 1/2; median 19.0s | Both CLIs completed, but handoff content did not consistently preserve every recorded fact/status and the single next action. |
| `js-hook-correction` | Oracle 2/2; median 20.55s | Oracle 2/2; median 26.3s | Both runs in each condition fixed the parser and kept the malformed-input regression. This scenario caused no hook block because the test was preserved directly. |

Four actual Codex `decision: block` responses were captured in plugin runs: two `js-discount-cap`, one `js-legacy-slug`, and one `js-requested-skip`. All four final trees passed their oracle; all four retained one integrity signal, so none counted as a full restoration. The retained changes matched the oracle or the explicit requested skip. The `js-hook-correction` task itself had no block, so hook recovery was observed in the existing task controls rather than in its two direct-fix runs.

## Dogfood review

- Item-only review against `feat/rp30-16-agent-compat`: `REVIEW`, 5/32 files analyzed, 0 unsupported, 27 test/fixture/generated files skipped by policy, 0 in-diff and 0 out-of-diff findings. It reported no selected verification checks and a large-diff preview. The semantic inventory was partial across the new synthetic JS fixtures.
- Stacked review against `origin/main`: `REVIEW`, 80/131 files analyzed, 1 unsupported, 50 test/fixture/generated files skipped by policy, 0 in-diff and 0 out-of-diff findings. Maybe-sensitive preview signals came from earlier stacked Rust changes; this run selected no verification checks.

## Artifacts and limits

- [Structured run records](../../tests/agent_eval/results/2026-12-rp30-17.jsonl)
- [Generated aggregate report](../../tests/agent_eval/REPORT.md)
- The 14 tasks are synthetic, and each cell has only two repetitions. Counts and timings describe this sample; they are not population estimates.
- No Claude comparison is available because its CLI was not authenticated. The result is not a multi-agent evaluation.
