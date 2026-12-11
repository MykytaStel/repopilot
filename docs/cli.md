# CLI Reference

Complete reference for all RepoPilot commands and flags.

## Synopsis

```
repopilot <COMMAND> [OPTIONS]
```

Use `-h` for a short summary or `--help` for the full description and examples.

---

## Which command should I use?

| Goal | Command |
|---|---|
| Review local staged, unstaged, and untracked changes | `repopilot review .` |
| Review a branch before merge | `repopilot review . --base origin/main` |
| See full evidence and verification steps | `repopilot review . --detail full` |
| Audit the complete repository | `repopilot scan .` |
| Show the full recall surface for calibration | `repopilot scan . --profile strict` |
| Adopt an existing repository without blocking on old debt | `repopilot baseline create .` |
| Review changes since a Git marker | `repopilot snapshot`, then `repopilot review --since-snapshot` |
| Prepare bounded evidence for an external assistant | `repopilot ai context .` |
| Give an MCP client access to RepoPilot's local analysis tools | `repopilot mcp --root .` |

`review` is the default daily workflow. `scan` is the authoritative repository-wide
audit. Changed scans and changed-scope reviews intentionally omit some repository-level
architecture, framework, testing, and coupling checks.

---

## Commands

| Command | Alias | Description |
|---------|-------|-------------|
| [`review`](#review) | `r` | Review findings and signals that touch a Git change |
| [`scan`](#scan) | `s` | Scan a project, folder, or file for repository-wide findings |
| [`snapshot`](#snapshot) | — | Mark Git state before a person or coding agent makes a change |
| [`ai context`](#ai-context) | — | Generate an LLM-ready handoff (context, plan, and guidance) from a scan |
| [`cache`](#cache) | — | Manage local changed-scan cache files |
| [`baseline`](#baseline) | `bl` | Manage accepted baseline findings |
| [`baseline create`](#baseline-create) | — | Scan a path and store current findings as accepted debt |
| [`init`](#init) | — | Generate a default `repopilot.toml` configuration file |
| [`mcp`](#mcp) | — | Run a local Model Context Protocol server over stdio |

---

## `scan`

Walks the target path and runs all enabled audit rules.

**Categories:**

| Category | What it checks |
|----------|---------------|
| Architecture | Oversized files, deep nesting, deep relative imports, risky barrel files, too many modules per directory |
| Coupling | Excessive fan-out, high-instability hubs, circular dependencies |
| Code quality | Cyclomatic complexity, long functions and deep control-flow nesting (AST-based for Rust, TypeScript, JavaScript, Python, Go, Java, C#, Kotlin), TODO/FIXME/HACK markers |
| Framework | JavaScript, React, React Native, Expo, New Architecture, Hermes, Codegen; Python (Django, Flask, FastAPI); Go (Gin, Echo, Fiber) |
| Security | Hardcoded secret candidates, committed private keys, `.env` files, Django deployment settings and raw SQL formatting |
| Testing | Missing test folder, source files without test counterparts |

The scan respects `.gitignore` and built-in ignores for common build directories.
For React Native and Expo projects, JSON/Markdown/HTML summaries include architecture profile metadata; see [React Native Analysis](react-native.md).

### Synopsis

```
repopilot scan <PATH> [OPTIONS]
repopilot s <PATH> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<PATH>` | Path to project, folder, or file |

### Options

| Flag | Type | Default | Description |
|------|------|---------|-------------|
| `--format` | `console\|json\|markdown\|html\|sarif` | `console` | Output format |
| `--output-style` | `summary\|compact\|full` | `compact` | Verdict only, bounded findings, or the complete console report |
| `--quiet` | flag | — | Suppress progress indicators and next-step hints while keeping findings and status |
| `--no-progress` | flag | — | Disable progress indicators |
| `--max-findings` | `N\|none` | compact: 5, full/Markdown: all | Limit rendered human-format finding details; JSON and SARIF remain complete |
| `--color` | `auto\|always\|never` | `auto` | Console color mode |
| `--no-color` | flag | — | Disable ANSI color in console output |
| `-o, --output` | path | stdout | Write report to a file instead of stdout |
| `--receipt` | path | — | Write a compact audit receipt JSON file with tool, git, scope, finding, language, and health metadata |
| `--record-history` | flag | — | Record this analysis in the bounded local risk-history ledger |
| `--config` | path | auto-detected | Path to a `repopilot.toml` config file |
| `--intent` | path | — | Optional repository-rooted bounded TOML intent contract |
| `--baseline` | path | — | Path to a baseline file; marks findings as new or existing |
| `--fail-on` | threshold | — | Finding gate by severity/status; exit code 1 on a breach (see [Gates](#gates)) |
| `--fail-on-priority` | `p0\|p1\|p2\|p3` | — | Finding gate by risk priority; mutually exclusive with `--fail-on` |
| `--ignore-feedback` | flag | — | Ignore local overlay and legacy feedback calibration |
| `--max-file-loc` | integer | `300` | Maximum non-empty LOC before a file is flagged as large |
| `--max-directory-modules` | integer | `20` | Maximum files per directory before flagging |
| `--max-directory-depth` | integer | `5` | Maximum nesting depth before flagging |
| `--exclude` | path/name | — | Exclude an exact path relative to the scan root or a file/directory name; repeatable |
| `--include-low-signal` | flag | — | Analyze test, fixture, example, generated, and benchmark paths that are skipped by default |
| `--max-file-size` | size | `2097152` | Skip files larger than this size; accepts bytes, `kb`, `mb`, or `gb`; `0` disables the guard |
| `--max-files` | integer | — | Analyze at most this many discovered files after ignore and exclude filters |
| `-w, --workspace` | flag | — | Scan each detected package separately, group findings by package, and include per-package file coverage in JSON |
| `--changed` | flag | — | Scan only files changed against `HEAD`, including untracked files; repo-level rules are skipped |
| `--since` | git ref | — | Scan only files changed between `BASE...HEAD`; repo-level rules are skipped |
| `--min-severity` | `info\|low\|medium\|high\|critical` | — | Only show findings at or above this severity |
| `--min-confidence` | `low\|medium\|high` | — | Only show findings at or above this confidence |
| `--min-priority` | `p0\|p1\|p2\|p3` | — | Only show findings at or above this risk priority |
| `--verbose` | flag | — | Print scan/render timing after the report |
| `--profile` | `default\|strict` | `default` | Default hides low-signal suggestions; strict shows all findings |
| `--include-maintainability` | flag | — | Include maintainability and testing suggestions hidden by the default profile |
| `--timing` | flag | — | Print pipeline timing for discovery, file analysis, framework detection, audits, enrichment, risk scoring, and report finalization |
| `--preset` | `strict\|balanced\|lenient` | — | Apply a threshold preset without editing config |
| `--rule` | rule ID | — | Only show findings for specific rule IDs; repeatable |

`files_discovered` in JSON output means files found after gitignore, `.repopilotignore`, built-in ignores, and `--exclude` filters. `files_analyzed` means analyzed text files; skipped large files, low-signal paths, binary/unreadable files, and files beyond `--max-files` are not included. JSON also includes `files_skipped_low_signal` and `binary_files_skipped`.

With `--workspace`, JSON adds `workspace_coverage` for the root and each package.
It reports analyzed, skipped, unsupported-language, and per-language counts, plus
reasons for low-signal skips, parse failures, unresolved local imports, or package
scan failures. `.repopilotignore` exclusions remain a separate count. Unknown
languages still receive generic file checks; their unsupported count means no
language-specific support profile is registered.

Scan and baseline JSON include `assessment_status`: `assessed` when at least one
file was analyzed and `not-assessed` when none were. A not-assessed scan exits
successfully unless an existing diagnostic or gate fails, but human output does
not claim numeric repository health. Score fields remain present for backward
compatibility and must be interpreted together with `assessment_status`.

Suggested Markdown commands preserve strict visibility as `--profile strict`,
including scans started with the equivalent `--include-maintainability` flag.

### Exit codes

| Code | Meaning |
|------|---------|
| `0` | Success (no gate breach) |
| `1` | The finding gate (`--fail-on` / `--fail-on-priority`) was breached |
| `2` | Invalid command-line arguments or values rejected during CLI parsing |
| `3` | Command execution failure, including malformed configuration, invalid Git references, or runtime/environment errors |

Configuration and Git-reference errors are detected while a command is running,
so they use exit code `3`; invalid flags and CLI values rejected by argument
parsing use exit code `2`.

### Examples

```bash
# Basic scan
repopilot scan .
repopilot scan src/
repopilot scan . --output-style full
repopilot scan . --quiet
repopilot scan . --no-progress
repopilot scan . --max-findings 20
repopilot scan . --max-findings none
repopilot scan . --no-color

# Save report to a file
repopilot scan . --format json --output report.json
repopilot scan . --format markdown --output report.md
repopilot scan . --format html --output report.html
repopilot scan . --format sarif --output repopilot.sarif
repopilot scan . --format markdown --output repopilot-report.md --receipt .repopilot/receipt.json

# Use a custom config
repopilot scan . --config repopilot.toml

# Baseline-aware scan
repopilot scan . --baseline .repopilot/baseline.json

# Fail CI on new high or critical findings
repopilot scan . --baseline .repopilot/baseline.json --fail-on new-high

# Bypass local feedback suppressions
repopilot scan . --ignore-feedback

# Override thresholds at the command line
repopilot scan . --max-file-loc 500 --max-directory-modules 30 --max-directory-depth 8

# Limit scan input
repopilot scan . --exclude generated --exclude fixtures
repopilot scan . --max-file-size 1mb --max-files 1000
repopilot scan . --include-low-signal

# Monorepo scan with less noise
repopilot scan . --workspace --min-severity medium

# Focus on changed files
repopilot scan . --changed
repopilot scan . --since main

# One-shot threshold presets and timing
repopilot scan . --preset strict
repopilot scan . --profile strict
repopilot scan . --verbose
```

Changed scans write local cache files under `.repopilot/cache/` and intentionally
skip repo-level architecture, framework, testing, and coupling rules. Use a full
scan for authoritative repository-wide risk. Changed-scan summaries include
`cache_telemetry` with cache hits, misses, skipped files, changed-file reasons,
per-file cache decisions, and cache timing impact.

---

## `snapshot`

Marks the Git starting point before a person or coding agent begins a change.

```bash
repopilot snapshot --client cli --session-id s-123
# perform the change
repopilot snapshot --transition resume --client cli --session-id s-123
repopilot review --since-snapshot --session-id s-123
repopilot snapshot --transition finish --client cli --session-id s-123
```

Each session record binds the client and session ID to a Git worktree, the
selected `since_session_start` boundary, baseline state, lifecycle status, and
a result reference. Dirty worktrees use a pinned commit of the exact pre-session
tree; edits already present then stay out. Baseline refs include a worktree and
session key, so independent worktrees cannot overwrite them. Snapshot schema 1
files remain readable.

Repeated `start` with the same identity keeps its original boundary.
`resume` checks the worktree and revision history without moving that
boundary. `finish` marks completion and can atomically store a JSON review
result under `.repopilot/results/`. A missing record or a checkout that moved
outside the recorded history returns a recovery action instead of silently
changing scope.

Several sessions can have separate records in one worktree, but Git's diff
cannot identify which session authored each later edit. Their contract marks
that scope as shared. Starting another session while one is active, or starting
in a dirty worktree, marks every active record in that worktree as shared. The
snapshot does not change the index or any branch.

---

## `cache`

Manage RepoPilot's local scan cache.

### Synopsis

```bash
repopilot cache clear [PATH]
```

`cache clear` removes only `.repopilot/cache` for the selected path and succeeds
when the cache directory does not exist.

---

## `review`

Reviews changed files with the default finding profile and repository graph
context. `--scope changed` is the default and omits out-of-diff findings.
Use `--scope full --profile strict` for the previous full-repository audit view.

When coupling data is available, review also shows **blast radius**: files that import changed files and may need extra attention.

For changed JS/TS declarations, review can also show **Symbol impact** with
direct identifier callers and test calls from the observed importer inventory.
This bounded map is informational: it does not alter findings or gates. Its
coverage status lists omitted or unsupported inputs, and unresolved or
ambiguous calls include their reason and observed candidates when available.

By default, review compares the working tree against `HEAD` (staged, unstaged, and untracked changes). Pass `--base` to review a branch range for CI.

Review has two independent gate axes (see [Gates](#gates)): the **finding gate**
(`--fail-on` by severity or `--fail-on-priority` by risk, scoped to in-diff
findings) and the **review-signal gate** (`--fail-on-review definitely`, an
opt-in gate for unsuppressed, gate-eligible definitely-sensitive review signals).
They compose: either one failing exits non-zero.
When the review-signal policy is `none`, human output says
`Review gate: disabled`; passed/failed is reserved for an enabled policy.

Human review output leads with the canonical `Change Proof` verdict (`NOT
ASSESSED`, `BROKEN`, `REVIEW`, or `VERIFIED`). It also reports an evidence class:
`SUPPORTED PROOF` is reserved for a complete supported scope, `SUSPICION`
requires follow-up, and `UNKNOWN` means the property could not be assessed. The
summary includes analyzed, excluded, and unsupported files plus provenance
inputs that are unavailable in the current review record. It follows the
verdict with its meaning, proof policy, scope, reasons, and next action; legacy
merge readiness, the finding CI gate, and the review-signal gate are separate
fields. A review with no changed files is `NOT ASSESSED` and says that no
changed files were available for assessment.
For a compact mapping between `Decision`, Change Proof, CI gates, and legacy
`merge_readiness`, see [Read the review result](commands.md#read-the-review-result).
Review JSON exposes the same evidence class, coverage scope, provenance inputs,
and canonical projection hash in its additive top-level `evidence` object;
review SARIF and MCP projections carry that object as well.

### Synopsis

```
repopilot review [PATH] [OPTIONS]
repopilot r [PATH] [OPTIONS]
```

### Arguments

| Argument | Default | Description |
|----------|---------|-------------|
| `[PATH]` | `.` | Path to project, folder, or file |

### Options

| Flag | Type | Default | Description |
|------|------|---------|-------------|
| `--base` | git ref | — | Base ref for the diff; without this, compares working tree to `HEAD` |
| `--head` | git ref | `HEAD` | Head ref; requires `--base` |
| `--since-snapshot` | flag | — | Review committed and uncommitted work since the last `repopilot snapshot` |
| `--session-id` | string | — | Select one session record; requires `--since-snapshot` |
| `--verify` | check ID | — | Run one configured local verification check; repeat to select more |
| `--explain-signal` | signal ID | — | Explain one signal from this review as JSON; use with `--explain-signal-path` and/or `--explain-signal-line` if the ID repeats |
| `--explain-signal-path` | path | — | Narrow `--explain-signal` to an emitted review path |
| `--explain-signal-line` | line | — | Narrow `--explain-signal` to an emitted line |
| `--scope` | `changed\|full` | `changed` | Analyze changed files or retain full-repository findings |
| `--profile` | `default\|strict` | scope-dependent | Finding visibility; changed defaults to default, full defaults to strict |
| `--format` | `console\|json\|markdown` | `console` | Output format |
| `--detail` | `summary\|findings\|full` | `findings` | Verdict only; bounded changed-file areas/list plus findings; or complete evidence/verification |
| `--max-findings` | integer or `none` | `5` | Limit console finding detail |
| `-o, --output` | path | stdout | Write report to a file instead of stdout |
| `--sarif-output` | path | — | Write secondary review SARIF without a second scan |
| `--record-history` | flag | — | Record this review in the bounded local risk-history ledger |
| `--config` | path | auto-detected | Path to a `repopilot.toml` config file |
| `--baseline` | path | — | Path to a baseline file |
| `--fail-on` | threshold | — | Finding gate by severity/status on **in-diff** findings (see [Gates](#gates)) |
| `--fail-on-priority` | `p0\|p1\|p2\|p3` | — | Finding gate by risk priority on **in-diff** findings; mutually exclusive with `--fail-on` |
| `--fail-on-review` | `none\|definitely` | `none` | Review-signal gate; config peer `[review] fail_on` |
| `--no-progress` | flag | — | Disable progress indicators |
| `--ignore-feedback` | flag | — | Ignore local overlay and legacy feedback calibration |
| `--max-file-loc` | integer | `300` | Maximum non-empty LOC before a file is flagged as large |
| `--max-directory-modules` | integer | `20` | Maximum files per directory before flagging |
| `--max-directory-depth` | integer | `5` | Maximum nesting depth before flagging |
| `--min-severity` | `info\|low\|medium\|high\|critical` | — | Only show findings at or above this severity |
| `--min-confidence` | `low\|medium\|high` | — | Only show findings at or above this confidence |
| `--min-priority` | `p0\|p1\|p2\|p3` | — | Only show findings at or above this risk priority |

### Exit codes

| Code | Meaning |
|------|---------|
| `0` | Success (no threshold breach) |
| `1` | A finding/review gate failed, or selected verification blocked readiness |
| `2` | Invalid CLI/config/user input |
| `3` | Runtime or environment failure |

### Examples

```bash
# Review uncommitted changes (working tree vs HEAD)
repopilot review .

# Review a branch in CI
repopilot review . --base origin/main
repopilot review . --base origin/main --head HEAD
repopilot review . --base origin/main --no-progress

# Save a Markdown review report
repopilot review . --base origin/main --format markdown --output review.md

# Save a self-contained HTML Change Map
repopilot review . --base origin/main --format html --output review.html

# Preserve the previous full-repository strict review
repopilot review . --scope full --profile strict

# Emit machine-readable JSON and SARIF from one review
repopilot review . --format json --output review.json --sarif-output review.sarif

# Baseline-aware CI gate on in-diff findings only
repopilot review . --baseline .repopilot/baseline.json --fail-on new-high
repopilot review . --base origin/main --fail-on-priority p1
repopilot review . --base origin/main --fail-on-review definitely

# Review without local feedback suppressions
repopilot review . --ignore-feedback

# JSON output for downstream tooling
repopilot review . --format json --output review.json

# Focus on high-risk findings only
repopilot review . --min-severity high

# Run only explicitly selected repository checks
repopilot review . --verify unit --verify lint

# Explain one signal after reviewing the current change
repopilot review . --explain-signal SIGNAL_ID

# Compare observed impact with a private, reviewed intent contract
repopilot review . --intent .repopilot/intent.toml --format json
```

### Explicit local verification

Verification commands are repository policy, never call-time shell strings:

```toml
[[verification.checks]]
id = "unit"
role = "test"
program = "cargo"
args = ["test", "--all"]
working_directory = "."
timeout_seconds = 120
max_output_bytes = 65536
paths = ["src/**", "tests/**", "Cargo.toml", "Cargo.lock"]
```

Supported roles are `test`, `build`, `type-check`, and `lint`. A check runs only
when its ID is selected. RepoPilot executes `program` directly with the exact
configured argument vector, clears the child environment except for portability
variables, applies an independent timeout and per-stream output bound, and
redacts captured output before reporting it. This is not an operating-system
sandbox: repository-controlled checks can access the same files as the user.

For `--base/--head` review, verification requires `--head` to resolve to the
current checkout and the checkout to be clean. This prevents a passing command
from being attached to static evidence for different content. A failed,
unavailable, timed-out, cancelled, or revision-changing check is reported first
and then exits with code `1`.
For reused evidence, human output labels the stored duration as
`cached; original run N ms`; it is not the cache lookup duration.

---

## `ai context`

Scans the repository and formats one LLM-ready handoff as structured Markdown for pasting into Claude Code, Cursor, ChatGPT, or another assistant — or for piping to the clipboard.

The handoff bundles a risk summary, tech stack signals, findings grouped by category with evidence snippets, the Context Risk Graph edit order, a prioritized P0–P3 remediation plan, working rules, a verification checklist, and an approximate token count. The standalone `ai plan` and `ai prompt` commands were folded into this single handoff. Pass `--no-task` to drop the agent guidance (task, rules, and verification) and emit fact-only context — the same form the MCP `context` tool returns.

For false-positive work, remember that this handoff is product-facing context.
The default profile may hide low-confidence suggestions; use `scan`/`review` (or
the MCP tools) with `--profile strict` when you need recall validation before
deciding whether a signal should be downgraded, hidden, or kept visible.

`ai context` emits Markdown by default. Pass `--format json` for the canonical
RepoPilot analysis artifact. Schema `3` uses an explicit `artifact` envelope and
the same `FindingRecord` / `DecisionRecord` contract shared by scan, review, MCP,
SARIF, and explain output. Each included finding carries its stable ID,
`occurrence_key`, evidence, risk, recommendation, provenance, and deterministic
verification plan when available.

The artifact is **budget-aware**: findings are ordered by risk and included until
the output reaches `--budget`. `budget` reports requested/approximate tokens and
truncation; `summary` reports total/included/omitted findings, included
verification plans, and remediation-plan cluster counts. `--no-header` and
`--no-task` affect Markdown only; JSON is always fact-only and never mixes in the
stderr token breakdown.

### Synopsis

```
repopilot ai context <PATH> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<PATH>` | Path to project, folder, or file |

### Options

| Flag | Type | Default | Description |
|------|------|---------|-------------|
| `--config` | path | auto-detected | Path to a `repopilot.toml` config file |
| `--focus` | `security\|arch\|architecture\|quality\|framework\|all` | `all` | Limit output to a category |
| `--budget` | `2k\|4k\|8k\|16k` or positive integer | `4k` | Target token budget |
| `-o, --output` | path | stdout | Write output to a file instead of stdout |
| `--format` | `markdown\|json` | `markdown` | Output format: human-readable Markdown, or structured JSON for agents |
| `--no-header` | flag | — | Omit the intro header block |
| `--no-task` | flag | — | Omit the AI task instruction preamble |
| `--show-breakdown` | flag | — | Print a per-section token breakdown to stderr (automatic when stdout is a TTY) |

### Examples

```bash
repopilot ai context .
repopilot ai context . --focus security --budget 2k
repopilot ai context . --output ai-context.md
repopilot ai context . --no-task --output ai-context.md
repopilot ai context . --format json --output ai-context.json
```

---

## `baseline`

Manages the accepted baseline file. Currently exposes one subcommand: [`baseline create`](#baseline-create).

### Synopsis

```
repopilot baseline <SUBCOMMAND>
repopilot bl <SUBCOMMAND>
```

---

## `baseline create`

Runs a full scan and writes all current findings to a baseline file. Future scans with `--baseline` will mark each matching finding as `existing` and flag only genuinely new findings.

By default writes to `.repopilot/baseline.json` and creates the directory if needed. Existing files are not overwritten unless `--force` is passed.

### Synopsis

```
repopilot baseline create <PATH> [OPTIONS]
```

### Arguments

| Argument | Description |
|----------|-------------|
| `<PATH>` | Path to project, folder, or file |

### Options

| Flag | Type | Default | Description |
|------|------|---------|-------------|
| `-o, --output` | path | `.repopilot/baseline.json` | Write baseline to a custom path |
| `--config` | path | — | Path to `repopilot.toml` |
| `--ignore-feedback` | flag | — | Do not apply local `.repopilot/feedback.yml` suppressions |
| `--force` | flag | — | Overwrite an existing baseline file |
| `--profile` | `default`\|`strict` | `default` | Visibility profile the stored baseline is scoped to |
| `--min-severity` | severity | — | Only store findings at or above this severity |
| `--min-priority` | priority | — | Only store findings at or above this risk priority |

Scope `--profile`/`--min-severity`/`--min-priority` to match whatever a later `scan --baseline`/`review --baseline` will pass — a finding one side's filter hides and the other's does not is invisible to the comparison, which is not the same as unchanged.

### Examples

```bash
# Create baseline in the default location
repopilot baseline create . --output .repopilot/baseline.json

# Custom output path
repopilot baseline create . --output ./baseline.json

# Overwrite existing baseline
repopilot baseline create . --output .repopilot/baseline.json --force

# Scope the baseline to the same strict/high-severity view later scans use
repopilot baseline create . --profile strict --min-severity high
```

Treat `.repopilot/baseline.json` as accepted existing debt. Commit or update it
only after intentional review, and include a PR note explaining why the findings
are accepted. Do not update it just to make CI green.

---

## `init`

Writes a `repopilot.toml` with all configurable thresholds at their default values. Edit the file to tune thresholds for your project.

Configuration precedence: CLI flags > `repopilot.toml` > built-in defaults.

### Synopsis

```
repopilot init [OPTIONS]
```

### Options

| Flag | Type | Default | Description |
|------|------|---------|-------------|
| `--force` | flag | — | Overwrite an existing config file |
| `--path` | path | Git root `repopilot.toml` | Explicit config path; relative paths stay relative to the invocation directory |
| `--suggestions-output` | path | — | Write a reviewable TOML suggestion snippet; existing output is preserved unless `--force` is passed |

### Examples

```bash
repopilot init
repopilot init --force
repopilot init --path ./config/repopilot.toml
repopilot init --suggestions-output .repopilot/init-suggestions.toml
repopilot init --github-action
repopilot init --mcp-client claude
repopilot init --mcp-client cursor
repopilot init --mcp-client codex     # also: copilot, gemini, generic
repopilot init --all
```

Bootstrap flags generate RepoPilot-owned files only. Existing files are preserved
unless `--force` is passed. MCP bootstrap output is written under
`.repopilot/bootstrap/`; RepoPilot does not modify external client settings automatically.
When invoked below a Git worktree root, the default config, Action workflow, and
MCP bootstrap are created at that root. Outside Git they remain rooted at the
current directory.

After bootstrap, `init` reports the CLI version and executable, detected Git
root or current-directory fallback, config parse/check status, baseline status,
and any repository MCP bootstrap files. An MCP bootstrap is only a local
example: `init` does not register it in a client or test a live connection.

Hook trust is shown separately because it belongs to the agent client and is
not available to this CLI. In Codex, use `/hooks` to review, trust, or disable
hooks; newly changed non-managed definitions are skipped until trusted. In
Claude Code, handle project/plugin trust in the client and use `/status` to see
active settings sources. Installing a plugin or finding its files does not
prove that its hooks are trusted. See official docs for the
[Codex hook review](https://developers.openai.com/codex/hooks), [Claude Code plugin security](https://code.claude.com/docs/en/plugins/security), and [Claude Code settings](https://code.claude.com/docs/en/settings).

After the bootstrap steps, `init` reports the detected stack, declared
verification commands, and critical-path candidates such as existing workflow,
authentication, migration, or deployment directories. These are deterministic
proposals only: commands are not run and existing config is not overwritten.
Each proposal includes a source marker for the file, directory, or declared
script that triggered it. A source marker explains the suggestion; it is not
proof that the check passes or that the path is exhaustive.

---

## `mcp`

Runs a local Model Context Protocol (MCP) server over stdio so AI agents can call RepoPilot as a tool. It speaks JSON-RPC 2.0 on stdin/stdout and is launched by the MCP client, not run interactively. RepoPilot does not upload source or call an AI service; each tool runs local analysis. By default, MCP review does not run configured verification checks. A client may explicitly select configured check IDs through `repopilot_review_change.verify`; these commands run on the host with its filesystem and network permissions, and RepoPilot does not sandbox them. See the [security model](security.md#explicit-verification-commands).

See [docs/mcp.md](mcp.md) for the tool catalog, schemas, and agent registration.

### Synopsis

```
repopilot mcp [--root PATH]
```

### Tools

| Tool | Description |
|------|-------------|
| `repopilot_review_change` | Changed/full review with findings, tiered signals, blast radius, JS/TS symbol impact, and gate result |
| `repopilot_scan` | Full repository audit as a JSON report |
| `repopilot_context` | Budgeted, AI-ready Markdown brief (optional `focus`, `budget`) |
| `repopilot_explain_file` | How one file is classified and which rules and signals apply |
| `repopilot_explain_finding` | Replay a file-scoped finding by stable ID and optional evidence occurrence |
| `repopilot_explain_review_signal` | Explain a stored review signal by stable ID |

### Examples

```bash
# Generate a client-neutral MCP configuration example
repopilot init --mcp-client generic

# Manual smoke test (list the available tools)
printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"tools/list"}' | repopilot mcp --root .
```

---

## Gates

RepoPilot has two independent gate axes. Each can exit the process with code `1`;
they compose, so a build fails if **either** trips.

| Gate | Flags | Acts on | Available in |
|------|-------|---------|--------------|
| **Finding gate** | `--fail-on` (severity/status) **or** `--fail-on-priority` (risk) | Rule findings | `scan`, `review` |
| **Review-signal gate** | `--fail-on-review` / config `[review] fail_on` | Review signals (behavioral/boundary/taint) | `review` |

- The two finding-gate flags are **mutually exclusive** — pick severity *or*
  priority, not both. On `review` the finding gate evaluates only **in-diff**
  findings; on `scan` it evaluates the whole report.
- The review-signal gate is a **different axis** from the finding gate: despite
  the similar name, the config key `[review] fail_on` (`none`/`definitely`) is the
  peer of `--fail-on-review`, **not** of `--fail-on`. `definitely` fails on
  unsuppressed, gate-eligible definitely-sensitive review signals.

### Finding-gate thresholds

The `--fail-on` flag accepts the following values:

| Value | Meaning |
|-------|---------|
| `new-low` | Fail when any **new** low, medium, high, or critical finding exists |
| `new-medium` | Fail when any **new** medium, high, or critical finding exists |
| `new-high` | Fail when any **new** high or critical finding exists |
| `new-critical` | Fail when any **new** critical finding exists |
| `low` | Fail when any finding of low severity or higher exists |
| `medium` | Fail when any finding of medium severity or higher exists |
| `high` | Fail when any finding of high severity or higher exists |
| `critical` | Fail when any critical finding exists |

`new-*` thresholds require a `--baseline` to distinguish new from existing findings. Without a baseline, all current findings are treated as new.

`--fail-on-priority` accepts `p0`, `p1`, `p2`, or `p3` and fails on any finding at
or above that risk priority.

The `--min-severity` flag filters rendered findings before gate evaluation, and is not itself a gate. Use it when a local report is too noisy, for example `--min-severity high` during fast review or `--workspace --min-severity medium` in monorepos.

---

## Output formats

| Format | Available in | Best for |
|--------|-------------|----------|
| `console` | `scan`, `review` | Versioned terminal report with risk summary, top risk clusters, and grouped findings |
| `json` | `scan`, `review` | Machine consumption, piping to scripts |
| `markdown` | `scan`, `review` | Versioned human-readable report with top rules and findings index |
| `html` | `scan`, `review` | Standalone local report; review HTML adds the Proof Card and contract/consumer Change Map |
| `sarif` | `scan` | GitHub Code Scanning, CI security tooling |

See [docs/integrations/github-code-scanning.md](integrations/github-code-scanning.md) for the SARIF upload workflow.
