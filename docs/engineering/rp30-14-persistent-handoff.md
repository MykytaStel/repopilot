# RP30-14 Persistent Handoff Contract

Status: in progress. The user's RP30-14 request authorizes this scope.

## Problem and outcome

The `handoff-change` skill currently returns an orientation brief in the
conversation and explicitly says there is no persisted handoff record. Add a
small, tracked contract so another session can resume from evidence rather than
chat history.

## Contract v1

- Store the current transfer in repository-root `HANDOFF.md`. Git history
  versions successive updates; the file declares `format_version: 1`.
- Pin the full Git revision reviewed and make scope reproducible: record the
  branch, base/ref range or session ID, and included paths.
- Use this front matter; findings and executed checks are explicit arrays:

  ```yaml
  format_version: 1
  reviewed_revision: "<full Git SHA>"
  branch: "<branch>"
  scope: "<base..head, session ID, or working-tree scope>"
  paths: ["<included path>"]
  review_status: "<current verdict and coverage>"
  current_findings: []
  limitations: []
  checks_run: []
  next_action: "<one concrete action>"
  ```

- Record only current findings from the fresh review. Include stable IDs and
  evidence locations; use an explicit empty list when there are none.
- Record limitations or unresolved decisions that affect continuation. Keep
  them current and omit resolved items.
- Record only checks actually executed, with the exact command and observed
  outcome. Never infer that a check passed from static review or CI configuration.
- End with exactly one concrete next action.
- If code or scope changes after the review, refresh the review before writing
  the transfer. The handoff artifact itself is outside its recorded review
  scope; after a record-only commit, it remains current while no other path has
  changed since `reviewed_revision`.
- Do not commit the artifact automatically. Include it in a commit or PR only
  when the user has authorized that repository change.

## Acceptance

1. The packaged `handoff-change` skill writes and updates `HANDOFF.md` using
   this versioned shape, and no longer describes handoff as conversation-only.
2. The record identifies revision, scope, current findings, executed checks,
   and one next action.
3. A real RP30-14 handoff is saved in this repository and linked from the
   engineering index and v0.30 evidence ledger.
4. Validation reports the exact commands and limits; no check is presented as
   passing unless it ran.

## Evidence

The repository's current version-1 transfer is [`HANDOFF.md`](../../HANDOFF.md).
It records the exact RP30-14 revision, five-file scope, empty current findings,
commands and outcomes, full-stack review limits, and one next action. The record
commit itself is excluded from its reviewed scope; it contains no code changes.

| Check | Result |
|---|---|
| `git diff --cached --check` | Passed for the RP30-14 implementation commit |
| `claude plugin validate integrations/claude-code/repopilot` | Passed with two ignored metadata warnings (`supportUrl`, `privacyPolicyUrl`) |
| `python3 scripts/release-contract.py check` | Passed for 0.29.0; optional zoo gate skipped because `.zoo/` is not cloned |
| `cargo run --release -- review . --base origin/main` | REVIEW for the full stack: 69/92 files analyzed, 0 findings, 1 unsupported, 22 policy-skipped, no verification selected, and preview signals in earlier code changes |
| `target/release/repopilot review . --base origin/feat/rp30-13-plugin-install --verify release-contract` | PASS / VERIFIED for RP30-14: 5/5 files analyzed, 0 findings, 1/1 selected check passed |

No Rust tests were run; this slice changes the handoff skill and documentation.
