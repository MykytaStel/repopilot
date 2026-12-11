# RP30-15 Setup Diagnostics

Status: implementation complete; draft PR #659 is being prepared.

## Intent

After `repopilot init` creates or preserves its files, print a compact local
diagnostic for the running CLI, resolved Git root (or current-directory
fallback), config, baseline, and repository MCP bootstrap. State explicitly
that bootstrap presence does not prove client registration or an MCP connection.

Show hook trust in a separate client-only section. The CLI must not inspect
personal client profiles or infer trust from installed hooks: Codex exposes
review/trust/disable state in `/hooks`; Claude Code owns project/plugin trust and
active settings in its client. The explanation should direct users to those
client views and distinguish a newly changed hook that still needs review from
one the client currently trusts.

## Acceptance

1. Every `init` run reports CLI version/executable, repo root or fallback,
   config parse status and configured check count, baseline presence/validity,
   and MCP bootstrap status.
2. MCP diagnostics describe only local bootstrap files and state that `init`
   does not register or connect to an external client.
3. Hook trust has a separate heading, says it is unavailable to this CLI, and
   directs Codex and Claude Code users to the client-owned review/settings view.
4. Tests cover missing, valid, and invalid config/baseline/bootstrap states
   without reading or mutating user client profiles.
5. CLI documentation, changelog, and the v0.30 evidence ledger match the output.

## Evidence

- `cargo --offline --locked fmt --all -- --check` passed.
- `cargo test --offline --locked --bin repopilot commands::init_diagnostics`
  passed: 4 tests.
- `cargo test --offline --locked --test init_command` passed: 5 tests.
- Scoped `repopilot review . --verify rust-format` analyzed 8 of 9 changed
  files, reported no in-diff or out-of-diff findings, and passed `rust-format`.
  Its `REVIEW` decision includes one preview signal for filesystem writes in
  unit tests; those writes target temporary directories created by `tempfile`.
- Required release dogfood `cargo run --release -- review . --base origin/main`
  returned `REVIEW` for the stacked RP30-10–15 diff: 74/98 files analyzed, 1
  unsupported, 23 policy-skipped, and 0 in-diff or out-of-diff findings. No
  verification check was selected; preview signals include earlier stacked
  changes and the temporary test writes described above.
- A repeat release review of the same scope with `--verify rust-format` kept
  the same coverage and zero findings; `rust-format` passed.
- The diagnostics inspect only repository-local bootstrap files. Client hook
  trust and live MCP connectivity remain client-owned and are explicitly shown
  as unavailable to `init`.
