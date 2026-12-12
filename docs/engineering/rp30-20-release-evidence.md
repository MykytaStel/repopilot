# RP30-20 — v0.30 release evidence

Evidence date: 2026-12-11. This is a pre-release evaluation record, not a
published v0.30 release or a claim of production precision/recall.

## Frozen ChangeProof comparison

The comparison uses the same committed `changeproof-benchmark-v1` manifest,
fixtures, runner, and host for both binaries. Baseline `origin/main` is
`9a79b5fd2ccd474823d43e0ce1cbc2d5d832137c`, the merge base for the RP30 stack.
Candidate `c91285e2e6e045e7d6b4befb3834ce4cd9cd86a8` is the RP30-19 stack tip.
Both binaries report RepoPilot `0.29.0` and report schema `0.27`; their SHA-256
fingerprints are retained in the artifacts. The manifest SHA-256 is
`be74dd103b42cf7c5d6f468e47b44752447c5daac08e8e990134cd2f8f6289d4`.

Host: macOS ARM64, stable Rust/Cargo 1.94.0. Three paired schedules alternated
binary order by case; the initial scanner was baseline, candidate, baseline.
Each schedule completed 30 cases × 3 runs per scanner (one cold and two warm).
Across all schedules, each scanner completed 270 reviews; all 30 cases were
deterministic in every schedule and every run had an RSS sample.

| Frozen signal family | Baseline | Candidate | Misses after |
|---|---:|---:|---:|
| `boundary.access-control` | 2/2 | 2/2 | 0 |
| `taint.exec` | 5/5 | 5/5 | 0 |
| `taint.sql` | 7/7 | 7/7 | 0 |
| `behavioral.network-call-added` | 1/1 | 1/1 | 0 |
| **All expected positive signals** | **15/15** | **15/15** | **0** |

The table shows the same results in each of the three schedules. The 30 cases
contain 15 frozen unsafe examples and 15 safe controls; neither binary emitted
a signal on a safe case (0/15 safe cases with alerts). In every schedule both
binaries matched all 30 expected decisions, all canonical ChangeProof
projections were identical (30/30), and comparisons reported zero regressions
or improvements. Contracts measured 16/16, coverage 8/8, and reasons 1/1;
claims, capabilities, and obligations are unavailable for all 30 cases. The
benchmark emits no composite score. These controlled fixture counts are not
production accuracy estimates and the signal families below do not cover the
new RP30 semantic or workflow signals.

| Resource metric (median across three schedules of per-case medians) | Baseline | Candidate | Change |
|---|---:|---:|---:|
| Cold wall time | 96.653 ms | 103.236 ms | +6.81% |
| Warm wall time | 94.441 ms | 101.090 ms | +7.04% |
| Cold RSS (per-case peak) | 12,000 KiB | 12,400 KiB | +3.33% |
| Warm RSS (per-case peak) | 11,760 KiB | 12,176 KiB | +3.54% |

All timing values are descriptive single-host measurements, not a speed claim.
The separate ChangeProof budget gate has a 10% ceiling for aggregate cold/warm
wall time and peak RSS. Two of three schedules passed; the first failed only
the cold-wall limit at +10.13% (0.13 percentage points over), while schedules
two and three measured +6.38% and +6.19%. Their warm-wall deltas were +3.89%,
+6.28%, and +6.60%; all RSS deltas stayed below 5%. Each schedule's canonical
proof comparison had zero regressions. This gate is not consistently passing;
repeat under controlled load before making a release performance claim.

Full baseline, candidate, timing, comparison, and gate artifacts are stored in
[`artifacts/rp30-20-changeproof/`](artifacts/rp30-20-changeproof/); the digest
inventory is [`SHA256SUMS`](artifacts/rp30-20-changeproof/SHA256SUMS). The two
additional schedules and their results are under `repeat-02/` and `repeat-03/`.
Their SHA-256 digests are:

| Artifact | SHA-256 |
|---|---|
| `baseline.json` | `39770dba2d19a4af9b82520026bbaa0ffabd30360ce741a81e190f3c3e91ad08` |
| `candidate.json` | `52dd80c3f9a3675addebe6199d6de8e7b00a6061d6f54e70d859a5d601a5ebec` |
| `comparison.json` | `42a3343aecf807f6454141a47300bec31c8234311897cfb987a8658e422d56dd` |
| `timings.json` | `2b34da146e9a3fa29e6a2529a29945aab4eb0011ef3d827595853686c5d080f4` |

## Real-repository zoo

The 11 repositories were cloned at their manifest pins. Read-only
`python3 scripts/zoo.py scan --release-gate` passed for both the baseline and
candidate binaries: snapshots matched and every default finding had a reviewed
expectation; strict anchors remained intact. Both produced the same 24
default-visible findings across the pinned repositories.

| Family | Findings | Actionable | Valid but accepted | False-positive labels |
|---|---:|---:|---:|---:|
| Architecture | 10 | 4 | 6 | 0 |
| Language/runtime | 7 | 4 | 3 | 0 |
| Security | 7 | 0 | 7 | 0 |
| **Total** | **24** | **8** | **16** | **0** |

All 24 default findings are labeled. The reviewed-validity proxy is 24/24 and
actionability is 8/24 (33%). This is the zoo's curated expectation scorecard,
not measured statistical precision. The separately selected strict sample has
32 findings across 10 rules and 6 repositories:

| Family | Sampled findings | Valid labels | Actionable | Valid but accepted | False-positive labels |
|---|---:|---:|---:|---:|---:|
| Architecture | 15 | 15 | 1 | 14 | 0 |
| Code quality | 9 | 9 | 4 | 5 | 0 |
| Framework | 1 | 1 | 0 | 1 | 0 |
| Language | 5 | 5 | 0 | 5 | 0 |
| Security | 2 | 2 | 0 | 2 | 0 |
| **Total** | **32** | **32** | **5** | **27** | **0** |

All ten strict-sample rule rows remain labeled `insufficient evidence` because
each rule has fewer than ten observations; their 95% Wilson intervals are
broad. The 36 hand-picked strict recall anchors are excluded from this sample.
Neither layer is production precision. The whole-repository scan also does not
exercise diff-only semantic review signals.

The frozen controlled set above is the available safe/unsafe pair corpus. The
separate real-history corpus contains six immutable PRs, but all six still have
`label_state = "pending"`; they are excluded from accuracy denominators until
independent labels and any required adjudication exist. Do not describe this
release evidence as a held-out real-history accuracy estimate.

## Evidence from completed RP30 slices

| Slice | Measured evidence | Scope limit |
|---|---|---|
| RP30-10 symbol impact ([PR #654](https://github.com/MykytaStel/repopilot/pull/654)) | 17 semantic-index tests and 4 review-impact tests passed; rename/alias, callers/tests, ambiguity and unresolved paths are covered. | Informational JS/TS pilot, capped at 64 modules / 8 MiB; no corpus-level precision denominator. |
| RP30-11 semantic test contracts | Rust, Python, and Go unreachable-assertion probes: count-only 0/1 each, bounded pilot 1/1 each. `ih-083` trivialized assertion 1/1; five targeted safe controls emitted no new semantic signal. | Selected syntax and safe controls only; variable-condition propagation and unsupported CFG constructs abstain. [Details](rp30-11-semantic-test-contracts.md) |
| RP30-12 CI/dependencies | One inconsistent-lock positive, two dependency safe controls, one removed-check positive, and one coordinated workflow rewrite control; cosmetic/coordinated npm install controls passed on Node 26.13.1 / npm 11.20.0. | Selected manifest/workflow patterns only. [Details](rp30-12-ci-dependencies.md) |
| RP30-13/16 plugin and client compatibility | Claude Code 2.1.216 isolated install/update/discovery passed. Codex CLI 0.171.0 package discovery and isolated 0.28→0.29 update plus scripted hooks/MCP passed. | No interactive trust UI smoke. Cursor/Gemini/Antigravity/Copilot current-client gaps and the DeepSeek stub-only round trip are listed below and in [the matrix](rp30-16-agent-compat.md). |
| RP30-14/15 handoff and setup | A versioned root `HANDOFF.md` contract is exercised; init diagnostics and `init_command` test groups passed (4 + 5). | One persisted handoff contract, not a population evaluation; hook trust remains client-only. [Handoff](rp30-14-persistent-handoff.md), [init](rp30-15-init-diagnostics.md) |
| RP30-17 agent harness | 14 scenarios × 2 reps in each condition; 28/28 completed in plain and plugin. Oracle 24/28 in both; green 26/28 vs 27/28; median 18.0s vs 29.2s. | Two repetitions, synthetic tasks, Codex CLI 0.171.0 / `gpt-6.2-sol` only; Claude Code was logged out. [Run data and limits](rp30-17-agent-eval.md) |
| RP30-18 performance | Five repeats; 1,203 findings across 25 pages retained identical canonical-set and ordered-page hashes. Continuation median 60.44→50.32 ms and server peak RSS 52,752→38,304 KiB; 1,001-file graph retained 747 edges. | The graph figure is combined post-scan-audit timing, not an isolated graph timer. [Measurements](rp30-18-performance.md) |
| RP30-19 trust boundary | 16 MCP verification integration tests passed. Decline, stale workspace/config/executable, malformed or unsupported approval, cancellation, and repository text without a selector leave the command marker absent. | Protocol tests do not prove how a client renders or obtains human Elicitation approval. [Details](rp30-19-trust-boundary.md) |

## Client and package versions

| Client/package | Version observed | Evidence boundary |
|---|---|---|
| RepoPilot candidate, Cargo, npm, native npm packages, plugin manifests | `0.29.0` | All local pins pass `release-contract.py`; no `0.30.0` package has been cut. |
| npm `repopilot` | `latest = 0.29.0`, `next = 0.29.0-rc.1` | `npm view` confirmed `0.29.0` and all five optional platform packages. |
| crates.io `repopilot` | `0.29.0` latest | `cargo info` and `cargo search` returned `0.29.0`. |
| Claude Code / Codex CLI | `2.1.216` / `0.171.0` | Isolated package and scripted MCP evidence above; owner Codex profile remains disabled. |
| Cursor / Gemini CLI | `3.33` / current published `0.73.0`; owner CLI absent / `0.62.0` | No current-version native session; Gemini sign-in on the installed client was rejected. |
| Antigravity / Copilot CLI | current published `1.5.16` / `1.0.124`; owner `1.2.15` / CLI absent | MCP context succeeded only on installed Antigravity 1.2.15; no Copilot local session. |
| DeepSeek Harness (`dsh`) | latest `0.2.2-rc.5`; owner `0.2.2-rc.1` | Loopback stub observed MCP discovery/tool result, not real model/provider behavior. |

The public Claude plugin mirror `MykytaStel/repopilot-plugin` remains at
`0.24.3` (main `7398a0ca3237bb0a205de1dbb93cd44bb29378db`) while source manifests
are `0.29.0`. The source-to-mirror comparison recorded 11 differing package
files. No external mirror write was performed; sync belongs after the source
package changes intended for publication are merged.

`CHANGELOG.md` keeps the RP30 entries under `[Unreleased]`. The release contract
and the Cargo/npm package dry-runs pass at `0.29.0`: Cargo packages 826 files
(4.3 MiB, 922 KiB compressed); npm packs the five expected wrapper files
(10.6 KiB). This is metadata parity for the current release, not a v0.30
package or publication proof.

## Release checks and remaining release blockers

`bash scripts/verify-release.sh` passed on macOS ARM64 with Rust/Cargo 1.94.0.
It ran formatting, full Clippy, `cargo test --all` (1,407 library tests, 2
ignored; 131 binary tests; all integration and doc-test targets passed), the
11-repository release contract, 444 Python release-contract tests, `cargo
audit`, `cargo deny`, ShellCheck, actionlint, 4 CLI release smoke tests, 9 npm
wrapper tests, both package dry-runs, changed-review and scan-performance
gates, self-review quality (71 signals, zero quality failures), self-scan
quality, and product smoke. `cargo publish --dry-run` aborted upload as
expected; nothing was published. Incremental compilation and debug symbols were
disabled to fit the local disk; test assertions and source were unchanged.

The dedicated ChangeProof release budget gate was evaluated separately across
the three paired schedules above. It passed twice and failed once on cold wall
time; this result is not included in the `verify-release.sh` pass list.

The separate hosted CI `Rust checks` job on [PR #663](https://github.com/MykytaStel/repopilot/pull/663)
still fails its stricter P1 threshold on one unchanged finding:
`language.rust.panic-risk` at `src/analysis/parse.rs:76`. This file is unchanged
from the baseline `origin/main`; CodeQL and Ubuntu/macOS/Windows smoke plus
security/maintenance checks pass. The release script's signal-quality check
passed while reporting that same single P1, so it is not a substitute for the
stricter CI priority gate.

**Readiness at evidence date (2026-12-11):** the frozen corpus, pinned zoo, and
local pre-release rehearsal were measured and reproducible. The cold-wall
budget result varied across three schedules, so it did not support a stable
performance claim. At that date, real-history independent labels were pending,
the strict CI P1 gate was red, public package versions were 0.29.0, the plugin
mirror was stale, and several current-client UI/provider paths were unobserved.

## Update — 2026-12-12

PR #665 merged RP30-11–20 into `main` at
`1416e921e008d0a3aea4f446e89a21797bd125f2`; the parser-initialization P1 fix
and regression test are included. Release PR #666 prepared `0.30.0-rc.1`.
Its hosted full release verification, Rust checks, CodeQL, platform smoke, and
security/maintenance checks passed after the initially cancelled macOS job was
rerun successfully. The Rust job's hosted ChangeProof benchmark and RepoPilot
priority gates passed. `python3 scripts/release-contract.py check --tag
v0.30.0-rc.1` also passed on the candidate revision. At this pre-publication
check, the tag had not been pushed and npm did not yet contain
`repopilot@0.30.0-rc.1`.

The three local paired resource schedules remain the measured result: two of
three passed the 10% gate, and one narrowly exceeded the cold-wall ceiling at
+10.13%. The hosted candidate gate passed; keep the local variation visible
and avoid claiming a stable speedup. The six-case real-history labels remain
pending, the public plugin mirror is stale, and current-client trust UI/provider
paths remain unobserved. `0.30.0-rc.1` remains a prerelease; stable v0.30.0
has not shipped.

## Publication and channel verification — 2026-12-12

PR #666 merged at `22636d8d5cb98bc5c068fade67c900627eab5248`; annotated tag
`v0.30.0-rc.1` points to that commit. The GitHub prerelease contains five
platform archives and SHA-256 sidecars. crates.io published the version, and
npm published `repopilot@0.30.0-rc.1` plus all five platform packages under
`next`; `latest` remains `0.29.0`. Homebrew was skipped for the prerelease.

The initial post-publication workflow stopped before channel checks because
`publication_runtime.py` lacked the new tag, although both package publishes
had succeeded. PR #667 added the observed Node 24.21.0 / npm 11.19.0 runtime
and a release-contract guard for missing tag records. Manual read-only
publication verification run 48976610759 passed on its first attempt: crate,
root npm, five platform npm packages, GitHub assets, and the `next` dist-tag
all reported `published-matching`. The published crate checksum and npm
integrity were independently checked. This evidence establishes publication
of the RC, not stable-release accuracy or readiness.

## Stable publication — 2026-12-12

PR #669 merged the stable release metadata to `main` at
`8e1456deebdbcf2f1baf2a119c4b781df634c8a2`; annotated tag `v0.30.0` points to
that exact commit. [Release workflow run
48983598777](https://github.com/MykytaStel/repopilot/actions/runs/48983598777)
passed the release contract, five target builds and packaged-binary smoke
checks, GitHub Release creation, Homebrew update, crates.io publication, and
npm publication. Its public-channel verifier confirmed matching GitHub assets,
crates.io package, root and five platform npm packages, npm `latest=0.30.0`, and
Homebrew formula version and artifact digests; npm registry propagation
converged on verifier attempt 9 of 20. The stable GitHub release is public at
[v0.30.0](https://github.com/MykytaStel/repopilot/releases/tag/v0.30.0).

After publication, `scripts/sync-plugin-repo.sh origin/main` pushed the Claude
plugin subtree to `MykytaStel/repopilot-plugin` `main` at
`1734544b3ba2d1c9d1393b3c45bacf3017b83df7`; the remote plugin manifest reports
`0.30.0`, matching source. This mirror update does not extend the earlier
client-install evidence: clean Claude Code and Codex checks were performed on
0.29.0, and native trust UI and authenticated model/provider flows remain
unobserved.

The six-case real-history holdout still has no independent labels, so there is
no production precision/recall estimate. One of three local matched resource
schedules exceeded the cold-wall ceiling by 0.13 percentage points; hosted
candidate gates passed, and this release makes no speedup claim.
