# RepoPilot

[![Crates.io](https://img.shields.io/crates/v/repopilot.svg)](https://crates.io/crates/repopilot)
[![npm](https://img.shields.io/npm/v/repopilot.svg)](https://www.npmjs.com/package/repopilot)
[![CI](https://github.com/MykytaStel/repopilot/actions/workflows/ci.yaml/badge.svg)](https://github.com/MykytaStel/repopilot/actions)
[![License](https://img.shields.io/crates/l/repopilot.svg)](#license)

**Local-first, deterministic change intelligence and verification.**

RepoPilot helps developers and teams inspect a change before merge. It reports
structural evidence about security boundaries, behavior, local imports and
exports, and the files affected through the dependency graph. The same review
can run from a terminal, in CI, or through an agent integration.

The analysis runs on the machine or CI runner that invokes it. It does not send
source to a hosted service or call an embedded language model. Findings point to
code and explain what to check; reviewers still decide whether a change is safe
for their application.

## 0.30 release candidate — Semantic review & agent reliability

RepoPilot 0.30 expands bounded review evidence without treating unsupported
syntax or incomplete coverage as proof of safety.

- Trace changed JS/TS declarations to observed callers and tests.
- Detect selected unreachable or weakened assertions, detached promise
  matchers, and newly broken dependency and CI-check contracts.
- Persist agent handoffs, explain setup status, and harden MCP consent
  boundaries against untrusted repository text.
- Page retained MCP scan findings with bounded deserialization.

The integrated source passed hosted CI and CodeQL. Earlier controlled
ChangeProof and pinned-zoo results are documented in the
[v0.30 release evidence](docs/engineering/rp30-20-release-evidence.md).
One of three earlier ChangeProof resource gates exceeded its cold-wall
budget; fresh candidate verification is required. These fixture results
are not estimates of production precision or recall.

The latest stable release remains `0.29.0`. Once the candidate is published,
opt in explicitly:

```bash
cargo install repopilot --version 0.30.0-rc.1 --force
# or
npm install -g repopilot@0.30.0-rc.1
repopilot --version
```

See the [0.30 RC notes](docs/releases/v0.30.0-rc.1.md) for scope and limits.

## Example: a change that weakens its own tests

This change drops a range check from `applyDiscount`. The same change skips the
test that would now fail, removes an assertion from another test, and lets the
CI test step fail without failing the job. Every check that still runs passes.
`repopilot review .` lists them right after its decision:

```text
Decision: REVIEW (Change Proof: REVIEW)
...
Checks this change weakened (details under Review signals):
  ⚑ check gate relaxed — .github/workflows/ci.yml:10
  ⚑ assertions removed — src/pricing.test.ts:5
  ⚑ test skipped — src/pricing.test.ts:9
```

Further down, each signal explains itself:

```text
    ⚑ check gate relaxed — .github/workflows/ci.yml:10  check step `npm test` in job `test` now has `continue-on-error: true`
    ⚑ assertions removed — src/pricing.test.ts:5  "applyDiscount > takes a percentage off the total": assertions 2 → 1
    ⚑ test skipped — src/pricing.test.ts:9  `it.skip` added on "rejects a discount above 100%"; its result no longer fails the run
```

These are excerpts of one run ([recording](docs/demos/06-weakened-tests.gif)). Replay it with
`scripts/demo-weakened-tests.sh <empty-dir>`, then run `repopilot review <empty-dir>`.

## Install and review

```bash
cargo install repopilot
# or
npm install -g repopilot

repopilot review . --base origin/main
```

For uncommitted work, run `repopilot review .`. The first screen gives one
`PASS`, `REVIEW`, `BLOCK`, or `NOT ASSESSED` decision, its reasons, coverage
limits, and a next action.

A review can surface:

- changes to authentication, request trust, deployment, dependencies, or secret
  configuration;
- added or removed behavior such as network calls, subprocesses, filesystem
  writes, SQL, or error handling;
- changed input-to-sink paths, algorithmic structure, or local import/export
  contracts;
- tests the change stopped running or weakened: committed focus markers such as
  `it.only`, newly skipped tests (`it.skip`, `@pytest.mark.skip`, `t.Skip`,
  `#[ignore]`), removed or substituted test cases, tests that lost assertions,
  new lint, type, or coverage suppressions, and relaxed CI or tool gates
  (`continue-on-error`, `|| true`, lowered coverage thresholds, strict mode
  off), so a green run cannot hide them;
- direct dependents and the wider impact of changed files.

Signals are advisory evidence. For example, a taint-lite signal shows that a
recognized input can reach a recognized sink in the changed source. Confirm the
impact in the context of the application and its configured checks.

## Example: review an image-processing change

The Wagtail example removes an authorization check and passes request data to a
subprocess in a one-file change. RepoPilot reports both the boundary change and
the input-to-process flow.

<p align="center">
  <img src="https://raw.githubusercontent.com/MykytaStel/repopilot/main/docs/demos/03-agent-review.gif" alt="RepoPilot review showing a removed authorization check and request input reaching a subprocess" width="800">
</p>

Replay the example on the pinned test repository:

```bash
python3 scripts/zoo.py clone --only wagtail
scripts/demo-agent-edit.sh .zoo/wagtail
repopilot review .zoo/wagtail
```

> A reported flow is a path to investigate. RepoPilot does not prove that it is
> exploitable or that the application is safe.

## Use in a team

Gate a branch review on high-confidence signals:

```bash
repopilot review . --base origin/main --fail-on-review definitely
```

A review can be `VERIFIED` only when the applicable proof requirements are
satisfied, including required checks explicitly selected with `--verify` and
successful on the reviewed revision. A passing check alone is not proof of
application safety. Generate
suggestions for a first setup with
`repopilot init --suggestions-output repopilot-suggestions.toml`; the file is
separate from active configuration. See [configuration](docs/configuration.md).

For a broader repository view, run `repopilot scan .`. Use
`repopilot baseline create .` to adopt existing findings before gating new work.

## Agent and CI integrations

The same review can check work from a human or a coding agent. Record a starting
point and review the changes made since it:

```bash
repopilot snapshot
# Work happens here.
repopilot review --since-snapshot
```

When the working tree is already dirty, the marker also records a baseline
commit of those uncommitted files, so the later review covers only what changed
after the snapshot. It shows what changed, not who changed it.
See [common workflows](docs/commands.md#review-work-since-a-marker).

In Claude Code, the RepoPilot plugin runs that loop for every session and
can interrupt completion when it detects a newly weakened test or another
supported guardrail signal. Hook feedback is advisory to the broader agent
workflow; it is not an execution sandbox or an unconditional enforcement
mechanism:

```text
/plugin marketplace add MykytaStel/repopilot
/plugin install repopilot@repopilot
```

Codex installs the same plugin (`codex plugin marketplace add
MykytaStel/repopilot`, then `codex plugin add repopilot@repopilot`). Gemini CLI installs it as an
extension (`gemini extensions install https://github.com/MykytaStel/repopilot`),
and Cursor runs it through project hooks. For GitHub Copilot's coding
agent and other agents, RepoPilot provides setup steps, an MCP entry, and an
`AGENTS.md` snippet. See [Guard your agent runs](docs/agent-guardrail.md#pick-your-agent).

RepoPilot also provides a local stdio MCP server and a GitHub Action. The MCP
server gives an agent access to the local scan and review tools. The Action runs
RepoPilot on the Actions runner and can publish SARIF or a pull request summary.
See [Guard your agent runs](docs/agent-guardrail.md), [MCP server](docs/mcp.md),
and [GitHub integration](docs/integrations/github-code-scanning.md). MCP Registry
name: `mcp-name: io.github.MykytaStel/repopilot`.

## More capabilities

- `repopilot ai context .` creates a local handoff with repository facts,
  findings, and a prioritized plan. It makes no model calls.
- `repopilot init` creates configuration or integration files for review.
- Reports are available as console, Markdown, JSON, HTML, and SARIF.

## Documentation

- [Install](docs/install.md) · [Common workflows](docs/commands.md) ·
  [CLI reference](docs/cli.md)
- [Current architecture](docs/architecture.md) ·
  [Reports and schemas](docs/reports.md) · [Security model](docs/security.md)
- [Language support](docs/language-support.md) ·
  [Rules reference](docs/rules-reference.md) · [Roadmap](docs/roadmap.md)
- [0.30 RC notes](docs/releases/v0.30.0-rc.1.md) ·
  [Latest stable release notes](docs/releases/v0.29.0.md) ·
  [Previous 0.28 release notes](docs/releases/v0.28.0.md) ·
  [Release evidence](docs/engineering/v0.29-evidence-ledger.md) ·
  [Maintainer documentation](docs/engineering/README.md)

Contributing and development setup: [CONTRIBUTING.md](CONTRIBUTING.md).

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
