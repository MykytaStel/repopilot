# RepoPilot Roadmap

RepoPilot is a local review tool for understanding Git changes before merge.
The roadmap records current product outcomes, released milestones, and the
quality gates that guide each release.

## Current: 0.30 — Semantic Change Intelligence

RepoPilot 0.30.0 adds bounded symbol impact and semantic test signals,
dependency and CI contract checks, durable agent handoffs, setup diagnostics,
and clearer scan coverage. The analysis remains conservative and makes no
production precision, recall, or speedup claim. See the [release notes](releases/v0.30.0.md),
[evidence ledger](engineering/v0.30-evidence-ledger.md), and
[archived scope](engineering/archive/v0.30/v0.30-semantic-roadmap.md).

## Previous: 0.29 — Evidence & Reliability

RepoPilot 0.29.0 focused on revision and cache correctness, verification
evidence, MCP analysis lifecycle, and matched regression measurement. See the
[0.29 roadmap](roadmap/v0.29.md), [release notes](releases/v0.29.0.md), and
[evidence ledger](engineering/v0.29-evidence-ledger.md).

## Earlier: 0.28 — cross-file test integrity, local-helper taint, and four-language agent guards

RepoPilot 0.28.0 adds Python and Go cross-file test-integrity analysis, early
`exit(0)` test short-circuit detection, one-boundary local-helper taint flows in
JS/TS, Python, and Go, repository-local C/C++ include impact edges, Rust public
enum-variant removal contracts, and Go/Rust quiet-fallback detection. It also
hardens Claude Code, Codex, and Cursor stop-hooks and refines the default
console review UX. See the [0.28 roadmap](roadmap/v0.28.md),
[release notes](releases/v0.28.0.md), and
[evidence ledger](engineering/v0.28-evidence-ledger.md).

The stable `v0.27.0` release is published on GitHub Releases, crates.io, npm,
and Homebrew (2026-11-11). The automatic Homebrew update step used an invalid
credential; the tap formula was updated manually and the public-channel
verifier then passed. See the [0.27 release notes](releases/v0.27.0.md) and
[0.27 evidence ledger](engineering/v0.27-evidence-ledger.md).

The 0.26 release is published on GitHub Releases (2026-11-02); the exact
publication status of its other package channels was not re-established in the
0.27 audit. See the [0.26 release record](roadmap/v0.26.md).

## 0.25 — released

The `v0.25.0` release is published on GitHub Releases, crates.io, npm, and
Homebrew (2026-10-10): review flags quiet fallbacks (a changed empty
`catch` or pass-only `except`), reports callers that still use a removed JS/TS
default export, a removed Rust public function, or the old parameter count of a
Rust public function, and follows C# `CommandText` SQL to execution. An MCP client asks before it runs a
configured check, and TypeScript alias edits are seen within one MCP session.
See the [0.25.0 release notes](releases/v0.25.0.md).

### 0.24

RepoPilot 0.24 reports the checks a change weakened and runs the same review
at the end of a coding-agent session. The stable `v0.24.0` tag is published;
GitHub Releases, crates.io, all six npm packages, Homebrew, and MCP Registry
passed their publication checks.

See the [0.24 release contract](roadmap/v0.24.md),
[release notes](releases/v0.24.0.md), and
[publication evidence](engineering/v0.24-release-scorecard.md#publication).

The `v0.24.1` patch is published on GitHub Releases, crates.io, npm, and
Homebrew: agent stop hooks stop only for weakened checks, once per session; a
change with nothing flagged and no configured verification reads
`PASS (not verified)`; two integrity false positives are fixed. See the
[0.24.1 release notes](releases/v0.24.1.md).

The `v0.24.2` patch is published on GitHub Releases, crates.io, npm, and
Homebrew: plain first-run errors instead of raw Git output, an empty-change
hint that names `--base origin/main`, MCP tool descriptions that route between
sibling tools, and license files that GitHub and MCP directories detect. See
the [0.24.2 release notes](releases/v0.24.2.md).

The `v0.24.3` patch is published on GitHub Releases, crates.io, npm, and
Homebrew: reviews on large repositories are about four times faster (next.js:
~32 s to ~8.5 s) with identical findings, cached and uncached reviews agree,
generated-code and entry-point detection read only headers and top-level
definitions, and two removal false alarms are gone.
See the [0.24.3 release notes](releases/v0.24.3.md).

## 0.25 scope

The 0.25 slice developed the analysis engine alongside reliable first use. The
[0.25 scope](roadmap/v0.25.md) defines the technical slices and their
acceptance criteria; the [0.25 evidence ledger](engineering/v0.25-evidence-ledger.md)
records progress. All technical slices shipped in 0.25.0. The first-use and
evidence items below remain open, and new technical slices wait until at
least two first reviews are independently observed.

### Technical core

1. **Resolver freshness and semantic cache parity.** Reproduce the suspected
   stale TypeScript alias cache in a long-lived MCP process. Cover config
   creation, edits, and deletion; compare complete semantic evidence across
   cold and warm runs of the same scope.
2. **Direct JavaScript/TypeScript default-export contracts.** Extend the
   existing named-export check to a removed default export whose precisely
   resolved relative caller still imports it. Preserve coordinated changes
   and uncertain resolution as safe or explicitly limited cases.
3. **Structural Rust public-item contracts.** Start with a removed public
   function and a proven direct local caller. Signature and field changes,
   macros, traits, conditional compilation, and re-exports need separate slices.
4. **One measured taint blind spot.** Begin with C# SQL assigned to a command
   object's property and executed on that same object. Cover parameterization,
   clean overwrites, unrelated objects, and no execution before widening scope.
5. **Large-graph performance protection.** Measure many-file/import workloads
   before adding resolver indexes. Require deterministic evidence and unchanged
   ambiguity handling as well as lower time and memory costs.

All five technical slices are approved for the analysis-core draft PR, each
with focused tests and review evidence. Every slice
needs an unsafe regression, safe controls, applicable full/changed/cache/MCP
parity, and evidence appropriate to its claims.

### First use and evidence

Progress alongside the technical work:

1. **Installation and first review.** Validate a fresh public CLI install and
   agent setup in five minutes for Claude Code, Codex, Gemini CLI, and Cursor;
   validate Copilot's setup and PR review separately. Record actual client and
   platform versions. Target five independently observed first reviews; the
   owner's scripted tests are compatibility evidence, not that user sample.
2. **Fewer misleading interruptions.** Review real reports of rewritten or
   renamed tests. Add a false-positive regression and a recall guard before
   adjusting a signal. Measure the affected corpus cases, not a headline total
   across unrelated rules.
3. **One missed behavior, measured first.** The Codex eval found code changed
   to satisfy contradictory tests while integrity signals stayed quiet. Collect
   concrete error-swallowing/fallback cases, define benign guards, and evaluate
   an advisory signal before adding an automatic stop condition.

Additional candidates from 0.24 evidence:

- trivialized tests, loosened matchers, cross-file assertion helpers, and
  bulk-suppression files;
- measuring Claude Code alongside Codex in the agent eval.

Track successful first reviews, user-confirmed useful reports, false alarms,
and recurring installation failures. Downloads, stars, and code mentions are
distribution counters; they do not establish active use or detector quality.
Support and release maintenance follow the
[agent integration runbook](engineering/maintaining-agent-integrations.md).

The 0.25 evidence gates above remain open. For 0.26, the owner approved a
bounded technical scope that may proceed without independent observations;
local fixtures and benchmarks do not close those evidence rows.

## Released

- **0.28.0 — Cross-file test integrity, local-helper taint, and four-language agent guards:**
  Python and Go cross-file test-integrity analysis, early `exit(0)` test
  short-circuit detection, one-boundary local-helper taint in JS/TS, Python, and
  Go, repository-local C/C++ include impact, Rust public enum-variant contracts,
  and Go/Rust quiet-fallback detection. [Release notes](releases/v0.28.0.md)
- **0.27.0 — Language analysis and review evidence:** broader bounded analysis
  across seven language families, CLI signal replay, revision-checked MCP
  paging, and deterministic impact routes. Published on GitHub Releases,
  crates.io, npm, and Homebrew. [Release notes](releases/v0.27.0.md)
- **0.25.0 — Quiet fallbacks and broken callers:** review flags a changed empty
  `catch` or pass-only `except`, callers of a removed JS/TS default export or
  Rust public function, and stale Rust call arity; C# `CommandText` SQL taint;
  per-check MCP consent before verification. [Release notes](releases/v0.25.0.md)
- **0.24.3 — Large-repository reviews:** about four times faster on next.js
  with identical findings; cached and uncached reviews agree; structural
  generated-code and entry-point detection. [Release notes](releases/v0.24.3.md)
- **0.24.2 — Plain first-run errors:** review explains a missing repository,
  commit, ref, or merge base; MCP tools say when to use each one.
  [Release notes](releases/v0.24.2.md)
- **0.24.1 — Quieter agent stops:** stop hooks only for weakened checks, an
  informative first decision, two integrity false positives fixed.
  [Release notes](releases/v0.24.1.md)
- **0.24 — Honest Green:** weakened checks, session review, and verified agent
  installation channels. [Release notes](releases/v0.24.0.md)
- **0.23 — Change Proof:** one review verdict, its reasons, proof obligations,
  and next action across supported outputs. [Release notes](releases/v0.23.0.md)
- **0.22 — Repository intelligence:** shared graph analysis, broken local
  import/export evidence, explicit local verification, and resolved baselines.
  [Release notes](releases/v0.22.0.md)
- **0.21 — Local risk history:** ownership-aware readiness, repository
  overlays, and deeper field-sensitive taint analysis.
  [Release notes](releases/v0.21.0.md)
- **0.20 — Review workflows:** canonical scan and review decisions, MCP
  analysis, and GitHub Action integration.
  [Release notes](releases/v0.20.0.md)

## Longer-term direction

- Follow the [product design](product-design.md): focus RepoPilot as a
  deterministic local change-review and agent-integrity gate (`review`, hooks,
  and MCP) while reducing unmeasured linter noise.
- Define a stable `1.0` command, configuration, and report contract when signal
  quality and UX are proven in real use.
- Consider curated knowledge packs after signal quality remains healthy.
- Expand language and semantic coverage when fixture and repository evidence
  supports the claims.

## Release gates

Every release keeps local analysis, deterministic findings, fixture-backed
rules, visible suppression decisions, clean quality gates, compatible public
schemas, and verified distribution channels. Release notes describe measured
behavior and name meaningful limits.
