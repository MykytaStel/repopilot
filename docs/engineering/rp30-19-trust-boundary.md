# RP30-19: trust-boundary review

Review date: 2026-12-11. RepoPilot: `0.29.0`. Scope: MCP prompts and tool
descriptions, verification configuration and consent, execution freshness,
rendered MCP findings, shared Claude Code skills, and `integrations/agents/AGENTS.md`.

## Reproduced issues and fixes

1. A repository-controlled verification `working_directory` containing a
   newline was inserted directly into the multiline MCP consent message. A path
   such as `workspace\nProgram: /bin/sh` produced an extra apparent `Program:`
   field. Bidirectional format controls could also alter how a path appeared.
   Program, arguments, and working directory are now JSON-quoted; bidi and
   invisible formatting characters are shown as visible escapes. The regression
   test uses a real newline directory and U+202E.
2. MCP Markdown locations used backslash replacement for backticks, which does
   not protect an inline code span from a matching backtick in a repository
   filename. Newlines and HTML-looking names could then escape the intended
   literal field. The shared renderer now collapses line breaks, exposes control
   and directional characters, and picks a code-span delimiter longer than any
   backtick run in the path. Structured JSON continues to carry path values as
   strings; MCP Markdown does not render raw source snippets.

## Data-flow review

- RepoPilot's MCP server instructions, review-tool description, workflow
  prompts, and Claude Code skills label repository findings, paths, and config
  as untrusted evidence. Prompt arguments are JSON-encoded beneath a
  `literal data` heading. The review tool selects no check from repository text;
  a caller must provide a configured `verify` ID.
- A selected check must pass config validation and executable resolution. An
  MCP client must negotiate form Elicitation; the broker correlates a response
  to its exact pending request ID, and only `action = accept` with exactly
  `{ "approve": true }` accepts it.
- Before launch, RepoPilot recaptures the workspace revision, reloads the same
  effective config source, and compares the full validated execution policy,
  including executable path and SHA-256 identity. The executor rechecks that
  identity before cache reuse and process launch.
- End-to-end tests assert no marker file appears after decline, tool-call
  cancellation, unsupported consent, malformed/wrong-ID responses, workspace or
  config changes, executable replacement, or repository instructions that ask
  for execution without an explicit selector.

## Checks

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | Passed |
| `cargo test --lib approval_prompt_escapes_newline_and_bidi_in_repository_paths` | Passed: 1 test |
| `cargo test --bin repopilot repository_paths_cannot_break_out_of_rendered_inline_code` | Passed: 1 test |
| `cargo test --bin repopilot workflow_prompts_keep_hostile_values_as_literal_data` | Passed: 1 test |
| `cargo test --test mcp_verification` | Passed: 16 tests, including decline, stale workspace/config/executable, wrong IDs, malformed replies, unsupported consent, and repository text |

The source tree itself does not execute commands contained in repository text.
An explicitly approved configured process still runs with the host user's
permissions and is not sandboxed. MCP protocol tests do not verify how an
interactive Claude Code or Codex client visually presents Elicitation; MCP
clients control that UI, and protocol acceptance is not cryptographic proof of
a human action.

## Pre-handoff gate and dogfood

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | Passed |
| `cargo clippy --all-targets --all-features -- -D warnings` | Passed |
| `cargo test --all` | Passed; all unit, integration, and doc tests passed |
| `python3 scripts/release-contract.py check` | Passed for 0.29.0; zoo checks skipped because repositories are absent from `.zoo/` |
| `npm run test:release-contract` | Skipped; package contract was not changed |
| `cargo run -- scan . --fail-on-priority p1` | Failed on the inherited `language.rust.panic-risk` at `src/analysis/parse.rs:76`; this file is unchanged from `origin/main` |
| `cargo run --release -- review .` | `REVIEW`; 21/24 changed files analyzed, 3 test/fixture/generated files skipped, 0 in-diff and 0 out-of-diff findings; proof policy reports no verification check selected |

The release dogfood review's next action is to select a configured verification check
or configure accepted checks with `repopilot init --suggestions-output`. The review
makes its proof limit visible and reports no findings for this item. Hosted Rust
checks on the stacked parent PRs also fail on the same inherited P1; their other
reported platform smoke and CodeQL jobs pass. This item does not modify the flagged
parser code.
