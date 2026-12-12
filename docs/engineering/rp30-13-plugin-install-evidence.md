# RP30-13 Plugin Installation and Mirror Evidence

Checked on 2026-12-11 against source `origin/main` at
`9a79b5fd2ccd474823d43e0ce1cbc2d5d832137c`. Both package manifests identify
version `0.29.0`.

## Client installation and discovery

| Client | Version | Observed result |
|---|---|---|
| Claude Code CLI | 2.1.216 | Clean isolated install and update smoke passed; details below. |
| Codex CLI | 0.171.0 | Installed package `0.29.0` was discoverable but disabled in the existing profile. An isolated update from `0.28.0` to `0.29.0` and scripted hook/MCP smoke passed on 2026-12-09. |
| RepoPilot CLI on host | 0.28.0 | Older than the plugin package; its `snapshot` command lacks `--transition`, so host hooks report the compatibility limitation. |

Claude Code was tested with a temporary `CLAUDE_CONFIG_DIR`, which was removed
afterward. `claude plugin marketplace add MykytaStel/repopilot` and
`claude plugin install repopilot@repopilot --scope user` both exited 0.
`claude plugin details repopilot@repopilot` reported version `0.29.0`, four
skills, SessionStart and Stop hooks, and one MCP server. The update command
exited 0 and reported the installation was already at latest version `0.29.0`;
this checks the current-version update path, not a version-changing upgrade.
The isolated `claude plugin list --json` showed the package enabled, and
`claude mcp list` reported `plugin:repopilot:repopilot` connected.

For Codex, `codex plugin list --json --marketplace repopilot` showed package
version `0.29.0`, disabled, from the GitHub `MykytaStel/repopilot` marketplace.
The source manifest references `./skills/`, `./.mcp.json`, and
`./hooks/codex-hooks.json`; the package contains four skills, one MCP server,
and SessionStart/Stop hooks. The 2026-12-09 isolated smoke used the same Codex
CLI version and passed the `0.28.0` to `0.29.0` update/reinstall, scripted
SessionStart/Stop hooks, and MCP initialize/tools-list flow (six tools).

The current Claude user profile still has plugin `0.24.3`; the Codex profile
has `0.29.0` installed but disabled. Neither profile was changed. No
authenticated interactive agent session or hook-trust prompt was exercised.
The Claude validator passed with the two known ignored metadata warnings for
`supportUrl` and `privacyPolicyUrl`; strict mode reports those warnings.

## Public mirror freshness

The deterministic subtree split of the source package at `origin/main` is
`2799655b964ae3617ed1a05dc4b0341fe4bb92b8`. The current
`MykytaStel/repopilot-plugin` `main` is `7398a0ca3237bb0a205de1dbb93cd44bb29378db`,
whose package manifests remain at `0.24.3`. Comparing those commits shows 11
changed package files (256 insertions and 181 deletions), including both
manifests, hooks, scripts, and all four skills. The public mirror is stale.

No mirror push had been performed at the evidence date above. The post-release
sync is recorded below.

## Post-release mirror sync — 2026-12-12

After stable v0.30.0 was published, ran
`scripts/sync-plugin-repo.sh origin/main`. Source `main` was
`8e1456deebdbcf2f1baf2a119c4b781df634c8a2`; the deterministic subtree split
was pushed to `MykytaStel/repopilot-plugin` `main` at
`1734544b3ba2d1c9d1393b3c45bacf3017b83df7`. The remote plugin manifest reports
version `0.30.0`, matching the source manifest. This verifies the mirror
content only; it does not add a new Claude Code or Codex native install,
upgrade, hook-trust, or authenticated-session observation.

## Evidence limits

The current Claude run establishes package-manager install, component
discovery, current-version update, and MCP health. Codex's version-changing
update and scripted native hooks/MCP are from the 2026-12-09 isolated smoke;
the current run only inspected the installed package metadata. Neither result
establishes an authenticated interactive session, client trust approval, or
the host's older RepoPilot CLI compatibility.
