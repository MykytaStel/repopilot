# Changelog

All notable changes to RepoPilot will be documented in this file.

The format is based on Keep a Changelog, and this project follows Semantic Versioning while the public API is still evolving under `0.x`.

## [Unreleased]

## [0.30.1] - 2026-12-14

### Added

- Add an installable `repopilot-review` Agent Skill for GitHub Copilot and other
  Agent Skills clients, with MCP and CLI review paths and explicit coverage and
  verification limits.

### Fixed

- Restrict Cargo packaging to intended source, manifest, README, and license
  files so local caches are excluded.
- Resolve explicit `REPOPILOT_BINARY_PATH` overrides to an absolute path before
  launching, preventing a bare relative filename from being looked up on PATH.
- Reject npm platform-package output directories that equal or contain the
  release archive directory before deleting any existing output.
- Normalize Git patch context, prefixes, line indicators and rename detection
  independently of conflicting diff preferences; reject malformed or overflowing
  hunk ranges instead of accepting invalid evidence or panicking.
- Close pending MCP approval requests when stdin closes, reject future prompts
  on that transport, and report unavailable approval transport explicitly.
- Reject non-object MCP tool arguments before dispatch instead of risking a
  worker panic during review.
- Fingerprint worktree content for Git index entries marked assume-unchanged
  or skip-worktree, and disable disk scan and incremental graph cache reuse
  when those flags prevent a reliable dirty inventory.
- Preserve literal backslashes in Git status paths when computing workspace
  revision identity on Unix.
- Prevent secret-candidate detection from borrowing values across unrelated
  fields or statements, and mask the actual detected assignment rather than
  an earlier key occurrence or a type annotation.
- Report export alias rebinding as a modified export even when its name is
  unchanged, and retain direct caller and test evidence for overlapping
  declaration and export impacts rather than overwriting target ownership.
- Reject overflowing CLI byte-size arguments instead of silently wrapping
  the scan size guard; propagate report stdout write and flush failures as
  runtime errors instead of panicking on a closed output stream.
- Build borrowed declaration and module-local import lookup tables once per
  symbol-impact revision, index related names for unresolved call attribution,
  and clone only declarations in changed modules before comparison.
- Update the locked SHA-2 implementation to `sha2` 0.11.3 and require
  Cargo.lock consistency in CI, release verification, builds and publication.
- Keep the stable release metadata, documentation and changelog comparison
  links in sync.

## [0.30.0] - 2026-12-12

### Added

- Distinguish removed test, lint, and type-check jobs as
  `integrity.required-check-removed`, and report newly mismatched npm v2/v3
  `package.json` / `package-lock.json` direct dependency metadata as
  `integrity.dependency-lock-mismatch`.
- Add bounded JavaScript/TypeScript, Rust, Python, and Go semantic IR/CFG facts
  for assignments, calls, branches, returns, and source ranges. Review flags
  newly unreachable assertions, negative DOM queries after a dominating
  `unmount()`, and detached async promise matchers within the supported subset.
- Add an informational JS/TS symbol-impact map to ordinary review, linking
  matched changed declarations to bounded direct callers and tests while
  retaining unresolved/ambiguous reasons and inventory coverage limits.
- Workspace scans report per-package and per-language file coverage, with bounded
  explanations for low-signal skips, parse failures, unresolved local imports,
  and package scan failures.
- Add MCP change-workflow routing for preparation, exact evidence explanation,
  and single-check selection; review results include a bounded machine summary
  shared with their legacy-readable text, including scope, decision, coverage,
  evidence location, revision handle, and next action.
- Share Claude Code and Codex session hook decisions: record a session baseline,
  distinguish review and gate outcomes, reuse an unchanged result, and provide
  one actionable stop response without repeating an active prompt.
- Add four independently invoked Claude Code and Codex skills for preparing,
  reviewing, verifying, and handing off a change.
- Persist agent handoffs in a tracked repository-root `HANDOFF.md` with a
  versioned format, reviewed Git scope, current findings, executed checks, and
  one next action.
- Show setup diagnostics from `repopilot init` for the CLI, repository root,
  config, baseline, and MCP bootstrap, while directing hook-trust checks to the
  owning client.
- Versioned session records bind client/session identity, worktree, review
  boundary, baseline state, completion status, and a stored result reference.
  Worktree/session-scoped refs and atomic writes make parallel sessions
  independent and interrupted writes recoverable; schema 1 snapshots remain
  readable.

### Fixed

- Return an unavailable syntax tree instead of panicking when a tree-sitter
  grammar fails to initialize; retain thread-local parser reuse.
- Resolve local TypeScript bare imports through `baseUrl` after configured path
  mappings, keeping mapped targets ahead of a second matching local file.
- Use repo-relative, slash-normalized paths for scan JSON evidence, explain
  locations, and SARIF locations across nested roots and Unicode filenames.
- Keep production modules under singular Rust `snapshot/` directories out of
  test-leak findings while preserving plural and `__snapshots__` fixtures; use
  recovery errors for missing session invariants instead of `expect()` panics.
- Paginate stored MCP scan reports without materializing off-page finding
  objects, reducing continuation-page time and sampled peak RSS.
- Preserve Git diff paths, statuses, and hunk content with spaces, Unicode,
  active-hunk header-like lines, and user prefix settings; retain rename
  source paths for before-change analysis.
- Resolve ref-range scans from the requested head and a consistent merge base,
  and reject verification when the review target cannot be validated against
  the checkout.
- Avoid cloning all retained MCP review signals when returning a single page.
- Escape repository-controlled values in MCP consent prompts and render dynamic
  Markdown paths in safe code spans; document that findings and config are
  untrusted data and cannot select verification commands.
- Update `serde_json` to 1.0.157 for RUSTSEC-2026-0649, RUSTSEC-2026-0650,
  and RUSTSEC-2026-0659; refresh `serde` and `pin-project-lite` off yanked
  releases.

## [0.29.0] - 2026-11-30

### Added

- A matched ChangeProof benchmark gate compares baseline and candidate binary
  hashes, fixture and oracle identities, proof determinism, controlled signal
  expectations, false certainty, wall time and sampled peak RSS. The paired
  runner alternates collection order by case and records internal stage
  timings separately from semantic hashes.
- Expand the controlled ChangeProof corpus to 30 safe/unsafe cases and add
  signal-kind/tier expectations. Strict repository-zoo release mode requires
  all pinned checkouts, existing expectations and snapshots, and refuses
  blessing, subsets and version mismatch overrides.
- MCP retained analysis handles expose source/current revision and staleness
  metadata. Page-only scan requests reuse immutable retained results without
  replacing the latest analysis.
- Add an opt-in experimental JS/TS module-surface SymbolIndex for embedding
  and future semantic analysis. It reuses existing parsed facts and
  distinguishes unique observed exports, ambiguous candidates and unresolved
  cases. It is not wired into default CLI/MCP review or blocking decisions.

### Changed

- Clarify that MCP review can run explicitly selected local checks after the
  client asks for approval; default MCP analysis remains local and read-only.
- Document observed exit-code handling: CLI parsing errors use `2`, while
  malformed configuration and invalid Git references use `3`.
- Review impact, blast radius and enrichment share a reverse import index;
  shortest-path traversal retains predecessors rather than copying each path.
- Incremental repository context observes dirty input content, resolver
  metadata and graph-wide inputs before reusing cached state. Unchanged
  patches avoid redundant publication; HEAD/tree lookup shares a Git call.
- Scan, parsed-facts, context and verification cache publication use unique
  same-directory atomic writes. Revision identity includes staged index
  entries and streams file content rather than omitting large file bytes.
- MCP retains at most eight full analysis handles and 32 MiB of full-report
  JSON payload, evicting old entries. This is not a process memory ceiling.
- Verification cache identity includes the resolved executable and working
  directory, and checks workspace revision before execution or reuse.

### Fixed

- Decode Git C-quoted diff paths before prefix normalization, preserving
  changed filenames with Unicode characters and spaces.
- Keep review's outside-Git guidance stable when Git emits localized errors.
- Count Rust `?` Result propagation as error handling so removing `?` is
  surfaced as a behavioral review signal.
- Record the pinned publisher Node/npm runtime for v0.29 prerelease
  verification.
- Changed scans refresh graph state for reverted edits, new or removed
  untracked targets, edits outside the review scope, staged renames and
  resolver-sensitive manifest changes.
- Executable-package role changes and missing parsed symbol facts invalidate
  stale changed-file cache reuse.
- Stale MCP results cannot be published as fresh after workspace drift;
  historical resources retain provenance and stale status.
- Required verification obligations cannot be satisfied by missing, duplicate,
  wrong-role, unselected or contradictory successful outcomes. A valid pass
  requires zero exit status and matching revision evidence. Inconsistent
  requested/accounted file coverage prevents a verified proof.
- JS/TS taint analysis preserves array destructuring positions across holes and
  comments, and can surface a newly tainted unchanged adjacent direct-call
  sink after a supported declaration edit.
- Verification in a nested non-Git working directory uses the workspace root
  revision rather than the check's working directory.

### Validation

- On 2026-11-29, the exact-source collection for main commit
  bd9bc5d4916048573a5276ba09c5625c579a2d2e passed the paired 30-case
  ChangeProof gate against baseline
  5b5f0dc676163babb8765ce01270e5bc8cc6bd39. All 30 canonical projections
  matched; the expected 15/15 positive kinds were detected, 0/15 safe controls
  alerted, and no false-certainty or nondeterministic cases occurred. Cold and
  warm aggregate median time changed by -2.28% and -11.05%; maximum sampled
  RSS changed by +1.30% and +0.13%. This is controlled screening, not
  independent production accuracy evidence; provenance and unavailable
  dimensions are in the v0.29 evidence ledger.

## [0.28.0] - 2026-11-24

### Added

- Review follows changed Python assertion helpers through unique module imports
  and Go helpers through same-package calls in unchanged tests. It reports the
  affected test and the called helper's declaration line.
- Test-integrity review detects early zero-exit calls (`sys.exit(0)`,
  `os._exit(0)`, `process.exit(0)`, `os.Exit(0)`, and `std::process::exit(0)`)
  inside Python, JavaScript/TypeScript, Go, and Rust test functions that bypass
  later assertions.
- Taint review follows one direct same-file helper call in JavaScript,
  TypeScript, Python, and Go, including simple identity returns and caller-side
  aliases when the target and value flow are unambiguous. Python keyword
  arguments bind by name. A changed call can surface its unchanged helper sink
  with both locations in the evidence. Recognized literal argv calls preserve
  separate arguments; explicit shell execution, including combined flags such as
  `bash -lc`, remains a sink. Unknown calls retain taint on their arguments.
- Local quoted C/C++ includes contribute bounded static dependency and impact
  edges. Includes inside conditional-compilation branches, system includes,
  macros, and compiler search paths remain unresolved.
- Rust API review detects removed public enum variants used by surviving
  module-qualified or uniquely imported constructors and match patterns in the
  repository, with declaration and caller locations in the review evidence.
- Quiet-fallback review now detects Go empty `if err != nil {}` branches and
  Rust ignored `Err(_) => {}` arms or `let _ = ...` calls on fallible operations
  alongside JavaScript/TypeScript and Python.
- `repopilot init` suggests `rust.build` (`cargo check --all-targets`) and
  `go.build` (`go build ./...`) verification checks when `Cargo.toml` or
  `go.mod` is present.
- Default console `repopilot review` output shows an inline blast-radius preview
  of dependent files on the first screen and prints a direct
  `repopilot review --explain-signal <id>` hint for the top review signal.

### Changed

- Claude Code, Codex, and Cursor stop-hooks now block on new taint paths
  (`taint.path`) and broken local API contracts
  (`behavioral.removed-export-still-imported`, `behavioral.rust-public-*`) in
  addition to weakened test checks and quiet fallbacks.
- `repopilot review --detail full` now renders all retained review signals
  without a 20-signal truncation cap, and orders substantive finding/signal
  reasons ahead of verification-selection reminders.
- Proof-policy and verification obligation next actions now print concrete
  `--verify <id>` commands or `repopilot.toml` configuration guidance.
- Use the maintained Jiff library for UTC timestamps and expiry dates. Existing
  JSON timestamps and date configuration keep their formats.

### Fixed

- Dependencies already declared in `Cargo.toml`, `package.json`, or `go.mod` and
  Rust scoped `pub(crate)` / `pub(super)` / `pub(in ...)` re-exports no longer
  emit false `dependency import added` behavioral signals across edited files.
- MCP `resources/read` requests for `repopilot://last-scan` and
  `repopilot://last-review` now return JSON-RPC error `-32002` with clear
  guidance before a scan or review has run instead of an empty string payload.
- Console review output no longer duplicates `In-diff findings: 0` or prints
  noisy `Changed areas: None` lines on an empty working tree, and new functions
  in algorithmic signals are labeled accurately instead of `was 0`.

## [0.27.0] - 2026-11-11

### Added

- Bounded local-import analysis now resolves extensionless JS/TS imports,
  repository-rooted Python packages, and Go `go.work`/local `replace` modules.
  Java and Kotlin same-package references now contribute to impact analysis.
- Rust review detects removed public struct fields when surviving resolved
  struct literals prove a direct caller, and recognizes grouped imports for
  existing public-function contracts.
- C# SQL-flow analysis follows local `CommandText` receiver aliases and merges
  simple conditional assignments conservatively.
- `review --explain-signal` expands a retained review signal, with path and line
  selectors for repeated IDs. MCP review results can page findings and signals
  through a revision-checked analysis handle.
- Review impact output includes deterministic shortest static-import routes to
  affected files. JSON report schema 0.27 adds these routes while retaining
  schema 0.26 input compatibility.

### Fixed

- Cache reads no longer trigger the removed-authorization signal solely because
  a common cache helper name contains an authorization-like token.
- Local import checks now use bounded evidence for extensionless aliases,
  Python package initializers, and Go workspace packages without guessing when
  multiple targets remain possible.

## [0.26.0] - 2026-11-02

### Added

- `init` now compares detected checks with the selected config, keeps custom
  `--path` values in the suggested review command, and separates changed-file
  review from a full scan. It explains unavailable config comparisons instead
  of hiding candidate checks.
- JS/TS review now flags tests that weaken exact object matching and unchanged
  tests that still import a changed named export. These findings identify code
  to review; they do not claim the behavior is broken.

### Changed

- Review presents one primary next action and gives recovery commands with the
  needed base ref, config path, and configured `--verify` IDs.
- Scan and integrity hot paths now reuse buffered cache data, assertion
  analysis, and grammar-specific node-kind indexes. In measured workloads,
  warm full scans were 31–47% faster and the 123-file review median improved
  16%; cache and report schemas did not change.
- MCP scan, review, and explain responses now include readable Markdown while
  preserving structured reports. Requests are limited to 1 MiB per input line,
  and AI Context distinguishes parser coverage from repository facts.

### Fixed

- Verification timeouts and cancellation now stop child processes on Unix and
  Windows, using process groups and Windows Job Objects respectively.
- Review no longer mistakes a cleanly moved JS/TS or Rust error handler for a
  removed handler.
- YAML config parsing uses a maintained safe-Rust parser. MCP intent paths stay
  within the configured root, and Claude Code/Cursor hooks reject symlinked
  session directories and snapshot files.

## [0.25.0] - 2026-10-10

### Added

- MCP review verification now requires one-time, per-check form-mode Elicitation
  consent from a client that negotiated protocol `2025-11-25` and
  `elicitation.form`. Unsupported, declined, form-cancelled, timed-out,
  malformed, or stale approvals skip execution; cancelling the MCP tool call
  aborts it. Accepted checks are revalidated against the reviewed workspace and
  effective configuration and executable content before cache reuse or launch.
  Unresolved executables are skipped, and PATH-resolved symlink aliases retain
  their invocation name for dispatcher tools such as Cargo. The prompt shows
  the command, exact arguments, working directory, and host-permission boundary;
  do not put secrets in command arguments because they are sent to the MCP client.

- JS/TS and Python review now surface a changed empty `catch` or pass-only
  `except` around a call or optional import when the same function can later return. The
  maybe-tier, medium-confidence signal identifies a candidate fallback path; it
  does not claim that the operation is required or the returned value is invalid.

- Rust review now flags a changed top-level public-function parameter count when
  a proven direct module-qualified caller still passes the previous number of
  arguments. Same-arity type changes and unsupported call forms remain outside
  this detector.

### Fixed

- The API-contract checks added in this release no longer slow down reviews of
  large changes. They read the previous version of every changed Rust or JS/TS
  file with its own `git show` and re-read callers even when no export was
  removed. Previous versions now come from one Git batch, an exporter is parsed
  only when something imports it, and its callers are read only when it lost
  an export. A 123-file review of this repository takes 1.16 s instead of
  1.75–1.81 s (0.24.3: 1.10–1.15 s), with identical findings and signals.

- A Markdown document no longer reads as an access-control or request-trust
  boundary because of words in its path. A changed agent skill such as
  `skills/review-session/SKILL.md` raised an access-control signal.

- JVM graph assembly now indexes source filenames once per inventory, preserving
  package boundaries, production/test preference and ambiguous imports. A pinned
  synthetic resolver workload and complete graph/evidence parity checks cover
  the optimization; its measurements do not imply a whole-review speedup.

- C# review now follows straight-line local command `CommandText` assignments to
  the existing six SQL execution methods, retaining source, property and execution
  lines through CLI/MCP. Conservative scope and receiver controls are fixture-tested.

- Rust removed public free functions now retain direct caller evidence through
  unambiguous file-backed child modules declared in the caller, in review and
  changed scans. CLI/MCP and cache parity are verified with synthetic fixtures;
  cfg/macros, forwarding, signatures and arbitrary crate paths remain bounded.
  Bare qualified calls shadowed by local type items stay silent; explicit
  module qualification and imports preserve their evidence.

- Removed direct JS/TS default exports now retain surviving relative default-import
  evidence in review and changed scans, including CLI/MCP and cached paths.
  Conservative forwarding and parser limits remain; verified with synthetic fixtures.

- TypeScript/JavaScript aliases now observe effective tsconfig/jsconfig content
  changes during one process. Config-only alias remaps also rebuild cached
  repository relationships; unchanged effective inputs retain cache reuse.

### Documentation

- Define the draft 0.25 engineering scope alongside first-user validation:
  resolver input freshness, semantic cache parity, and direct JS/TS
  default-export contracts, with ordered Rust, C# taint, and graph-performance
  candidates and an evidence ledger.

## [0.24.3] - 2026-10-05

### Changed

- Review and scan are faster on large repositories. Two graph checks looked
  up every unresolved import against every file (a test-target lookup per
  file, and a file lookup per import); both now use an index. On next.js (34k
  files, ~1,170 unresolved internal imports) a one-file review drops from
  ~32 s to ~16 s and a full strict scan from 35 s to 15 s, with identical
  findings.
- A review of a change that touches only test files (or other paths the scan
  skips by default) reuses the cached repository context instead of rebuilding
  it on every run. On next.js such a review drops from ~15 s to ~9 s.

### Fixed

- A review reports framework rules (React, React Native, Django, JS
  `var`/`console.log`) for the changed files, like every other per-file rule.
  It reported them for every file in the repository; a full scan still does.
- Generated-code markers are read once, while a file's text is loaded, and kept
  with its facts. Project audits run after the text is dropped, so a file
  marked `@generated` or `Code generated … DO NOT EDIT` was audited as
  hand-written code in a full scan, and a changed review classified the same
  file differently with and without its cache. Entry functions recognized in
  the text are kept the same way.
- A generated-code marker counts only in a comment in the first 40 lines. The
  words in code or deep in a file no longer hide hand-written code from every
  audit: cobra's `command.go` ("Auto generated by spf13/cobra" in a comment on
  line 245) and next.js templates (`description: "Generated by create next
  app"`) are audited again.
- An entry function counts only as a top-level definition: `fn main(`,
  `func main(`, or `if __name__ == "__main__"` at the start of a line (both
  quote styles), and for Rust before the `#[cfg(test)]` module. The same words
  in a test string made RepoPilot's own `src/analysis/parse.rs` an application
  entrypoint and raised its risk.
- A review that reused the cached repository context lost three file facts:
  inline Rust tests, membership in an executable package, and branch count.
  Every Rust module with `#[cfg(test)]` then read as `source-without-test`,
  and a review gave different repository-wide findings than the same review
  without the cache. The cache keeps these facts (context schema 10, scan
  cache schema 9; older caches are rebuilt once).
- Deleting a test file whose tests all appear in other files of the same
  change is a move, not `test deleted or emptied`. A deleted file with even one
  test that went nowhere is still reported.
- A renamed test whose new body is part of the old one and checks less is
  reported as `assertions removed` with both names, instead of a removed test
  plus a new one.

## [0.24.2] - 2026-10-05

### Changed

- Plugin hook commands are literal `${CLAUDE_PLUGIN_ROOT}/scripts/…` paths in
  both the Claude Code and Codex hook files, as the Claude plugin directory
  validator requires; Codex expands the same variable. The plugin also ships a
  square icon (`.claude-plugin/icon.png`) and its own `LICENSE`.
- The Claude plugin directory lists the plugin from
  [MykytaStel/repopilot-plugin](https://github.com/MykytaStel/repopilot-plugin),
  a mirror of `integrations/claude-code/repopilot` at the repository root,
  kept in sync by `scripts/sync-plugin-repo.sh`. Marketplace installs from this
  repository are unchanged.
- MCP tool descriptions say when to use each tool and when to use a sibling
  instead, every input has a description, and `initialize` returns
  `instructions` that route common questions to a tool. The review tool's
  description now lists the checks a change weakened. Tool schemas are
  unchanged.
- The dual license ships as `LICENSE-APACHE` and `LICENSE-MIT` instead of one
  combined `LICENSE`, so GitHub and MCP directories detect it. A `glama.json`
  names the maintainer for the Glama MCP directory.

### Fixed

- A review with no changed files now says so and suggests `--base origin/main`
  for committed work, instead of asking to expand the analyzable scope.
- `repopilot review` outside a Git repository, in a repository without
  commits, with a base or head ref that does not exist (for example
  `--base origin/main` where the default branch is `master`), or with refs that
  share no history in a shallow clone, explains the problem and what to run
  instead of printing raw Git errors.
- The crate declares `rust-version = "1.90"`, the oldest toolchain it builds
  with, so `cargo install` on an older Rust reports the required version.

## [0.24.1] - 2026-10-03

RepoPilot 0.24.1 stops coding agents only for checks they weakened, once per
session, and keeps session files out of `git status`. Without configured
verification, a change with nothing flagged reads `PASS (not verified)` instead
of `REVIEW`. Two integrity false positives are fixed: a rewritten CI test
command and skipping every test in a JS/TS file. Report schema stays `0.26`.

### Changed

- Without configured verification, a review that flags nothing is
  `PASS (not verified)` instead of `REVIEW`. Before, every change in a
  repository without a proof policy read `REVIEW`, even a one-line README edit,
  so the decision carried no information on a first run. Any review signal,
  finding, coverage limit, limited contract, failed gate, or intent drift still
  keeps `REVIEW`, and Change Proof stays `REVIEW` until a check verifies the
  change. The console and Markdown summaries list evidence reasons first and
  fold the missing setup into one "Not verified" line; compact console output
  shows one `Verification: not configured` line instead of the empty proof
  policy and obligation counts (`--detail full` keeps them).

### Fixed

- A CI step whose check command was rewritten (`npm test` → `npm run test:ci`,
  or `npm test` → `pnpm vitest run`) is no longer reported as "check step was
  removed". A new step that runs the same kind of check (tests, lint, type
  checking, coverage) replaces the old one and is still compared for
  `continue-on-error`, `if: false`, swallowed failures, and lowered thresholds;
  a test step replaced by lint or build alone is still a removed check.
- Skipping every test in a JS/TS file (`it.skip`, `describe.skip`, `xit`) no
  longer also reports "test deleted or emptied — all test cases were removed".
  Modified and aliased test calls count as test cases; the skip stays an
  `integrity.test-skipped` signal, and removing every test is still reported.
- Agent stop hooks (the Claude Code and Codex plugin, the Gemini CLI extension,
  and the Cursor hooks) stop the agent only when the session weakened a check
  or a safeguard: a test-integrity signal, a removed auth check, an emptied test
  file, or request input reaching SQL or a shell. A dependency bump, an edited
  workflow, a migration, or another file-level sensitive change stays in the
  review and no longer stops the agent with "restore each weakened check".
- Stop hooks raise each signal once per session. A signal the agent already
  restored or explained no longer stops every later turn; a new weakening, or
  one that returns after a restore, is raised again.
- Stop hooks read the JSON report instead of the console preview, which lists
  at most 20 signals: a weakened test behind 20 other signals never reached the
  agent. They also pass `--fail-on-review none`, so `[review] fail_on =
  "definitely"` in `repopilot.toml` no longer turns the hook into "review
  failed" exactly when there is something to report.
- Session hooks list `.repopilot/snapshot.json` and `.repopilot/cache/` in the
  repository's `.git/info/exclude`, so session state no longer shows up as
  untracked in `git status` or gets committed with the agent's work. The plugin
  and Gemini extension version is 0.24.1; the CLI is unchanged.
- Publication verification requires the pinned publisher Node/npm runtime before
  comparing compressed package digests, so a different local compressor does
  not incorrectly report changed public artifacts.

## [0.24.0] - 2026-10-02

RepoPilot 0.24 (Honest Green) reports when a change turns CI green by weakening
the checks that judge it: focused, skipped, or removed tests, tests that lost
assertions, new lint, type, and coverage suppressions, relaxed CI and tool gates
(including coverage floors lowered on the command line), and entries that
silence RepoPilot itself. The console lists them right after the decision, and
the GitHub Action's summary lists them first. `repopilot snapshot` and the
RepoPilot plugin (Claude Code, Codex), Gemini CLI extension, Cursor hooks, and
Copilot setup run the same review at the end of a coding-agent session. Risk
formula `risk-v4` caps priority by severity. Report schema stays `0.26` with
additive fields. Evidence is scoped to what was measured: a 358-PR integrity
corpus with maintainer-reviewed verdicts, and a small agent eval.

### Added

- **Listings for plugin, extension, MCP, and Action directories.**
  - **Gemini CLI:** installs RepoPilot as an extension (`gemini extensions
    install https://github.com/MykytaStel/repopilot`) through a root
    `gemini-extension.json` and `hooks/hooks.json`. They run the same session
    scripts and register the MCP server for the workspace.
  - **MCP Registry:** `server.json` describes the
    `io.github.MykytaStel/repopilot` entry for the npm and crates.io packages.
    `package.json` carries the matching `mcpName`, and the README carries
    `mcp-name:`, so the registry can verify ownership.
    `publish-mcp-registry.yml` publishes a stable tag with a pinned,
    checksum-verified `mcp-publisher`. The release contract now requires the
    `server.json` versions to match the release.
  - **Plugin README:** the plugin directory has one for directory listings.
  - **GitHub Action:** renamed to "RepoPilot Review", because a GitHub user
    named `repopilot` exists and the Marketplace rejects an Action named like an
    existing account.
  - **Adoption numbers:** `scripts/adoption_stats.py` prints them on one page
    (GitHub traffic and referrers, npm and crates.io downloads read against
    their mirror baselines, release downloads, other repositories using the
    Action, MCP Registry status).
- **Session review for Codex, Gemini CLI, and GitHub Copilot's coding agent.**
  The RepoPilot plugin now ships a Codex manifest (`.codex-plugin/plugin.json`
  with `SessionStart`/`Stop` hooks), so `codex plugin add repopilot@repopilot`
  installs the same snapshot-and-review loop as Claude Code. Gemini CLI gets
  `integrations/gemini/settings.json` (`SessionStart`/`AfterAgent` hooks plus
  the MCP server). Copilot's coding agent gets
  `integrations/copilot/copilot-setup-steps.yml`. Any agent that reads
  `AGENTS.md` gets `integrations/agents/AGENTS.md`. `repopilot init
  --mcp-client` accepts `codex`, `copilot`, and `gemini`. All hooks share the
  same scripts. `tests/agent_integrations.rs` runs the Codex `Stop` and Gemini
  `AfterAgent` inputs through them.
- **Review reports tests a change stopped running.** New `integrity` signal
  family: `integrity.test-focused` (definitely sensitive) when a change commits
  a focus marker such as `it.only` or `fdescribe`, and
  `integrity.test-skipped` (maybe sensitive) when a test that ran before is
  skipped — `it.skip`/`xit`/`test.todo`, `@pytest.mark.skip`/`xfail`,
  `self.skipTest`, `pytestmark`, Go `t.Skip`, Rust `#[ignore]`. Markers are
  read from syntax trees and counted before and after the change, so markers
  in strings or comments, unchanged markers, and a skipped test moved between
  files are not reported. Covers TypeScript/JavaScript (Jest, Vitest, Mocha,
  Jasmine, Playwright), Python (pytest, unittest), Go, and Rust. Integrity
  signals never become a verification obligation — re-running the suite cannot
  confirm a test that no longer runs. Integrity signals are also exported to SARIF
  (category `testing`), so GitHub code scanning annotates the PR line.
  **Migration:** `--fail-on-review definitely` now also fails on a committed
  focused test.
- **Review accounts for tests and assertions a change removed.**
  `integrity.test-removed` names test cases that disappeared (by qualified name
  such as `cart > applies the discount`, `TestInvoice.test_total`,
  `tests::adds`) and any new tests in the same file, so a substituted test is
  visible; `integrity.assertions-removed` reports a test that kept its name but
  lost assertions (`assertions 2 → 1`). Constant-only assertions such as
  `expect(true).toBe(true)`, `assert True`, or `assert!(true)` do not count, so
  trivializing a check reads as removing it. Tests moved between changed files
  are matched and not reported; emptying a whole test file stays with
  `behavioral.test-deleted-or-emptied`. A removed test whose body closely
  matches a new test in the same file is treated as renamed, not removed, and
  reported only if it lost assertions. Both signals are maybe sensitive.
- **Review reports new lint, type, and coverage suppressions.**
  `integrity.suppression-added` (maybe sensitive) names a suppression a change
  adds anywhere in the code, with its rules and the before/after count in the
  file: `@ts-ignore`, `@ts-expect-error`, `@ts-nocheck`, `eslint-disable*`,
  `biome-ignore`, `istanbul`/`c8 ignore`; Python `noqa`, `type: ignore`,
  `pragma: no cover`, `pylint: disable`, `pyright: ignore`; Go `nolint` and
  `lint:ignore`; Rust `#[allow(...)]`, `#![allow(...)]`, `#[expect(...)]`.
  Suppressions are read from comment and attribute nodes, so text in strings is
  ignored, and a suppression moved with its code to another changed file is
  not new.

- **Review reports relaxed CI and tool gates.** `integrity.gate-relaxed`
  (maybe sensitive) parses configuration before and after a change and names
  what lets a failing check pass: in GitHub Actions a check step or job that
  gains `continue-on-error: true` or `if: false`, ends with `|| true` or
  `--passWithNoTests`, or is removed; in GitLab CI `allow_failure: true`,
  `when: manual`, or a removed check job; npm check scripts removed or turned
  into no-ops; lowered coverage thresholds (`coverageThreshold`,
  `fail_under`, Codecov `target`, Codecov `informational: true`); TypeScript
  strict flags turned off; mypy strictness off or `ignore_errors`; new ruff
  ignores; and `--deselect`, `--ignore`, `-k`, or `-m not` added to pytest
  `addopts`. Deleting a workflow or `.gitlab-ci.yml` reports the check jobs it
  ran. Steps and scripts that run no check (build, docs) are not reported.
- **Gate relaxation covers thresholds passed on the command line.** The same
  npm script, GitHub Actions step, GitLab job, or tool setting (pytest
  `addopts`, tox `commands`) is compared before and after. RepoPilot reports a
  coverage floor that went down or was dropped, and a lint warning cap that went
  up or was dropped. Coverage floors: `--cov-fail-under`, `--fail-under`,
  `cargo llvm-cov --fail-under-*`, Node's `--test-coverage-*`, Vitest
  `--coverage.thresholds.*`, and c8/nyc `--lines`, `--branches`,
  `--functions`, `--statements`. Lint cap: `eslint --max-warnings`. Found while
  building the agent eval: lowering `--test-coverage-lines` in an npm script
  was not reported.
- **Review shows a change that silences RepoPilot itself.**
  `integrity.review-suppression-added` (maybe sensitive) reports each entry a
  change adds to `.repopilot/overlay.toml`, with what it suppresses, its path
  scope, and its reason. `.repopilot/` stays out of the changed-file list, so
  before this a change could acknowledge its own signals unseen. Acknowledging
  on purpose still works in the same change; the Claude Code guard blocks on it
  so an agent cannot silence its own review.
- **Claude Code plugin.** `/plugin marketplace add MykytaStel/repopilot`, then
  `/plugin install repopilot@repopilot`: snapshots each session, and when
  Claude tries to stop, reviews the session and blocks once on a
  definitely-sensitive signal or any test-integrity signal, handing Claude the
  file and line of each. Also registers the local MCP server and a
  `review-session` skill. The hooks do nothing outside a Git repository or
  without the `repopilot` CLI.

- **The GitHub Action's PR summary lists weakened checks first.** When a change
  skips, focuses, or removes tests, drops assertions, adds suppressions, or
  relaxes a gate, a "Checks this change weakened" section opens the summary
  comment, ahead of the proof details; those signals are not repeated in the
  general signal list.

- **Cursor hook recipe.** `integrations/cursor/` holds a `.cursor/hooks.json`
  and two scripts: `sessionStart` takes a snapshot, and `stop` reviews the
  session and sends the agent one follow-up message listing each
  definitely-sensitive or test-integrity signal with its file and line. See
  `docs/agent-guardrail.md`.

- **`review_timings.integrity_us`** reports the time integrity analysis took,
  as part of `review_signals_us`. The changed-review performance gate now also
  runs a 20-file change with skipped, renamed, and thinned-out tests and
  requires a median under 1 s with integrity analysis at most 10% of it. Integrity analysis scans each side of a file in one tree-cursor pass and
  scans changed files in parallel, which cut its time on that workload from
  about 27 ms to about 3 ms.

### Changed

- **The console review lists the checks a change weakened right after its
  decision.** A "Checks this change weakened" block names each integrity
  signal (skipped, focused, or removed tests, lost assertions, suppressions,
  relaxed gates) with its file and line. Before, they appeared only after the
  proof details and the changed-file inventory. Each signal's full entry stays
  under "Review signals", which agent hooks read.

- **`snapshot` keeps pre-existing work out of `review --since-snapshot`.** On
  a dirty working tree the snapshot now records a baseline commit of the exact
  tree (tracked edits and untracked, non-ignored files), pinned as
  `refs/repopilot/snapshot`, and the review diffs from it. An untracked file
  that existed at snapshot time is reported only if it changed, and then as
  modified. The index, working tree, and branches are untouched;
  `review` itself writes nothing. Snapshots written by 0.23 have no
  `baseline` field and still review from `HEAD`.
- **A change that touches only test files is assessed, not `NOT ASSESSED`.**
  Test, fixture, and generated files are skipped by audit policy, but review
  signals still read them; the decision for such a change is now `REVIEW` or
  `PASS` on its evidence instead of asking to expand the scope.

- **Public guidance now leads with developer and team workflows.** Agent
  integrations are presented as one supported path; review-result meanings,
  snapshot limits, and host permissions for selected verification checks are
  explicit.
- **Verification setup now has a runnable review path.** The next action names
  the separate suggestions file, adds only missing accepted checks, or guides
  repair of a configured unavailable check. It preserves the original review
  path, revision, scope, and config arguments when showing the explicit
  `--verify CHECK_ID` step. A selected required check must pass before
  verification can be considered complete.
- **Large-diff review reads both Git revisions in batches.** The pinned 123-file
  historical review now has a 2.1 s CI median budget; the local release median
  fell from 4.46 s to 1.65 s (2.7× faster).
- **Changed-scan context stays fresh when modified files are skipped.** A cached
  repository graph is rebuilt when a changed file cannot be parsed, so its old
  import edges cannot survive a size-limit or read failure.
- **Review proof groups verification obligations by role.** Console, Markdown,
  HTML, and GitHub Action summaries show per-role counts with one next action;
  JSON keeps each obligation's applicable path, state, and check IDs inside its
  role group.
- **Review coverage names its limits.** Evidence now carries stable reason codes,
  affected counts, and plain-language causes for excluded/unsupported files,
  verification gaps, and limited capabilities. Console, Markdown, HTML, JSON,
  SARIF, MCP, and GitHub Action summaries reuse the same scope explanation;
  full-scope denominators include files excluded by `.repopilotignore`, and older
  evidence payloads still decode without the additive field.
- **Risk formula `risk-v4`: severity caps priority.** Context signals (new
  finding, in the review diff, import hub, blast radius, clusters) still raise the
  score and ordering, but a finding's priority can no longer exceed its
  severity's ceiling: critical/high → P0, medium → P1, low → P2, info → P3.
  Capped findings carry a zero-weight `severity.priority-ceiling` signal.
  *Migration:* `--fail-on-priority p0` and the Action's P0 gate no longer fail on
  medium-severity findings that only reached P0 through review context; `p1`
  gates are unchanged. Scores, finding IDs, and baseline keys are unchanged, and
  reports now record `formula_version: "risk-v4"`. On the calibration corpus
  (11 zoo repositories, the self-scan, and four real reviews) exactly four
  medium findings moved from P0 to P1 and nothing else changed; see
  `docs/engineering/risk-v4-calibration.md`.
- crates.io publishing now uses Trusted Publishing (GitHub OIDC via
  `rust-lang/crates-io-auth-action`) from the `release` environment in both the
  tag workflow and the manual `publish-crates.yml` recovery; the
  `CRATES_IO_TOKEN` secret is no longer used or required.
- The release pipeline supports release candidates (`vX.Y.Z-rc.N`): a GitHub
  prerelease that is never marked latest, npm packages under the `next`
  dist-tag, a crates.io prerelease, and no Homebrew update. Publication
  verification fails if a release candidate moves npm `latest` or a stable
  release leaves `latest` on a prerelease, and the release contract guards the
  workflow markers.
- Upgraded `tree-sitter` to 0.27.0. Parsing output is unchanged: the real-repo
  zoo snapshots and the full test suite are identical before and after.
- Publication verification moved into `scripts/verify-publication.sh`, shared by
  the tag workflow, a new manual `verify-publication.yml` workflow, and local
  runs, so a release recovered by hand can still be verified end to end.

### Fixed

- Agent hooks report unavailable session review when the CLI is missing, older
  than 0.24, or snapshot/review fails. An unavailable session start invalidates
  the previous session's baseline metadata; unwritable state reports an error and
  requires a new session after repair.
  Installation guidance explains CLI prerequisites, hook trust, platform
  coverage, and separate worktrees for parallel agent sessions.
- Updated the transitive WASI development dependency `anyhow` to 1.0.103,
  fixing the unsoundness advisory RUSTSEC-2026-0190.
- Adoption statistics keep failed GitHub requests unavailable instead of
  recording zero mentions, referrers, or release downloads. Public counters
  remain usable when the `gh` executable is missing. Code-search mentions
  no longer claim to establish GitHub Action usage.

- **`integrity.assertions-removed` follows assertions into helpers.** A test
  that moves its assertions into a helper in the same file, or calls one helper
  per case, keeps its count: calls to same-file helpers add their assertions,
  through further helpers. An assertion dropped from a helper is now reported
  on each test that calls it. A test rewritten as a loop over cases (a
  table-driven test) is no longer compared statement-for-statement with its
  loop-free version.

- **Rust test files emptied of their tests are reported again.** The Rust test
  recognizer looked for `#[test]` inside the function node, but tree-sitter
  places attributes beside it, so `behavioral.test-deleted-or-emptied` never
  counted Rust tests in a modified file.

- The release verifier read the Homebrew formula version with an anchored
  pattern, but the formula indents `version`, so the final channel check could
  never converge and always failed after its retries.

## [0.23.0] - 2026-09-24

RepoPilot 0.23 turns `review` into one bounded Change Proof: a single verdict
with its reasons, typed contract changes (dependency, delivery workflow,
runtime configuration, security and test boundaries) linked to their local
consumers, proof obligations satisfied by explicitly selected checks, optional
intent drift and critical paths, and one next action — shared across console,
Markdown, JSON, SARIF, HTML Change Map, MCP, and the GitHub Action. Report
schema stays `0.26` with additive fields; `excluded_files` no longer counts
test/fixture/generated files skipped by policy. Quality evidence remains scoped
to what was measured: no broad precision, recall, or utility claim ships with
this release.

### Added

- Added a versioned, fail-closed controlled ChangeProof benchmark. It reuses
  review-zoo fixtures for repeated cold/warm proof observations, validates an
  exact artifact schema plus manifest/source/oracle/proof hashes before
  reporting, and keeps unavailable dimensions and false certainty explicit
  rather than emitting a vanity score.
- Added additive verification provenance for explicit `python.tests` checks.
  Complete, revision-compatible pytest output now carries normalized failed
  test-node or collection-error identities through JSON, Markdown, HTML,
  SARIF, MCP, cache, and differential evidence. Unsupported output, truncation,
  timeout, cancellation, and unavailable programs remain explicitly
  unavailable; existing fields and exit codes are unchanged.
- Added a canonical review decision summary. Review reports now expose one
  additive `PASS`, `REVIEW`, `BLOCK`, or `NOT_ASSESSED` decision with its
  meaning, limitations, next action, and separate CI/review gate states across
  console, Markdown, HTML, JSON, SARIF, and MCP, while preserving existing
  proof, readiness, fields, and exit codes.
- Added canonical finding evidence cards. Each finding now carries a
  deterministic explanation of its claim, signal source, analysis scope,
  lifecycle, evidence-location count, conservative limitations, and next action in
  the shared decision record. Console, Markdown, HTML, JSON, SARIF, AI context,
  and MCP reuse the same card while preserving existing fields and exit codes.
- Added an additive replayable Proof Receipt to review JSON and SARIF. It is
  derived from the canonical ChangeProof, records scope/provenance hashes and
  next action, and fails closed with explicit matched/stale/unsupported/
  invalid/unavailable replay states while preserving legacy fields and exit
  codes.
- Added an advisory CI shadow policy runner that records policy, analyzer and
  revision provenance, bounded redacted logs, report hashes, and explicit
  passed/failed/unavailable/invalid statuses without changing the blocking CI
  gate.
- Added the local validation sandbox contract and artifact-first runner. A
  pinned manifest can drive isolated copies, Docker-only oracle commands with
  `--network none` and resource limits, optional static analysis, bounded
  redacted command records, and crash-safe result artifacts under the ignored
  `.zoo/repopilot-validation/` path.
- Added the local technical-pilot batch command. It runs manifest cases
  sequentially with one cold and two warm repetitions, validates each result,
  compares normalized outputs, and keeps missing images, oracles, and bounded
  scanner output explicitly `unavailable`.
- Added the controlled mutation packet command. Mutation cases declare a
  violation or negative-control role and tuning/evaluation split; the runner
  verifies baseline, patch, expected independent oracle state, reverse patch,
  and an artifact-backed summary without treating unavailable evidence as pass.
- Mutation cases can now declare exact `expected_rule_ids`. Receipts record
  observed rule IDs and distinguish exact violation signals from negative
  controls; expected-rule cases compare a separate baseline scan by stable
  rule/path/evidence identity (snippet digests and finding IDs, with a line
  fallback) so line shifts and pre-existing findings do not poison negative
  controls. Metrics keep lifecycle-only cases separate from this stronger
  rule-level evidence and report tuning and evaluation splits independently.
- Added `sandbox.py report`, which validates pilot and mutation summaries before
  rendering a deterministic local report with per-case status, oracle/lifecycle
  explanations, normalized scan counts and hashes, explicit limits, and next
  actions. Reports omit raw command output and finding snippets.
- Added sandbox metrics and validation commands. Metrics are recomputed from
  validated child artifacts with explicit numerators/denominators, 95% Wilson
  intervals, coverage, lifecycle/determinism or mutation scan observations,
  analyze wall time, and explicit unavailable TP/FN/TN/FP or RSS measurements
  when the protocol lacks the required identities or sampler.
- Sandbox cases can declare `analysis_mode = "changed"` for mutations that
  require changed-scan semantics; the mode is recorded in artifacts and local
  reports.
- Added automatic discovery of fresh `*-current` Phase 0 evidence packets and
  artifact/observation counts in the local text and Markdown audit, so the
  sandbox can show its current state without treating historical packets as
  fresh evidence.
- Added an opt-in scoped CI policy evaluator. An explicit policy can block only
  allowlisted stable rules at a selected profile and priority; advisory mode,
  unavailable evidence, provenance, hashes, and a documented rollback remain
  separate from the existing CI gate.
- Added an additive decision projection to the Phase 0 evidence audit. CLI,
  JSON, and Markdown reports now show `verified`, `blocked`, or `invalid`,
  structured coverage counts, blocking reasons, and the exact next actions
  without changing legacy fields or exit codes.
- Added a required `rule-quality` track to the Phase 0 evidence audit. It
  validates the committed scorecard, snapshot/label denominators, and rule
  registry coverage, while keeping unmeasured rules explicitly pending rather
  than treating them as clean or as a production precision/recall estimate;
  the additive audit protocol is versioned as `phase0-evidence-closure-v2`.
- Sandbox scanner reports now use a run-owned JSON file with a bounded 8 MiB
  report limit, so large real-project outputs are normalized before the
  separate command-log limit is applied; the report hash and byte count remain
  in the artifact.
- Sandbox command artifacts now record bounded peak RSS when the host provides
  the shared `posix-time-v1` sampler. Unsupported platforms, malformed samples,
  and timeouts remain explicit `unavailable` resource observations instead of
  being treated as zero memory use.
- Sandbox artifact validation now requires available RSS observations to carry a
  positive finite sample from `posix-time-v1`; invalid, stale, or contradictory
  resource fields are rejected before metrics and reports consume them.
- Sandbox pilot and mutation summaries now retain analyzed-command resource
  receipts, and human-facing reports show per-case median peak RSS, sample
  availability, and sampler source without exposing raw command output.

### Fixed

- `repopilot review <path>` with a relative path now resolves it from the
  working directory. Reviewing a nested checkout from its parent (for example
  `repopilot review .zoo/wagtail`, as the README demo does) previously matched
  no changed files and reported an empty review, and `review .` from a
  repository subdirectory now scopes the review to that subdirectory, matching
  `scan`.
- The default `repopilot review` console now leads with one conclusion —
  `Decision: REVIEW (Change Proof: REVIEW)` — followed by the reasons and one
  next action. Duplicated decision why/limitation/gate lines are gone; evidence
  class, provenance, legacy merge readiness, ownership, and location records
  move to `--detail full`, and informational diagnostics fold into one count.
  Markdown reports lead with the same summary and keep the rest under a
  "Proof details" heading.
- Changed test, fixture, example, and generated files no longer count as proof
  coverage exclusions. They are reported as `policy_skipped_files`, so adding
  tests to a change no longer turns its coverage `limited` or its next action
  into "review the excluded files".
- Review provenance records the resolved `base_commit`/`head_commit` and stops
  listing base, head, and current revisions as unavailable when they were
  captured.
- The proof next action now ranks failed checks, then P0/P1 findings and
  definitely-sensitive signals, then missing checks. Missing checks and a
  missing proof policy point to `repopilot init --suggestions-output`, ahead of
  coverage limits, so a new user can see how to reach `VERIFIED`.
- The GitHub Action summary reads the canonical `decision.next_action` and
  mirrors the new scope and provenance lines instead of re-deriving them.
- Review Proof Cards now choose a next action from the recorded proof state:
  failed, unavailable, stale, and unselected checks, incomplete scope, and a
  missing proof policy each receive distinct remediation guidance across the
  console, Markdown, HTML, and proof receipt projections.
- Empty reviews now explain that the legacy `READY` readiness value is a
  compatibility field and that no changed scope was assessed in console,
  Markdown, and HTML output.
- Release publication verification now accepts checksum files with Windows
  CRLF line endings while still failing closed on a digest mismatch.
- Release builds now smoke-test the packaged archive on native Unix and
  Windows runners before publishing; cross-compiled Linux ARM remains an
  explicit unavailable runtime check.
- Markdown and HTML scan reports now lead with the same decision summary as the
  console: decision, why, evidence limits, decision inputs, and the next action.

- Phase C adds bounded optional intent contracts and repository-configured
  critical paths. `review --intent` and MCP intent inputs compare declared
  scope with canonical changed/impacted contracts without executing commands;
  drift is explicit in ChangeProof and missing intent is informational.
- Release verification now checks Homebrew formula SHA-256 values against all
  published platform archives. `install.sh` accepts an exact
  `REPOPILOT_VERSION` pin for reproducible installation smoke tests while
  retaining latest-release behavior by default.
- ChangeProof now emits explicit `unknown`/`limited` contract deltas for
  unclassified dependency manifest and lockfile, workflow, and runtime-config
  changes. Any limited semantic contract keeps the verdict at `REVIEW`, even
  when configured verification checks pass.
- Human review summaries now lead with the canonical ChangeProof verdict,
  explain its reasons and next action, show proof policy and scope, and keep
  CI, review-gate, and legacy readiness statuses separate across console,
  Markdown, HTML, and GitHub Action output.
- Human review summaries now disclose an evidence class (`SUPPORTED PROOF`,
  `SUSPICION`, or `UNKNOWN`), explicit analyzed/excluded/unsupported scope, and
  provenance inputs that are unavailable in the current review record. An
  internal canonical projection hash is normalized over evidence collections;
  existing JSON fields and exit codes remain unchanged.
- Review JSON and review SARIF now carry the additive `evidence` projection;
  MCP stored analyses, explain/context tools, and the GitHub Action summary use
  that same record while retaining a fallback for older review artifacts.
- Resilience hardening rejects dangling symlink ancestors during root-confined
  path resolution, and malformed TOML errors no longer echo quoted
  configuration values into CLI/MCP surfaces.
- Hardened canonical ChangeProof coverage: unsupported delivery deltas now
  remain `REVIEW` with an explicit limited capability, selected skipped checks
  distinguish unavailable from stale revision state, and review SARIF carries
  the gated proof plus verification outcomes.
- Extended the generated rule scorecard with separate validity, actionability,
  and false-positive rates, 95% Wilson intervals, and an explicit
  `insufficient evidence` status for small labeled samples. The scorecard still
  keeps unmeasured rules visible and does not turn zoo labels into a production
  precision claim.
- `repopilot init` now includes source markers for every verification and
  critical-path proposal, so a maintainer can see which local file or declared
  script produced the suggestion.
- Added an explicit `--suggestions-output` export for reviewable TOML snippets.
  Exported checks remain inactive until a maintainer copies them into the active
  config; critical paths stay comments and existing files are preserved.
- `repopilot init` now prints deterministic stack-specific verification
  proposals and existing critical-path candidates. Proposals are display-only:
  no commands run, and an existing config is preserved unless `--force` is
  passed.
- Added self-contained HTML output for `repopilot review`. The local Change Map
  leads with the canonical Proof Card, contract-to-consumer evidence, impact
  paths, verification outcomes, findings, and explicit scope limitations.
- Extended MCP ChangeProof parity: stored review handles now expose the same
  proof in `repopilot_context`, explain tools, and the analyses resource while
  preserving Markdown content for agents.
- Extended the GitHub Action review summary with the canonical Change Proof
  verdict, analyzed scope, verification obligation state, and proof limits.
- Added a verification-proof line to the console and Markdown review summaries.
  It reports passed, failed, unavailable, unselected, and stale obligations,
  makes revision compatibility explicit, and discloses when no verification
  evidence was selected.
- Human review decision summaries and merge-readiness verification steps now
  include guidance attached to visible definitely-sensitive signals alongside
  finding verification plans.
- Change proof now derives role-scoped verification obligations from visible
  sensitive signals and the configured/selected check policy, exposing missing
  capabilities and unselected checks instead of treating returned outcomes as
  the whole policy.
- Role-scoped proof obligations now respect configured verification check path
  globs, so a check for an unrelated path is unavailable rather than merely
  unselected for the sensitive signal under review.
- Supported contract deltas now contribute deterministic proof obligations as
  well: removed exports require a matching type-check capability, dependency
  changes a build capability, and bounded runtime/security/test changes a
  matching test capability; unsupported delivery forms remain limitations.
- Projected the canonical `ChangeProof` into review JSON, MCP review results,
  and the console Proof Card while preserving legacy readiness, gates, and exit
  behavior. The additive projection reports verdict, analyzed scope, and proof
  obligation counts from the same review evidence.
- Added the first typed contract delta to `ChangeProof`: a proven removed public
  export with a resolved local consumer is emitted as `public-symbol /
  removed-export` evidence and drives the `BROKEN` verdict. Coordinated renames
  remain free of this delta.
- Extended semantic contract evidence to resolve unchanged runtime consumers
  across the repository and classify Cargo/npm workspace alias transitions.
  Exact single consumers can be high confidence; ambiguous or dynamic access
  remains limited, and workspace aliases explicitly avoid claiming a resolved
  version.
- Added a generated review-contract evidence scorecard for the safe/unsafe
  fixture matrix. The scorecard validates contract expectation schemas,
  requires paired controls, and separates synthetic fixture coverage from
  real-repository precision and recall. Added a related-test boundary fixture
  covering the limited `test-changed` contract alongside `test-missing`.
- Extended the real-history holdout collector to retain stable contract
  family/change IDs and an evidence hash, and extended blinded worksheets and
  adjudicated metrics with bounded delivery/security/test contract labels.
  Unmeasured current contract families remain visible in observations rather
  than being silently dropped.
- Added a separate single-expert exploratory contract pilot with blinded,
  hash-pinned worksheets and per-contract TP/FN/TN/FP metrics plus Wilson
  intervals. The pilot is explicitly not independent validation, does not
  alter the dual-review protocol, and cannot claim production-wide quality.
- Added a recomputing validator for pilot metrics artifacts. It pins the
  worksheet, collection, and manifest inputs and rejects edited, stale, or
  structurally different JSON scores before they can be used as evidence.
- Added the same recomputing integrity check for dual-review real-history
  metrics and a deterministic Markdown report for validated pilot or
  adjudicated packets. Reports retain scope, denominators, and limitations.
- Added a deterministic real-history label coverage audit. It separates pending,
  single-expert, and dual-adjudicated packets; exposes unreviewed measured
  observations and observed contract families outside the measured registry;
  renders a bounded Markdown gap report, and recomputes the complete audit
  artifact before it can be circulated without turning incomplete labels into
  quality claims.
- Added recomputing validation and a deterministic Markdown report for the
  differential utility pilot metrics. Edited or stale scores are rejected, and
  unavailable utility measurements remain explicit instead of being inferred.
- Documented the first six-case real-history and differential evidence packet,
  including exact pytest verification provenance and a separate workload-bound
  RSS calibration result; raw packets remain local.
- Differential collection artifacts now carry a validated telemetry contract:
  review phase events can measure evidence-ready and decision-ready latency,
  while baseline evidence adapters make duplicate-work overlap measurable when
  the baseline supplies normalized evidence identities.
- Added deterministic baseline evidence adapters for `python.compile` and
  `python.tests`. Recognized diagnostics are reduced to path/line/error-kind or
  pytest-node identities, clean runs are measured with empty evidence, and
  unsupported failures remain explicitly unavailable rather than being guessed.
- Extended the pytest adapter to normalize conftest import failures and added
  schema-2 validation coverage summaries, separating measured, unavailable, and
  untracked baseline runs.
- Separated baseline diagnostic IDs from static-review-comparable identities in
  the differential metric contract. Static `duplicate-work` stays unavailable
  unless a baseline adapter explicitly supplies the shared `review-exact-v1`
  mapping, preventing different namespaces from producing a false zero-overlap
  result.
- Added the first non-empty `review-exact-v1` mapping: Python `SyntaxError`
  diagnostics on changed lines now carry a deterministic path/line identity in
  review JSON, so `python.compile` can measure exact overlap. Other compiler
  kinds, unchanged-line diagnostics, and unsupported baseline failures remain
  unavailable. Validation reports comparison coverage separately from baseline
  adapter coverage.
- Added a deterministic differential coverage audit. It partitions comparable
  evidence by baseline, preserves unavailable mapping reasons, and emits the
  next adapter action without turning adapter coverage into a utility claim.
- Clarified the pytest comparison boundary: normalized node IDs remain
  baseline evidence, but comparison stays unavailable until review exposes an
  exact test-node failure identity. Path-only or changed-test-name matching is
  rejected as non-comparable.
- Added an explicit pytest verification adapter for differential runs. When a
  pinned review config selects `python.tests`, complete revision-compatible
  output is normalized as `review-verification-v1` exact node evidence. The
  artifact records the config hash and coverage report separately; this evidence
  can measure overlap with an executed verification check, but is never
  presented as static-review detection.
- Bound differential RSS policies to the selected verification workload. A
  static-review budget now fails closed when applied to an artifact that ran
  explicit checks; a separate policy file can be pinned for that workload
  without changing the canonical differential manifest.
- Hardened differential resource evidence: cumulative child RSS is recorded
  only when a positive per-command sample exists; non-positive or unavailable
  deltas are explicitly marked unavailable instead of being reported as zero.
- Added a portable POSIX peak-RSS sampler using `/usr/bin/time` with explicit
  source identity and parser coverage for Linux and macOS. Unsupported
  platforms and malformed sampler output remain unavailable.
- Added cold/warm resource phases to repeated differential runs and metrics;
  reports now keep first-run cold RSS separate from subsequent warm samples.
- Added `differential.py budget-check` with a pinned review-workload RSS policy;
  it requires both phases, checks the sampler source, and fails on unavailable
  samples instead of treating them as zero.
- Added the `scan:resource` matrix gate for full and changed synthetic scans;
  it records cold/warm RSS, host profile, and the JSON result as a CI artifact.
- Made the generated rule scorecard report evidence denominators directly:
  default-profile coverage, labeled findings, repository coverage, strict
  samples, and the explicit boundary that these labels do not establish recall.
- Added a held-out recall corpus contract with seeded-defect and safe-guard
  cases, stable IDs, declared profiles and languages, path confinement, and a
  deterministic manifest summary. The contract is evidence scaffolding; it
  makes no recall claim until a frozen scanner runner executes it.
- Added the frozen recall runner: it materializes cases outside their fixture
  paths, records manifest/rules/config hashes and scanner provenance, and emits
  deterministic per-case TP/safe-guard results plus corpus-only TP/FN/TN/FP,
  recall, and specificity metrics. Synthetic corpus success is a regression
  checkpoint, not a general recall estimate.
- Added an independent real-history holdout protocol: immutable merged-PR
  base/head/merge SHAs, exclusion of precision-zoo repositories, declared
  compiler/test baselines, and a two-reviewer plus adjudication label state.
  The initial cases remain pending until they are independently labeled.
- Added collection for the pinned holdout: temporary exact-SHA worktrees,
  allowlisted baseline execution, base-to-head RepoPilot review, and bounded
  status/output hashes. Collection records failures as observations and still
  makes no real-history quality claim while labels are pending.
- Added collection-artifact validation against manifest hashes, immutable PR
  revisions, scanner provenance, baseline command identity, and per-case review
  coverage. A collected artifact cannot silently drift from its protocol.
- Added deterministic real-history annotation worksheets for two independent
  reviewers and an adjudication template. Worksheets pin collection evidence
  while leaving labels and rationales human-entered; no quality metric is
  inferred before explicit adjudication.
- Made real-history worksheets explicitly blinded: machine findings stay in the
  collection artifact and are withheld from labelers to reduce confirmation
  bias before adjudication.
- Added a preregistered differential utility contract that freezes baseline
  checks, six usefulness measurements, holdout membership, and repetitions
  before any benchmark result is collected.
- Added a gated real-history metrics artifact with case-level confusion counts,
  recall, specificity, precision, Wilson intervals, input hashes, and an
  explicit corpus-only limitation.
- Added a differential observation runner for the preregistered utility
  protocol. It repeats allowlisted baseline checks and exact-SHA RepoPilot
  reviews, records timing/output/determinism/resource observations, and validates
  the artifact while keeping labels pending and utility claims gated.
- Made differential novelty baseline-aware: each case now records exact base
  scan evidence identities, so an existing architecture finding cannot be
  counted as novel merely because it touches a changed file.
- Added a single-expert exploratory pilot workflow with blinded worksheets,
  hash-pinned validation, case-level scoring, Wilson intervals, and captured
  determinism/timing/resource summaries. The pilot is explicitly not
  independent validation and leaves the preregistered dual-review protocol
  unchanged.
- Expanded the pending real-history and differential holdout from two to six
  immutable merged pull requests across four additional Python repositories.
  The corpus ID changed before any labels were collected while the protocol
  contract stayed the same; earlier two-case artifacts remain historical
  observation packets.
- Added explicit ownership assessment states to review output. A missing
  CODEOWNERS file is now reported as `not_configured` and disclosed as a
  limitation without creating an artificial unowned-surface review reason;
  configured but unmatched paths remain review-visible.
- Made ChangeProof coverage explicit: known skipped files are separated from
  residual unsupported scope, incomplete coverage produces a stable review
  reason, and console/Markdown now show the same proof limits as JSON.
- Added an additive ChangeProof capability ledger with stable IDs and explicit
  `assessed`, `limited`, and `unavailable` statuses for scope, verification,
  and supported contract-delta evidence.
- Added the first dependency contract deltas for Cargo and npm manifests:
  additions, removals, upgrades, downgrades, source changes, feature changes,
  and metadata-only edits now have typed evidence. Lockfile changes remain
  explicitly limited when a zero-context diff cannot identify the package.
- Expanded the semantic contract map across three review surfaces: Cargo
  lockfile hunk context can now retain package identity, workflow/action edits
  classify trigger, permission, secret, action-reference, artifact, and deploy
  changes, and runtime configuration edits classify introduced, removed,
  renamed, or changed keys with changed-diff consumer evidence.
- Added limited security and test contract deltas: changed access-control or
  request-trust boundaries are connected to bounded entrypoint candidates and
  path-related changed tests, while missing or unlinked tests remain explicit
  review evidence without claiming behavioral coverage or a broken contract.
- Added contract-level review evidence gates: review-zoo fixtures can assert
  `ChangeProof` deltas, safe fixtures require zero deltas, and a parity fixture
  proves security evidence is stable across working-tree, snapshot, cold-cache,
  warm-cache, and explicit base/head review paths.

- Calibrated `architecture.dead-module` for test-support files skipped from the
  default graph and Python `*_viewset` dotted-path loaders, and made
  `framework.js.var-declaration` ignore CSS `var(...)` inside JavaScript and
  TypeScript strings. Regression coverage protects these false-positive fixes
  while keeping ordinary dotted strings, real `var` declarations, and Rust
  production test-support modules eligible for their existing rules.

- Added rule-reference documentation metadata for high-severity
  `code-quality.complex-file` findings, removing the self-scan contract warning
  while preserving the existing complexity signal.

- Made the differential benchmark's optional RSS sampler fail open when the
  host denies `/usr/bin/time` telemetry, so unavailable resource data cannot
  mask the measured command exit status.

- Hardened `security.secret-candidate` evidence redaction: connection strings
  now mask the matched credential segment instead of the first assignment, and
  Unicode secrets no longer risk a byte-boundary panic. Real demo/Docker
  credentials remain visible as findings while their values stay masked.

- Added source-driven documentation parity checks: MCP tool names now come
  from the Rust registry, and the reports guide is checked against the current
  package and report-schema versions. The existing release-contract job runs
  this automatically in CI.

- Reconciled v0.23 planning and reports documentation with the current Phase 0
  lifecycle. The release contract now checks the v0.23 docs index, evidence
  links, status markers, and assessed-scope boundaries; `PASS` and health
  scores are explicitly limited to analyzed scope.

- Started recoverable release publication: exact version and package identity
  checks now skip only matching immutable npm/crates artifacts, fail closed on
  mismatches, distinguish authentication/network/rate-limit/service failures,
  and keep post-release npm integrity and crates checksum verification exact.

- Added released producer/reader compatibility evidence for schemas 0.18–0.26,
  including exact asset/crate provenance and a line-movement baseline guard.
  Incompatible history now emits `history.comparison-unavailable` instead of
  silently omitting Risk Delta; it still produces no new/resolved comparison
  and does not change the exit code or report schema. Scan and review surface
  the reason in console, Markdown, and JSON output.

- Corrected the reports guide and v0.22 release notes to match the emitted
  scan, baseline-scan, and review schema `0.26`. Added CLI-backed checks for
  documented JSON envelopes, clarified the current scan-reader schema range,
  and separated it from unverified old-reader compatibility. No runtime format
  or package version changed.

## [0.22.0] - 2026-08-28

RepoPilot 0.22 unifies the graph core behind every projection, adds
broken-code evidence for imports and exports that quietly stop resolving,
and brings explicit local verification (tests/build/type-check/lint) into
review and MCP with trusted, revision-safe result caching. Baseline scans
now track resolved findings end to end, including through the GitHub
Action's PR-comment delta, which runs through the same baseline engine
instead of a separate Python implementation.

### Added

- **Resolved-finding tracking in the baseline engine.** `scan --baseline` and
  `review --baseline` now report a `resolved` count and list alongside the
  existing `new`/`existing` split: baseline findings absent from the current
  scan, using the same stable-key (and legacy-descriptor) matching that already
  decided `new` vs `existing`. Surfaced in JSON (`baseline.resolved_findings`,
  a top-level `resolved` array of the baseline's stored `key`/`rule_id`/
  `severity`/`path`/`message` — resolved findings carry no full evidence, since
  their source location may no longer exist to derive one from) and in
  console/markdown/HTML output. `baseline create` gained
  `--profile`/`--min-severity`/`--min-priority` so a stored baseline can be
  scoped identically to the scans that will later compare against it; a
  finding one side's filter hides and the other's does not previously read as
  spuriously new or resolved rather than unchanged.
- **The GitHub Action's PR-comment delta now runs through the same baseline
  engine**, not a separate Python implementation. It snapshots the base
  revision with `repopilot baseline create` and scans the head revision with
  `--baseline` against it, both under the same profile/severity/priority
  filters the Action was configured with — `scripts/review_delta.py` is
  retired. The delta artifact (`repopilot-review-delta.json`, the
  `delta-json-file` output) is now the head scan's own baseline-aware JSON
  report rather than a separate delta-only shape; `new-findings-count` and
  `resolved-findings-count` are unchanged. `changed-findings-count` stays
  declared for output compatibility and always reports 0 — the canonical model
  has no separate "changed" bucket, since a finding whose line moved but whose
  title and snippet survived already counted as `existing` by the stable key's
  design.
- **Trusted verification reuse across CLI and MCP.** Individual configured
  checks can opt into a persistent local cache with `cache = { enabled = true }`.
  RepoPilot reuses only passing, revision-compatible evidence keyed by the full
  check policy, executable bytes, inherited portability environment, platform,
  workspace revision, version, and schema. Storage is atomic, bounded, and
  best-effort; unsafe or corrupt entries become misses. JSON/MCP mark reused
  outcomes with `reused: true`, while console and Markdown label cached evidence.
- **Explicit local verification for review.** Repositories can define bounded
  test, build, type-check, and lint checks under `[[verification.checks]]` and
  run only the allowlisted IDs selected with repeatable `review --verify`.
  RepoPilot invokes programs directly without a shell, clears inherited
  environment variables except a fixed portability set, bounds and redacts
  both output streams, terminates managed process trees on timeout or
  cancellation, and blocks merge readiness for failed or revision-incompatible
  evidence. Review report schema advances to `0.25` with `0.24` retained.
- **MCP parity for explicit review verification.** The existing
  `repopilot_review_change` tool accepts an optional `verify` list of configured
  check IDs and reuses the CLI verification policy, executor, redaction, and
  readiness evidence. Its static annotations advertise potential local and
  external effects; request cancellation terminates the managed process tree;
  progress reports bounded analysis/check lifecycle events; and cancelled,
  oversized, or revision-incompatible reviews cannot replace session state or
  create replayable analysis handles. Calls without selected checks still spawn
  no verification process, and no seventh MCP tool is added.
- **Honest decision scores and progressive review disclosure.** Scan, baseline,
  workspace, receipt, JSON, MCP, console, Markdown, and HTML output now preserve
  the existing visible-profile `health_score` as `Visible health` and add a
  stable `Maintainability` score derived from strict-only findings before user
  filters. Default review output groups changed files by top-level area, shows
  at most 12 file rows, and ends with a concrete `Next:` action; `--detail full`,
  JSON, Markdown, analysis, gates, ownership, and impact inventories remain
  complete. Scan report schema advances to `0.24` with `0.23` still accepted,
  and the additive audit receipt schema advances to `6`.
- **Changed-scan removed-export parity.** `scan --changed` now projects the
  existing `behavioral.removed-export-still-imported` detector as a
  High-confidence, High-severity finding at each surviving caller import. It
  shares the review detector and resolver proof, works through ordinary rule
  disable/severity configuration, risk/CI gates, JSON and MCP scan output, and
  keeps full scans silent without an authoritative comparison revision. Cold
  and warm changed scans reuse the B2.2a symbol payload without rereading or
  reparsing current callers; repository-context cache schema v8 adds the
  missing path-to-content-hash lookup key and guarded optional-import evidence,
  and invalidates older context entries.
  `repopilot_explain_finding` preserves these Git-diff findings through its
  existing stored-only fallback rather than claiming a file-scoped live replay.
- **Review-first removed-export evidence.** `repopilot review` now emits the
  High-confidence, definitely-sensitive
  `behavioral.removed-export-still-imported` signal when a direct named import
  in a local TypeScript/JavaScript caller still references a named export
  removed from a changed `.ts`, `.tsx`, `.js`, or `.jsx` module and the resolver,
  using the selected review target's file inventory, selects that module. The
  signal keeps caller import evidence in `path` and adds optional exporter
  `target_path` for impact lookup. JSON remains compatible because existing
  signals omit this optional field. Rust consumers that construct the public
  `ReviewSignal` with struct literals must add `target_path` (normally `None`),
  so the additive Rust field is source-incompatible even though JSON is not.
  Review JSON, console/Markdown output,
  `--fail-on-review definitely`, `repopilot_review_change`, and the existing
  `repopilot_explain_review_signal` replay tool project the same canonical
  record. A name the post-change module no longer supplies under any symbol
  kind is matched against every named import form, so a removed type export is
  still proven broken for a caller that imports it without the `type` keyword.
  A name that survives under the other kind stays limited to the kind that
  disappeared. When the post-change module forwards the name through
  `export { name } from "..."`, or can forward any name through
  `export * from "..."`, no removal is claimed. Path aliases and package
  imports, default/namespace imports, re-export sources, CommonJS/dynamic
  forms, file renames, and resolver selections other than the changed exporter
  are intentionally omitted.
  RepoPilot does not run TypeScript, compiler, or build commands—the signal
  supplies a manual verification plan instead.
- Add the first v0.22 broken-code detector,
  `architecture.unresolved-local-import`. It reports only explicit local
  TypeScript/JavaScript file imports and Python relative modules whose complete,
  root-confined candidate set is absent. Plain Rust `mod` declarations and
  literal `#[path = "..."]`/`include!("...")` file references now use the same
  high-confidence missing-target evidence; Rust `use` paths, ambiguous aliases,
  extensionless imports, computed Rust paths, workspace packages, and
  unsupported semantics stay as bounded informational diagnostics instead of
  false broken-code claims.
  A Python `from <package> import name` candidate is one of those bounded
  limitations: `name` may be a submodule or a member defined in the package's
  `__init__.py`, and the two are indistinguishable from the import alone. Only
  the explicit `from <package>.<module> import name` form, which never records
  the parent package, is claimed as a missing module. The rule now carries
  labeled zoo evidence.
- Extend `architecture.unresolved-local-import` with bounded Go module-path
  evidence. Imports under the repository's `go.mod` module are mapped to the
  package directory's non-test `.go` files and emit the same High/High finding
  only when that complete local set is absent. Go `replace` directives,
  external modules, build-tag semantics, and other unresolved package forms
  remain limited evidence rather than fabricated breakage.
- Measure rules that only fire in the strict profile. `scripts/zoo.py sample
  --rule <id>` draws a deterministic, evenly spread subset of one rule's zoo
  findings to label, and the rule scorecard reports that sampled evidence in its
  own table, separate from the exhaustive default-profile numbers. Strict
  expectations now declare `evidence = "anchor"` (hand-picked recall pin, the
  default) or `evidence = "sample"`, and only samples feed a precision estimate,
  so a pinned known-good finding cannot be read as measurement. The first sample
  records `architecture.dead-module` at 0.00 across six findings in five
  repositories: tool configs, build scripts, framework-autoloaded modules,
  runner-discovered tests, and dynamically imported documentation examples all
  report zero fan-in without being dead.

### Fixed

- Make CLI assessment and guidance truthful at edge cases. Scans with zero
  analyzed files now report `NOT ASSESSED` without numeric health claims, and
  scan/baseline JSON schema `0.26` adds `assessment_status` while retaining
  `0.25`; stale MCP scan-cache entries are invalidated. Missing review paths no
  longer masquerade as a missing Git executable;
  strict Markdown follow-ups preserve visibility; disabled review gates are
  labeled disabled; cached verification duration is labeled as the original
  run; and `init` roots default owned files at the Git top level while preserving
  explicit path behavior.
- Harden the local stdio MCP transport against invalid and excessive client
  input. RepoPilot now rejects non-2.0 or structurally invalid JSON-RPC
  envelopes with `-32600`, preserves `-32700` for malformed JSON, and bounds
  the serial worker to eight waiting tool calls. Further calls receive the
  retryable `-32000` overload response without being retained in the request
  registry. Unknown or late cancellation IDs are ignored rather than buffered;
  admission and cancellation remain responsive during active analysis; and a
  duplicate active ID cannot replace the original cancellation token. Request
  validation also preserves null IDs while rejecting non-scalar IDs and
  non-structured explicit `params`. Accepted calls keep their existing
  cancellation and progress flow.
- Stop `architecture.unresolved-local-import` from treating handled optional
  Python dependencies as broken code. Imports in a `try` body guarded by an
  absorbing `ImportError` or `ModuleNotFoundError` handler are excluded, while
  unrelated handlers and bare re-raises retain the finding. The Python frontend
  derives this internal fact from its existing syntax tree; parsed-facts cache
  schema v5 and repository-context schema v8 preserve it across cold and warm
  full/changed scans without rereading or reparsing source. The two historical
  Wagtail false positives are removed, taking the reviewed default-visible zoo
  false-positive debt from 2 to 0.

### Changed

- Size and complexity metrics stop measuring machine output. Vendored trees
  (`vendor/`, `third_party/`) and minified artifacts (`*.min.js`) now classify
  as generated, so the ~30 rules that already skip generated code no longer
  report them — a minified jQuery bundle's cyclomatic complexity measures the
  minifier, not an author. Across the zoo this moves ten rules, notably
  `code-quality.complex-function` 389 to 282 and `framework.js.var-declaration`
  31 to 16.
- `architecture.large-file` counts code lines rather than every non-empty line.
  Its own message says "non-empty lines of code" while counting comments:
  ripgrep's matcher trait reported 1269 lines, 480 of which are `///` and `//!`
  documentation. Splitting that file would remove documentation, not
  responsibilities. Comment syntax is taken from the language, since `#` opens a
  comment in Python and a preprocessor directive in C, and an unknown language
  keeps the previous count rather than guessing. The rule goes from 251 to 210
  zoo findings.
- `architecture.deep-directory-nesting` only judges depth someone chose. It
  reported every file whose path exceeded the threshold, including compiled
  gettext catalogs under `locale/<lang>/LC_MESSAGES/`, vendored minified
  stylesheets, Django templates, and every JVM source — Java, Kotlin, and Scala
  require the directory path to mirror the declared package, so
  `com/google/samples/apps/nowinandroid/core/` is a package name rendered as
  folders rather than nesting anyone picked. The rule now applies to source
  files whose layout is a decision, taking the zoo from 1336 to 32 strict
  findings with no other rule affected and no default-profile change. A nested
  component tree such as `client/src/components/CommentApp/components/Comment/`
  is still reported.
- `testing.source-without-test` stops claiming no test exists when one does. It
  matched a test only beside the module or inside a `tests/` directory named
  exactly like it, which misses the two dominant conventions: pytest and Django
  name the test (`tests/test_workflows.py` covers `workflows.py`), and JUnit
  names the class (`VetTests.java`, never beside the source). Both are now
  recognized, and the camel form stays out of non-JVM languages. Across the zoo
  this removes 229 of 1507 strict findings with no other rule affected and no
  default-profile change.

- Move the existing conservative TypeScript/JavaScript export and named-import
  facts into the shared analysis core and persist the complete typed payload,
  including exact import spans, in parsed-facts cache schema v4. Older derived
  cache entries are invalidated and rebuilt automatically from source; warm
  changed scans restore the payload without reparsing unchanged files. Review
  removed-export behavior and identity remain unchanged, and this internal
  B2.2a foundation adds no public output field or new finding; B2.2b now consumes
  the payload through the shared detector in `scan --changed`.
- Make JVM graph confidence path-aware without turning missing imports into
  false dead-code claims. An unresolved Java/Kotlin import now counts as
  repository-internal only when its package matches a scanned JVM package,
  rather than whenever a generic directory such as `com` or `org` exists. The
  package suffix index is built once per scan and queried in constant time.
  Java and Kotlin import edges remain available to coupling, cycles, fan-out,
  and blast-radius analysis, but `architecture.dead-module` is withheld for
  those languages: same-package types can be referenced without an import, so
  an import-only graph cannot prove that zero fan-in means unused code.
- `architecture.dead-module` recognizes five more ways a file is reached
  without an import: TypeScript declaration files, which carry no runtime code
  at all; vendored third-party trees (`vendor/`, `node_modules/`,
  `third_party/`); browser entries named by a bundler entry map, a `<script>`
  tag, or a worker constructor (`entrypoints/`, `static_src/`, `*.worker.ts`);
  a package's `bin` executable; and command modules in a package that declares
  an executable, which the CLI dispatches by file name. The command case reuses
  the existing `bin`-manifest evidence, so a CQRS `commands/` directory in a
  library stays eligible. Across the zoo this takes the rule from 187 to 100
  strict findings, with no other rule affected and no default-profile change.
- Classify a singular `test/` directory as tests. The classifier recognized
  `tests/` but not `test/`, `src/test/java`, `src/androidTest`, or a bare
  `tests.py`, so Node, Maven, Gradle, and Django test trees carried
  `role=Production` and every rule treated them as shipped code. Each name must
  match a whole path component, so `src/testing/` and `src/latest/` stay
  production. Across the zoo this removes 147 `architecture.dead-module` and 131
  `architecture.deep-directory-nesting` strict findings, and surfaces one more
  `architecture.test-leak` where a root script imports test settings. No
  default-profile output changed.
- Absence-based graph claims are now judged per language rather than per
  repository. "Nothing imports this file" only carries information when the
  graph found most of the edges that exist, and resolution quality varies by
  language inside one repository. When a language's unresolved internal imports
  outnumber its resolved edges, the graph is not a usable map of it and the
  claim is withdrawn under the new `graph.language-unmapped` reason code
  instead of being reported at reduced confidence. Presence claims are never
  gated: a resolved edge is proof on its own. `architecture.dead-module` drops
  to zero findings on Now in Android and Spring PetClinic, whose JVM imports
  largely do not resolve, and is unchanged everywhere else.
- Resolve Java and Kotlin imports in multi-module builds. A JVM import names a
  type, not a path, and the resolver used to guess the module prefix from five
  fixed source roots — which resolves single-module Maven projects and nothing
  else. It now matches the package path against the tail of each scanned file,
  so `<module>/src/main/kotlin` and Gradle product-flavor source sets resolve
  like any other layout, and a member import such as
  `Detector.Companion.ISSUE` finds its declaring type. Ambiguity is never
  guessed: a type declared in two production source sets stays unresolved, and
  a Kotlin top-level declaration in an arbitrarily named file stays unresolved
  because no path convention can find it. Now in Android drops from 2058 to
  1666 unresolved internal imports; every graph consumer — cycles, fan-out,
  coupling, blast radius — reads the larger edge set.
- `architecture.dead-module` now requires a language whose imports the resolver
  can map to repository files. C#, Swift, PHP, Dart, Scala, and the C family
  reference types through namespaces and headers that never become graph edges,
  so every one of their files carries zero fan-in in a perfectly healthy
  repository and the rule reported all of them. The check asks the resolver
  itself which extensions it dispatches on, so it cannot drift from what the
  graph can represent. Java and Kotlin are also withheld from this absence
  claim because same-package references do not create import edges, while their
  present edges remain available to every presence-based graph consumer.
  eShopOnWeb drops from 208 to 2 findings.
- Correct an over-broad example-tree recognizer shipped in the previous entry:
  `examples`/`samples` were matched at any path depth, which silenced every
  file under a package namespace containing those words — Spring PetClinic
  (`org/springframework/samples/petclinic`) and Now in Android
  (`com/google/samples/apps/nowinandroid`) lost their entire source trees. The
  recognizer now only matches near a repository or package root, restoring 144
  findings. Singular `example`/`sample` are no longer matched at all, since
  `com/example` is the canonical Java package placeholder.
- `architecture.dead-module` also stops reporting Python package markers
  (`__init__.py`, executed whenever any module in the package is imported),
  Storybook stories collected by glob, and Django template-tag libraries loaded
  by `{% load %}` name.

- `architecture.dead-module` no longer treats a file as dead when nothing
  imports it *by design*. Executable tool configuration (`eslint.config.mjs`,
  `.prettierrc.cjs`), build scripts (`settings.gradle.kts`, `gulpfile.js`),
  framework-autoloaded Python modules (`management/commands/*`, `migrations/*`,
  `conftest.py`, `wagtail_hooks.py`, Django app plumbing), file-system routes
  (Next.js and Expo Router reserved names inside `app/`/`pages/`), documentation
  and example sources, and standalone `scripts/` are all reached without an
  import, so zero fan-in is their healthy state. Each recognizer names the
  loader that reads the file, and reserved names apply only inside the directory
  that reserves them, so an ordinary `page.tsx` or a CQRS `commands/` handler
  stays eligible. Across the eleven zoo repositories this removes 1103 of 1762
  strict findings (63%) with no change to any other rule and no change to the
  default profile, which the rule never reached.

- Preserve import source spans in parsed-facts cache schema v3 and
  repository-context cache schema v6. Full and warm changed scans now attach the
  same exact import-line evidence without reading or parsing files a second time.
- Graph-based scan rules now share one graph-v2 snapshot and an internal
  available/limited/unavailable readiness policy. Absence claims are demoted or
  skipped when unresolved internal imports weaken them, while proven-edge
  findings remain actionable. Changed scans now run the same graph-query rules
  as full scans.
- Reuse one internal graph-v2 context analysis for AI-context degree metrics,
  direct dependents, and capability state, preserving the existing bounded
  context summary, JSON, MCP, and readiness contracts.
- Persist minimal repository context state under cache schema v5 and derive
  bounded context cycles through graph v2. Full and changed scans now share the
  same state-to-analysis path; upgrades rebuild the internal cache once without
  changing public reports or warm changed-scan behavior.

## [0.21.0] - 2026-08-06

RepoPilot 0.21 turns deterministic repository analysis into a local merge
decision with compatible risk deltas, ownership-aware readiness, repository
policy overlays, unified language frontends, and deeper intra-procedural taint
precision.

### Added

- **Opt-in local risk memory.** `scan` and `review` accept
  `--record-history`, or repositories can enable `[history]` explicitly.
  Versioned, bounded receipts under `.repopilot/history/` compare only
  compatible analysis contracts and classify finding occurrences as new,
  persisting, resolved, or severity-shifted. JSON and human reports project
  the compatible delta without changing existing exit behavior.
- **Ownership-aware merge readiness.** Review reports now derive one stable
  `ready`, `review`, or `blocked` verdict from findings, gates, review signals,
  blast radius, and CODEOWNERS. The record includes deterministic reason codes,
  suggested owners, unowned surfaces, verification steps, and limitations;
  console, Markdown, JSON, MCP review output, and the GitHub Action summary
  consume the same contract. The record also carries bounded dependency-impact
  paths so consumers do not have to reconstruct the affected surface.
- **`.repopilot/overlay.toml` — local knowledge overlays.** A declarative,
  diffable file that calibrates known rules to a repository: `[[overlay]]`
  entries target a `rule` id or a review-signal `kind`, optionally scoped to
  a path glob, and either override severity or suppress the finding entirely
  (absent `severity` = suppress), with optional `reason`/`expires`. Rule-scoped
  overlay decisions are applied as a new stage in the Decision Engine and are
  visible through the existing decision trace/`explain` surface, not a silent
  post-scan filter. Overlay severity wins over `repopilot.toml`'s `[rules]
  severity_overrides` when both apply to the same finding; `repopilot.toml`'s
  `disable` list remains absolute. Kind-scoped entries (behavioral/algorithmic/
  taint/boundary review signals) are matched the same way `.repopilot/
  feedback.yml` already matched them (including path globs), just read from
  the new file, and checked first; `feedback.yml`'s own kind-scoped
  suppressions still apply as a fallback so existing files keep working
  unchanged until migrated. Supersedes `.repopilot/feedback.yml`, which now
  emits a deprecation warning.
- **Field-sensitive taint-lite precision.** The taint-lite flow engine now
  tracks exact local member and array-index paths instead of collapsing an
  object or array to one tainted/clean state: request input assigned to a
  single field or index reaches sinks while clean sibling fields, array
  elements, and destructured bindings — including property-aware object
  destructuring and index-aware array destructuring — stay quiet, and a
  clean, exact field or index reassignment can override prior taint on
  that path. Rest patterns, computed keys, and dynamic (non-literal) index
  provenance stay outside this slice's contract, deferred alongside
  collection-mutation and interprocedural propagation. Differential
  review-zoo fixtures pin each precision boundary.
- **Next.js App Router taint analysis.** The JavaScript/TypeScript frontend
  now recognizes `NextRequest.nextUrl.searchParams`, `Request.json()`, and
  `Request.formData()` as HTTP request sources, surfacing changed App Router
  handlers where untrusted input reaches raw SQL, exec, or filesystem-write
  sinks through the existing taint-lite contract. Parameterized SQL remains
  quiet, outbound `Response.json()` is excluded, and differential safe/unsafe
  review-zoo fixtures pin the precision boundary.
- **Fastify request taint analysis.** The JavaScript/TypeScript frontend now
  recognizes Fastify URL and proxy-derived request metadata, including
  `request.raw.url`, `request.url`, `request.ip`, `request.ips`,
  `request.hostname`, and `request.protocol`, as HTTP request sources.
  Parameterized SQL remains quiet, `reply.send()` is excluded from source
  classification, and differential safe/unsafe review-zoo fixtures pin the
  request-to-raw-SQL boundary.
- **Hono request taint analysis.** The JavaScript/TypeScript frontend now
  recognizes Hono context request APIs — `c.req.query()`, `c.req.queries()`,
  `c.req.param()`, `c.req.header()`, `c.req.json()`, `c.req.parseBody()`,
  `c.req.text()`, `c.req.arrayBuffer()`, `c.req.raw`, and `c.req.url` — as
  HTTP request sources. Parameterized SQL remains quiet, `c.json()` response
  serialization is excluded from request-source classification, and
  differential safe/unsafe review-zoo fixtures pin the request-to-raw-SQL
  boundary.
- **NestJS controller parameter taint analysis.** Controller parameters
  decorated with `@Body()`, `@Query()`, `@Param()`, `@Headers()`, `@Req()`, or
  `@Request()` are now treated as HTTP request sources for intra-procedural
  taint propagation. Response, dependency-injection, and custom decorators
  remain excluded, parameterized SQL stays quiet, and differential
  review-zoo fixtures pin the safe and unsafe boundaries.
- **NestJS primitive pipe sanitizers.** Parameters decorated with the
  built-in `ParseIntPipe`, `ParseFloatPipe`, `ParseBoolPipe`, or
  `ParseUUIDPipe` are treated as validated primitive inputs and no longer
  carry taint into sinks. `ValidationPipe`, `ParseEnumPipe`, and custom
  pipes stay tainted unless their safety can be proven, keeping the
  sanitizer boundary conservative.
- **Kotlin taint analysis.** Added Ktor (`call.receiveText`, `call.parameters`),
  Android (`intent.getStringExtra`, `savedStateHandle.get`), and Servlet request
  sources → `Exec`, `Sql`, and `FsWrite` sinks in Kotlin taint tables. Callee
  extraction strips explicit generic type arguments (`call.receive<String>()`),
  so sink/coercion classification isn't defeated by a type parameter; flow-scope
  and string-building node kinds were also widened (`primary_constructor`,
  `class_initializer`, `property_accessor`, Kotlin's `line`/`multi_line` string
  templates).
- **C# completes its frontend contract.** `using`-directive import
  extraction (aliases and `global using` included; `using (resource)` forms
  excluded) feeds the coupling graph; ASP.NET taint tables
  (`Request.Query`/`Form`/`Headers` sources → `Process.Start`, SqlCommand
  `Execute*`, `File.WriteAll*` sinks) flag request-input flows; and AST
  boundary classification is enabled — the pre-registry dispatch matched a
  label detection never emits, so `[Authorize]` attributes and security
  `using` directives never participated before. The support-honesty ledger
  now names only Rust (its panic-risk accounting, closed next). eshoponweb
  zoo snapshot unchanged: zero new default-visible findings.
- **Java taint-lite.** The Java frontend now carries taint tables
  (`HttpServletRequest` sources; JDBC `execute*`, `Runtime.exec`, and
  `Files.write` sinks with a Java-specific `method_invocation` classifier),
  so a request parameter reaching a shell or SQL sink is flagged like it is
  in the other languages. Conservative and high-specificity: the pinned
  Spring PetClinic checkout stays at zero findings. A second reproducible
  demo (`scripts/demo-java-agent-edit.sh`, `docs/demos/04-java-agent-review.gif`)
  shows the flow being caught.
- **Framework probes refactoring.** Framework detection probes for JS/TS (`NextJs`,
  `React`, `ReactNative`, `Expo`, `Vue`, `Nuxt`, `Svelte`, `Angular`, `Express`, `NestJs`),
  Python (`Django`, `Flask`, `FastApi`), and Go (`Gin`, `Echo`, `Fiber`) now register
  through their respective language frontends in the unified frontend registry.
- **Support-honesty ledger is now empty.** Rust's dedicated
  `language.rust.panic-risk` audit — 1.6k lines of context-sensitive
  detection (structural infallibility, report-renderer path awareness) that
  doesn't fit the shared per-language `RiskTables` shape — is now accounted
  for via a documented `dedicated_risk_audit` marker on its frontend rather
  than left uncounted. It satisfies the `RuntimeRisk` capability alongside
  the shared table other languages use; no pattern logic moved. The
  generated support matrix renders this distinctly as "✓ (dedicated)". Every
  language the knowledge pack declares `rule-aware` now computes to
  `rule-aware` through the frontend contract, with zero exceptions left.
- **Generated language support matrix.** `docs/language-support.md` is now
  rendered from the language frontend registry with a drift test
  (`REPOPILOT_BLESS=1 cargo test --test language_support_doc`): capability
  columns are derived from what each frontend actually wires, with the
  knowledge pack's declared levels shown alongside and known gaps documented
  instead of hidden.
- **"Add a language" contributor guide and scaffolder.**
  `docs/engineering/add-a-language.md` walks the frontend contract end to
  end (profile → descriptor → grammar → tables → fixtures → zoo acceptance →
  generated docs), and `scripts/new-language.py` stamps a starter module
  whose TODOs mirror the checklist.
- **Language frontend registry skeleton (`src/languages/`).** First brick of
  the 0.21 language contract: static per-language descriptors unifying the
  knowledge-pack profiles, context-classifier kinds, and tree-sitter grammar
  bindings behind one lookup, with guard tests that keep grammar dispatch in
  lockstep and a support-honesty ledger documenting languages whose declared
  `rule-aware` level exceeds their actual wiring (java, kotlin, csharp, c,
  cpp today). Wired to nothing yet — dispatch migrates behind the registry
  in follow-up, behavior-frozen PRs. Working checklist:
  `docs/engineering/language-surface-inventory.md`.
- **"Guard your agent runs" guide (`docs/agent-guardrail.md`).** End-to-end
  recipes for wrapping a coding-agent session with deterministic review:
  session snapshot + stop-hook gate for Claude Code, MCP bootstrap for agent
  clients, and a review-first CI gate. Linked from the README and docs index.
- **Reproducible agent-review demo on a real repository.**
  `scripts/demo-agent-edit.sh` applies a plausible "optimize images" edit to
  the pinned zoo Wagtail checkout that also drops a permission check and
  pipes request input into a shell; `docs/demos/03-agent-review.tape` records
  `repopilot review` catching it (GIF and MP4 in `docs/demos/`).

### Changed

- **Documentation hygiene.** The v0.21 release contract now lives at
  `docs/roadmap/v0.21.md`, following the same convention as `v0.20.md` and
  linked from the docs index and roadmap. Agent workflow output that had been
  committed by accident (`docs/superpowers/`, `specs/`) is removed and
  git-ignored; product documentation belongs in `docs/`.
- **Support-honesty pass.** `c` and `cpp` — declared `rule-aware` in the
  knowledge pack but with no tree-sitter grammar or frontend — are corrected
  to `context-aware`. With Java's taint wiring completing its contract, the
  computed-support ledger now names exactly two languages whose declared
  level still exceeds the unified frontend wiring, each for a documented
  reason (Rust's runtime-risk lives in the separate panic-risk audit; C#
  lacks import/taint tables). The generated support matrix reflects all of
  this.
- **Path and naming conventions live on the language frontends.** Test-file
  naming, the `test_` prefix opt-out (Rust), test-support recognizers (with
  their role-evidence reasons), and app-entrypoint content probes moved to
  `frontend.conventions`; the context classifier and role classification
  consult them, while cross-language path rules stay shared. Behavior-frozen
  refactor: zoo snapshots unchanged across seven repos.
- **Runtime-risk detection dispatches through the language frontends.** The
  runtime-risk audit consults the frontend's `RiskTables` (AST emitter,
  line-scanner fallback, comment-sanitizer choice) instead of matching
  language ids in two places; pattern definitions stay with their emitters
  and participation is pinned by a guard test. Rust's dedicated panic-risk
  audit is unchanged. Behavior-frozen refactor: zoo snapshots unchanged
  across seven repos covering all six runtime-risk languages.
- **Removed-behavior recognizers live on the language frontends.** The
  extension-dispatched AST walks that detect deleted tests, removed error
  handling, and removed auth checks now consult per-frontend
  `RemovedTables`; the walk engine is language-neutral and the extension
  vocabulary (including the historically unreachable `cts`) is pinned by a
  guard test. The coarse text fallback for frontend-less languages is
  unchanged by design. Behavior-frozen refactor.
- **Boundary and algorithmic review signals are table-driven per language
  frontend.** The per-language node-kind sets behind
  `match_node_for_boundary` and the algorithmic matchers moved to
  `ReviewTables` on the frontends; the engines keep the shared keyword
  vocabularies and stay language-neutral. C#'s AST boundary classification
  remains unwired — the old dispatch matched a label detection never emits —
  and is now documented and pinned instead of silently dead. Behavior-frozen
  refactor.
- **Taint-lite is now table-driven per language frontend.** The per-language
  source idioms, coercion lists, grammar shapes, and sink classifiers moved
  to `src/languages/{javascript,python,go}/review.rs` as a `TaintTables`
  contract; the flow engine is language-neutral and the private `TaintLang`
  enum is gone — whether a language participates in taint analysis is now
  visible on its frontend and pinned by a guard test. Behavior-frozen: the
  full taint test suite and review goldens are unchanged.
- **Import extraction now lives on the language frontends.** The
  per-language extractors moved from `graph/imports/*` to
  `src/languages/*/imports.rs` behind an `ImportExtractor` contract (eager
  edges, deferred/type-only edges, line spans); the coupling graph and edge
  evidence dispatch through the registry instead of matching label strings,
  and the shared JVM module split into Java and Kotlin frontends.
  Behavior-frozen refactor: zoo snapshots unchanged across ripgrep, wagtail,
  express, cobra, spring-petclinic, and nowinandroid.
- **Language detection and parse dispatch now route through the frontend
  registry.** `ParseLanguage::from_label` delegates to the registry's
  grammar bindings (the only label→grammar table, pinned by a vocabulary
  guard test), and `language_kind_from_id` takes the kind from the claiming
  frontend, leaving the hardcoded map to cover only languages without one.
  Behavior-frozen refactor: no findings, signals, or output change.
- **README rewritten around reviewing code you didn't write.** Leads with the
  real-repo demo and the deterministic/local/evidence positioning, moves
  workflow detail into the docs, and links the new agent-guardrail guide.
- **Roadmap updated.** 0.20 marked shipped, and the current cycle focuses on
  agent-run review adoption; the 0.20 contract doc title no longer uses a
  marketing codename.

### Fixed

- **Subdirectory scans could miss repository overlays.** Root
  `.repopilot/overlay.toml` discovery and MCP cache invalidation now work when
  the requested analysis target is a nested directory. Generated history and
  cache files remain excluded from workspace fingerprints, and
  `--ignore-feedback` now bypasses both legacy feedback and overlays.
- **Concurrent history writers could exhaust a spin loop or leave a stale lock
  after interruption.** History now uses an OS-backed file lock with bounded
  waiting; abandoned lock files no longer block later analyses.
- **A legitimate `Info` severity decision was silently discarded during enrichment.**
  `Finding::populate_rule_metadata` used `Severity::Info` (which is also
  `Severity::default()`) as a sentinel meaning "the audit never set severity,
  fill in the registry default." This couldn't distinguish that from a real
  decision — a knowledge-pack override or an `.repopilot/overlay.toml` entry
  explicitly downgrading a rule to `info` — so any such downgrade was reset
  back to the registry's default severity right after the decision engine
  applied it. The sentinel check now also requires
  `provenance.knowledge_decision.is_none()`, since that provenance is only
  stamped once a finding has passed through the decision engine with a real
  severity already assigned.
- **Framework dedup only caught adjacent duplicates.** `detect_frameworks`
  deduplicated with `Vec::dedup()`, which removes consecutive duplicates
  only; the same framework reported by two different probes (not adjacent
  in the list) survived into the final result. Deduplication is now
  order-independent via a `HashSet`, and `DetectedFramework` derives `Hash`
  to support it.

## [0.20.0] - 2026-07-12

RepoPilot 0.20 turns repository scanning into a complete, review-first change
workflow: explain what changed, show its impact, produce deterministic evidence
for developers and agents, and carry the same decisions safely into CI and MCP.

### Added

- **`repopilot init` now bootstraps review automation without taking over user
  settings.** It can generate a review-first GitHub Actions workflow and generic,
  Claude, or Cursor MCP configuration examples. Generated files are deterministic,
  existing files are preserved unless `--force` is explicit, and RepoPilot never
  modifies an external client's settings automatically.

- **GitHub Action reviews now focus on the pull-request delta.** The Action
  compares base and head deterministically, classifies findings as new, changed,
  resolved, or unchanged, updates one marker-owned sticky comment, emits compact
  annotations, exposes delta counts, and uploads stable review JSON, delta JSON,
  SARIF, and Markdown artifacts.

- **MCP can explain review signals and discover retained analyses.** The new
  `repopilot_explain_review_signal` tool resolves a stored signal by `signal_id`,
  while `repopilot://analyses` lists retained scan/review handles newest-first.
  Finding explanations return explicit stored-only context when a safe live replay
  is unavailable instead of pretending the decision was reproduced.

- **MCP analyses are revision-bound, pageable, and size-bounded.** Tool results
  now carry a `workspaceRevision`; successful scan/review
  calls also return an `analysisHandle` retained for the eight most recent
  analyses. `repopilot_explain_finding` and `repopilot_context` accept that
  handle and reject it explicitly after workspace drift. Scan/review finding
  arrays support `offset`/`limit` pagination with total/next-page metadata,
  while `repopilot mcp --max-response-bytes` (1 MiB by default) bounds every
  serialized tool result. Existing report JSON and `structuredContent` shapes
  remain unchanged.

- **AI context now has one canonical machine-readable analysis artifact.**
  `repopilot ai context --format json` emits schema v3 using the same finding and
  decision records as scan, review, SARIF, and MCP, with explicit budget metadata,
  truncation state, and verification-plan counts. Markdown remains the default.

- **The v0.20 release contract is tracked in-repository.** The roadmap,
  performance benchmark matrix, and release scorecard define the
  product, engineering, and compatibility contract before implementation starts.

- **The real-repo validation zoo is now a release gate.** `release-contract.py`
  fails the release contract if `python3 scripts/zoo.py scan` fails (zero
  unlabeled default findings, zero stale expectations) whenever the 11 zoo
  repos are cloned under `.zoo/`, and `verify-release.sh` now clones them
  first so the gate runs for real during release verification. A new
  `docs/engineering/rule-scorecard.md`, generated by `python3 scripts/zoo.py
  scorecard [--write]` from committed zoo expectations and the rules
  reference doc, lists every rule's lifecycle, a reviewed-precision estimate,
  and false-positive debt; its freshness and `docs/README.md` link are also
  enforced by the release contract. No rule behavior changed.

- **Review-signal precision now has differential safe/unsafe coverage.** A new
  "review-zoo" fixture harness
  (`tests/fixtures/review-zoo/`, `tests/review_zoo.rs`) measures `repopilot
  review`'s signal precision boundary: for each of the boundary, behavioral,
  and taint-lite delta types, a `safe/` fixture that must produce zero review
  signals sits next to a minimal-edit `unsafe/` twin that must produce the
  expected signal. Runs unconditionally in `cargo test --all`. No review
  detector changes.

- **Findings now have occurrence identity and one canonical decision record.**
  Findings carry an `occurrence_key` and a canonical `decision` record
  (severity, confidence, evidence, recommendation, and a `verification_plan`
  placeholder for a future PR) shared verbatim across scan/baseline/review
  JSON, SARIF, MCP, and AI context. `occurrence_key` disambiguates findings
  that share a stable `id` — which can legitimately collide, since `id` is
  intentionally tolerant of line moves and literal-value churn — by hashing
  each finding's exact, unmasked evidence; two occurrences that share an `id`
  but differ in location or snippet now always get distinct
  `occurrence_key`s. Baseline matching is unchanged and still keys purely on
  `id`. Report schema advances additively to `0.21` (`0.16`-`0.20` readers
  still parse); AI-context JSON schema advances to `2`. No rule or baseline
  behavior changed.

- **Review now traces bounded dependency impact paths.** For
  each changed file, its direct (one-hop) and transitive (up to a
  configurable `review.impact_path_depth`, default `3`) dependents, plus a
  rolled-up affected-surface summary (impacted file count and distinct
  affected directories). Surfaced in console, markdown, and JSON output
  (`impact_paths`, `review.impact_path_depth`/`affected_files`/
  `affected_directories`); MCP's `repopilot_review_change` inherits it via the
  shared JSON. Computed from the same importer relation as the existing
  one-hop `blast_radius`, which is untouched — so risk scoring and existing
  blast-radius behavior are unchanged. Report schema advances additively to
  `0.22` (`0.16`-`0.21` readers still parse).

- **High-confidence findings now include deterministic verification plans.**
  Each `decision.verification_plan.steps` array contains one step per evidence
  entry naming its
  `file:line` and flagged snippet, one category-specific "what to check" step
  (Security/Architecture/CodeQuality/Testing/Framework), and a closing step
  documenting that the plan is static-evidence-only and isn't proof. No LLM,
  no randomness — a pure function of the finding, so the same finding always
  gets the same plan. Populated once, in `build_decision_record`, so every
  `DecisionRecord` consumer inherits it for free: scan/baseline/review JSON,
  SARIF, AI-context JSON, and MCP's `repopilot_explain_finding`. Console,
  Markdown, and HTML report output also render a `Verification:` block per
  finding. Absent (not `null`) for medium/low-confidence findings.

### Changed

- **Scan and review output is now verdict-first.** Console output starts with a
  `PASS`, `REVIEW`, or `BLOCK` decision and supports progressive summary,
  findings, and full-detail views. Machine-readable JSON and SARIF contracts and
  existing exit-code behavior remain compatible.

- **The CLI now guides users through the reduced, review-first command surface.**
  Top-level help, README, and workflow references consistently explain when to
  use `review`, `scan`, `snapshot`, `baseline`, AI context, and MCP, including
  changed-scope versus full-scan behavior. Removed legacy commands stay removed.

- **Review-signal verification is now a stable agent and CI contract.** Report
  schema advances additively to `0.23`, with deterministic verification-plan
  steps for definitely-sensitive review signals. Existing supported report
  readers remain accepted.

- **Review detectors now share one parse-once change-analysis pass.** The
  boundary, behavioral, algorithmic, and taint-lite
  detectors now run in one unified pass over each changed file's pre/post git
  content instead of two disconnected passes (boundary; then behavioral +
  algorithmic + taint together). Each side of the diff is read and
  tree-sitter-parsed at most once and shared across every detector that needs
  it (`ReviewSource::tree()` memoizes the parse), down from up to 3
  independent reads and 7 independent parses per file. No detector's matching
  logic changed and review output is identical for existing fixtures;
  `behavioral.rs`'s module doc now states its scope and limitations alongside
  the other three delta types.

- **Every registered rule now declares its analysis requirements.** The internal
  `RuleRequirements` contract covers execution scope, required fact kinds,
  lifecycle, cache policy, and produced output. The generated rules reference
  and rule catalog expose the summary, while findings and scheduler behavior
  remain unchanged.

- **Scan facts and parsed artifacts are shared across analysis consumers.** The
  scan fact model now acts as a shared `FactStore` and indexes one
  `ParsedArtifact` per analyzed source file. Artifacts preserve imports,
  runtime-deferred imports, conservative export facts, file-role evidence, and a
  compact syntax summary from the same parse-once view used by file audits.
  Existing findings, output schemas, CLI behavior, baselines, and MCP contracts
  are unchanged.

- **All analysis entry points now share one immutable session contract.** Scan,
  review, AI-context, baseline, and MCP requests execute through
  one immutable `AnalysisSession` that owns the target path, resolved workspace
  root, workspace revision, repository/scan configuration, and visibility profile.
  Existing CLI output, report schemas, finding IDs, baselines, and MCP tools are
  unchanged.

- **Changed scans patch the cached context graph incrementally.** Cache hits now
  patch graph nodes and outgoing edges for added, modified, and deleted files
  instead of rebuilding dependency
  edges from every cached node. Existing findings, output schemas, cache files,
  and CLI behavior are unchanged.

- **Analysis cache v2 now persists content-addressed parsed facts.** The cache
  stores facts in `.repopilot/cache/parsed_facts_v2.json`, allowing warm
  repo-context fact
  collection to reuse unchanged imports, exports, and syntax summaries without
  reparsing. Changed-scan misses populate the parsed-fact cache, warm hits
  restore complete `ParsedCacheV2` artifacts when available, corrupt or stale
  analysis-contract cache files are discarded without failing analysis, deleted
  changed files prune stale path/content entries, and file-role cache schema v8
  preserves the remaining `FileFacts` fields needed for warm/cold parity. The
  changed-scan cache telemetry now includes parsed-cache hits, misses,
  invalidations, corruptions, loaded entries, and written entries, making the
  cache-v2 signals available for the #270 benchmark matrix. Full-scan AST audit
  caching remains out of scope because those audits require the live
  tree-sitter tree, not only persisted summaries.

- **The scan engine now uses bounded, requirement-aware scheduling.** Text-only
  audits run before parsed audits, parsed consumers share one lazily initialized
  parse view, and project/framework audit registrations execute in parallel under
  the bounded rayon pool. A determinism test now covers 1, 2, and 4 worker
  threads, and the warm `scan_synthetic_480_files` benchmark reports no
  performance change with a measured peak memory footprint.

- **GitHub Release notes are now curated and structurally validated.** Notes come
  from `docs/releases/v*.md` files while `CHANGELOG.md` remains the full technical
  release journal.

- **Performance and determinism budgets are now enforced before release.** A shared
  `SyntheticSize` small/medium/large synthetic-repo generator
  (`tests/support/synthetic_repo.rs`) backs a new `cargo test --all` CI gate
  (`tests/perf_matrix.rs`) that verifies full-scan JSON stays identical across
  1/2/4 `RAYON_NUM_THREADS` on the small and medium fixtures, and that the
  parsed-cache v2 telemetry (#268) records hits, misses, and invalidations
  correctly across changed, added, and removed files. `benches/scan_bench.rs`
  adds warm full-scan benchmarks for the medium and large fixtures and
  cold/warm changed-review benchmarks for the small and medium fixtures, and
  `scripts/check-scan-performance.js` extends the release-only smoke gate with
  the same medium-scale scenarios. `docs/engineering/performance-budgets.md`
  records the initial baselines and budgets for every "to be baselined" v0.20
  matrix row. No engine behavior changed.

### Fixed

- **Agent-facing paths can no longer escape the selected workspace.** Shared
  root confinement rejects lexical traversal and symlink escapes, including
  requests whose final path does not yet exist. MCP and other agent-facing path
  consumers use the same boundary checks.

- **Sensitive evidence is consistently redacted from human-readable output.**
  Console, Markdown, HTML, AI-context, and review rendering now redact secret and
  private-key evidence, including verification text. JSON and SARIF retain their
  established machine-readable evidence contracts.

- **Parsed-facts cache writes recover safely from interrupted replacement.**
  Writes use staged replacement with backup recovery, discard corrupt state
  without failing analysis, and are covered by cache and CLI smoke tests on
  Linux, macOS, and Windows.

## [0.19.0] - 2026-06-29

### Added

- **MCP can now explain emitted findings by stable ID.**
  `repopilot_explain_finding` reads a file-scoped finding from the latest scan
  or review in the current MCP session, replays its stored Knowledge Engine
  inputs against the current workspace, and returns the emitted finding, stored
  provenance, full role/decision trace, and a deterministic `matched` or
  `drifted` comparison. Repository, workspace, Git-diff, and framework-project
  findings are rejected rather than replayed with incomplete file-only context.
  The tool rejects findings without schema-`0.20` decision provenance, enforces
  the MCP root boundary, and bypasses the session cache so a newer scan or review
  cannot reuse a stale explanation. If the same stable ID appears more than once
  in a report, callers can pass `evidence_path` and `line_start` to select one
  occurrence; ambiguous calls return structured candidates. CLI commands,
  scan/review schemas, finding IDs, baseline behavior, visibility, SARIF, and
  detector decisions are unchanged.

- **Findings now preserve replayable Knowledge Engine decision provenance.**
  Knowledge-aware findings add optional `provenance.knowledge_decision` data
  containing base severity, signal id, action, decided severity, and reason.
  Enrichment and detector provenance overrides preserve the replay record.
  Scan/review report schema moves from `0.19` to `0.20`; readers continue
  accepting `0.16` through `0.19`. Finding IDs, baseline matching, visibility,
  risk scoring, SARIF behavior, and detector decisions are unchanged.

- **Rule decisions now expose an ordered, evidence-backed trace.** The Knowledge
  Engine has one trace-producing path that records rule lookup, configured
  applicability checks, the supplied base severity, every override in declaration
  order (including unmatched and test-skipped entries), severity transitions, and
  the final decision. Existing `decide*` APIs remain wrappers over the same path,
  so explanation cannot drift from scan behavior. Normal scan and review paths
  keep trace recording disabled and do not allocate trace strings or vectors.
  `repopilot_explain_file` now adds file-role evidence from the context
  classifier, including executable-package manifest context, a final
  default-profile visibility step, and explicit scope limits: repository graph context,
  `repopilot.toml` rule overrides, local feedback, baseline state, and full scan
  filtering are not applied. The MCP tool uses detector-specific signal base
  severity when known, then falls back to registry default severity for known
  rules. This is additive explain/MCP JSON; scan, review, SARIF, baseline,
  receipt, finding IDs, severity decisions, and visibility behavior are
  unchanged.

- **File-role classification now preserves explainable evidence.** The detailed
  classifier records one typed evidence entry for every assigned role, including
  whether it came from a path, content/framework marker, package manifest,
  shared context signal, mixed evidence, or the unknown-role fallback.
  Changed-scan file-role caches persist this evidence under cache schema v7 so
  later explain/decision-trace surfaces can show why a role matched without
  copying classifier heuristics. Existing role decisions, finding severity,
  visibility, and report schemas are unchanged.

- **The real-repo zoo now records snapshots and human-reviewed dispositions.** A
  curated manifest of 11 real open-source repositories is scanned reproducibly
  via `scripts/zoo.py`, with default-visible snapshots committed under
  `tests/zoo/snapshots/`. A tracked `tests/zoo/expectations/<repo>.toml` layer
  (one versioned file per manifest repo) sits alongside those snapshots:
  snapshots answer *what RepoPilot emitted*, expectations answer *how a human
  reviewed it*. Every default-visible finding must be exhaustively labeled
  `actionable`,
  `valid-but-accepted`, or `false-positive` with a non-empty reason; selected
  strict findings act as `selective` recall anchors that fail if they disappear.
  `python3 scripts/zoo.py scan` now validates labels and reports snapshot drift
  and expectation failures (unlabeled / stale / duplicate / invalid / ambiguous /
  missing-anchor / known-false-positive) on separate channels; `triage` prints
  unlabeled findings with evidence and a copy-paste `REVIEW_REQUIRED` skeleton
  (never guessing a disposition); `report` adds a reviewed signal-quality summary
  (actionable/accepted/false-positive totals, a reviewed precision *proxy*, and an
  actionability rate). The matcher disambiguates findings that share a stable id
  via line, so distinct occurrences are never merged. Labels never suppress
  analyzer output — `false-positive` is surfaced as calibration debt, not a
  suppression — and `--bless` never writes human labels. Hermetic
  `zoo_expectations_contract` test covers the pure parse/match/render helpers; the
  real zoo stays opt-in behind `REPOPILOT_ZOO=1`.

- **`repopilot ai context --format json`** emits a structured, deterministic JSON
  handoff so agents get the same facts the Markdown brief carries without parsing
  Markdown, matching the JSON the MCP tools already return. Each finding includes
  the evidence an agent needs — stable id, severity/confidence, `risk` (score,
  priority, signals), description, recommendation, docs URL, and the full
  `evidence` list (path, line range, snippet) — not just a title. Like the
  Markdown brief it is **budget-aware**: findings are ordered by risk and added
  until the serialized output reaches `--budget`, and the document reports
  `truncated`, `findings_included/omitted`, and `plan_clusters_included` so the
  budget is honest rather than advisory. `approx_tokens` is measured from the real
  (pretty) output. `risk.level` is a machine token (`moderate`) alongside the
  display `risk.label` (`🟡 MODERATE`). Markdown stays the default; `--no-header`
  and `--no-task` apply to Markdown only (JSON is always fact-only), and JSON
  never mixes the stderr token breakdown in. Pinned by a golden snapshot and
  end-to-end CLI tests.

### Changed

- **The `repopilot_context` MCP tool now includes the repository facts summary**
  (aggregate file, line, and language stats), matching `repopilot ai context`. The
  tool previously rendered without facts despite documenting a fact-only brief, so
  agents calling it received a thinner context than the CLI; they now get the same
  aggregate stack/size picture.

- **Release verification now runs both performance guard scripts.** The existing
  full-scan smoke benchmark is wired into `npm run scan:performance` and the
  local release gate now runs it next to the changed-review performance check, so
  the release checklist matches the shipped scripts.

- **Agent-facing docs now document the false-positive/noise-reduction workflow.** MCP docs and AI-context workflow docs now call out strict-mode recall, exact duplicate aggregation, changed-scan limits, and the need for false-negative guard tests before hiding or downgrading signals.

- **`language.javascript.runtime-exit-risk` downgrades `process.exit(...)` in a
  CLI tool's command handlers instead of surfacing them as a default High.** A
  command handler — a file in a `commands/` directory whose package declares an
  executable (`package.json#bin`, or a Cargo `[[bin]]`/`src/bin` target) — owns
  its own exit code, so its `process.exit` is the intended boundary the rule's
  own guidance asks for. The scanner resolves each file to its *nearest* package
  and, when that package is a CLI tool and the file is a command handler, tags it
  with a new `cli-executable` role; the knowledge pack then **downgrades the
  finding to Low** (hidden by default, still shown under `--profile strict`)
  rather than suppressing it in the detector, so the signal stays recoverable.
  The exemption is deliberately narrow — it pairs path evidence (`commands/`)
  with manifest evidence (`bin`), so a CQRS-style `domain/commands/` in a non-CLI
  package, and a reusable module (`lib/`, `utils/`) inside a CLI package, both
  keep their default-visible High. Measured on the real-repo zoo, this took the
  `ignite` CLI from 9 default-visible findings to 0 (all retained as Low in
  strict), with no loss of the genuine library-level exits elsewhere.

- **`language.python.exception-risk` no longer surfaces `assert` and `raise
  NotImplementedError` by default.** An `assert` (commonly type-narrowing or an
  internal invariant) and `raise NotImplementedError` (the idiomatic
  abstract-method declaration) are overwhelmingly intentional, so the knowledge
  pack now downgrades both to low — hidden in the default profile, still shown
  under `--profile strict`. The broad `except:` handler stays the default-visible
  signal. Measured on the zoo, default-visible exception-risk findings dropped
  from 107 to 1 (fastapi 63→0, wagtail 44→1), with all signals retained in strict.

- **`language.javascript.runtime-exit-risk` no longer flags `throw new
  Error(...)`.** A `throw` is recoverable control flow, not a runtime exit, and a
  generic thrown error is idiomatic everywhere — yet the rule flagged every one
  in any file under a `packages/`/`lib/`/`core/` path, so in monorepos it fired
  on essentially every module. The rule now matches only `process.exit(...)`
  (the genuine host-process termination) and is retitled "Risky JavaScript
  runtime exit". Measured on the real-repo zoo, this removed 113 of 124 findings
  (excalidraw 76→1, changesets 38→1) with no loss of true signal.

### Fixed

- **Workspace-dependent MCP tools no longer return stale session results.**
  Removed the arguments-only in-process result cache from
  `repopilot_review_change`, `repopilot_context`, and
  `repopilot_explain_file`. Each call now observes current source files,
  manifests, configuration, feedback, ignore state, and Git changes, while
  successful scan/review calls keep `last-scan` and `last-review` synchronized
  with the exact returned result. `repopilot_scan` retains its separate
  persistent cache with Git/config/input fingerprint validation. MCP schemas,
  CLI behavior, findings, baselines, SARIF, and report schema `0.20` are
  unchanged.

- **Finding analysis scope now comes from the audit execution boundary.**
  File, project, and framework runners stamp `file`, `repository`, and
  `framework-project`; graph/coupling paths explicitly stamp repository scope.
  Registry enrichment preserves this value instead of deriving it from
  `signal_source`, so project text heuristics such as
  `architecture.too-many-modules` cannot enter file-only replay. Signal source,
  severity, confidence, visibility, finding IDs, schema `0.20`, baseline
  behavior, and detector decisions are unchanged.

- **Real-repo zoo scans now build and run the current workspace RepoPilot by
  default.** `python3 scripts/zoo.py scan` invokes Cargo once, uses the
  executable Cargo reports, and prints scanner provenance before scanning so
  stale `target/release` or `target/debug` artifacts can no longer make the gate
  pass silently. Explicit external binaries remain supported with `--repopilot`,
  but they are version/report-metadata checked and require
  `--allow-version-mismatch` for intentional cross-version runs.

- **`language.javascript.runtime-exit-risk` (and other generated-file-aware
  rules) no longer flag vendored/generated bundles such as Emscripten/WASM
  glue.** An Emscripten `process.exit` shim in compiled WASM bindings is not the
  reusable-library runtime-exit hazard the rule targets — the file is generated
  output, not hand-maintained source. Generated-file detection now recognizes
  these bundles by their Emscripten runtime marker or a bare, whole-file
  `/* eslint-disable */` banner as the first line (a signature hand-written code
  does not use), classifying them with the existing `generated` file role so the
  rules that already opt into `suppress_generated` skip them. A scoped
  `eslint-disable` for specific rules (or one that is not the first line) is left
  as ordinary production code. Measured on the real-repo zoo, this removed
  excalidraw's default-visible `woff2-bindings.ts` runtime-exit finding.

- **`security.secret-candidate` treats an Algolia DocSearch `apiKey` as a
  Low-confidence (strict-only) finding instead of a default-visible secret.** The
  frontend search widget is configured with Algolia's **search-only** API key,
  which is public by design — it ships in the browser bundle — so flagging it as a
  committed secret is noise. A DocSearch block is identified by its signature trio
  (`algolia` + `appId` + `indexName`); only the `apiKey` field in such a file is
  downgraded, so a real credential elsewhere in the same config still flags High,
  and the value remains visible under `--profile strict`. Measured on the
  real-repo zoo, this removed excalidraw's default-visible Docusaurus search-key
  finding while retaining strict-profile review.

- **`language.managed.fatal-exception-risk` no longer surfaces placeholder/fatal
  throws in build-tooling or test-support modules by default.** A `TODO()` or
  `throw` in a Gradle convention plugin (`build-logic/` / `buildSrc/`) fails the
  build by design, and one in a dedicated test-double module (a `testing` source
  tree such as `core/testing/`, which lives under `src/main` so it is not a test
  file) is test plumbing — neither is the runtime hazard the rule targets. Two
  file roles, `build-tooling` and a managed-language `test-support` extension
  (previously Rust-filename only), tag these modules; the knowledge pack
  downgrades the finding to Low for both — hidden by default, kept under
  `--profile strict` — while the file keeps its production role for every other
  rule. Changed-scan file-role caches are bumped so upgrades do not reuse stale
  role classifications. Genuine unfinished application code (e.g. a
  `TopicUiState.Error -> TODO()` in a feature screen) stays default-visible.
  Measured on the real-repo zoo, this took the nowinandroid Android app from 3
  default-visible findings to 1, with all signals retained in strict.

- **`architecture.circular-dependency` no longer counts TypeScript/JavaScript
  type-only imports/exports as runtime cycle edges, including inline specifiers
  like `import { type A, type B }`.** The compiler erases type-only imports, so a
  cycle that exists solely through them is not a real dependency in any sense. A
  module imported type-only (and never as a value — a mixed `import { type A, B }`
  or a dynamic `import()` keeps the runtime edge) is subtracted from cycle
  detection while staying a full edge for coupling, fan-out, and dead-module
  analysis. Changed-scan file-role caches and context-graph caches are bumped so
  upgrades do not reuse stale TS/JS graph edges from previous versions. Unlike a
  Python function-body deferred import — which runs lazily and so is still
  surfaced as an informational Low cycle — a purely type-only cycle is erased at
  compile time and is suppressed outright, in the default profile and under
  `--profile strict`. Measured on the real-repo zoo, this removed wagtail's four
  default-visible type-only cycles (its `CommentApp`/`Sidebar`/`StreamField`
  client components, 6 → 2 default; 15 → 11 strict), with the genuine Python
  cycles retained.

- **`security.env-file-committed` is now content- and confidence-aware for shared
  `.env.development` / `.env.production` / `.env.staging` files.** Local `.env`
  and `.env.local` files are still flagged on sight, but shared build variants are
  inspected: ordinary public build config is skipped, ambiguous public browser
  credentials such as Firebase web config are Low confidence (hidden by default,
  retained in strict), and explicit sensitive keys such as `PASSWORD`,
  `CLIENT_SECRET`, `AUTH_TOKEN`, or `PRIVATE_KEY` stay High confidence even with a
  public framework prefix like `VITE_`/`NEXT_PUBLIC_`. Measured on the real-repo
  zoo, this removed both of excalidraw's default-visible env-file findings while
  retaining strict-profile review of the public credential-shaped config and still
  flagging genuine committed secrets.

- **`security.secret-candidate` no longer misreads namespace path qualifiers as
  hardcoded secrets, and lowercase slug-like values are strict-only Low.** A
  `key::Rest` path qualifier (a Rust/C++ enum or type path such as
  `Token::RecursiveSuffix`) was parsed as a `token: <secret>` assignment. Values
  made only of lowercase words joined by `-`/`_` (for example
  `excalidraw-oai-api-key`) are now downgraded to Low confidence instead of
  removed, so default output hides storage identifiers while `--profile strict`
  still retains passphrases and token-like slugs. Genuine mixed-case/digit
  credentials stay High and default-visible. Measured on the real-repo zoo, this
  removed ripgrep's 2 default-visible findings (`glob.rs` enum paths) and hid 1
  excalidraw storage-key slug from default output while retaining it in strict;
  eShopOnWeb's 7 genuine hardcoded credentials were correctly retained.

- **`repopilot_scan` MCP disk caching no longer serves stale scan reports after
  agent edits.** The scan tool now bypasses the MCP session cache, keys disk
  entries from the git-root working tree, stores entries under Git-owned
  metadata instead of the working tree, and invalidates when a changed-scope base
  ref resolves to a different commit or when path-discovered config,
  `.repopilot/feedback.yml`, `.repopilotignore`, or effective Git/ignore-file
  inputs change. Corrupt cache files are ignored and recomputed, and retention
  keeps at most 32 valid scan reports per repository cache directory.

- **Scan pipelines now collapse only exact duplicate finding emissions, not stable-baseline-key collisions.** Full and changed scans aggregate repeated emissions for the same rule, file, line, snippet, and compatible metadata before risk scoring, preserving a single finding with distinct evidence. The guard deliberately ignores `Finding::id` as a dedupe identity because that id is line-insensitive and literal-normalized for baseline stability; separate occurrences such as two hardcoded secrets on different lines remain separate findings and still contribute independently to counts, hotspots, and risk overlays.

- **`testing.source-without-test` no longer flags documentation example code or standard Python entrypoints.** A `docs_src/` tree (an unambiguous documentation name) is skipped wherever it appears, and a `docs/` directory is skipped at a package root (repo root or a monorepo package such as `packages/<pkg>/docs/`) — but a `docs` module *nested inside a source tree* (`src/docs/`, `lib/docs/`, `app/docs/`) stays visible, since in a document-management app that is ordinary production code. The standard Django entrypoints `manage.py`/`wsgi.py`/`asgi.py` are also exempt (the analogue of the already-skipped `__main__.py`). A bare `apps.py` is deliberately *not* skipped by name: the filename alone is not evidence of a declarative `AppConfig` stub (it can carry a `ready()` with real startup behaviour, or be an ordinary module), so skipping it would hide untested production code. Measured on the real-repo zoo, this took fastapi's strict-profile count from 389 to 36 (its `docs_src/` tutorial tree was 349 of those findings) and wagtail's from 671 to 668, with no change to any default-visible output.

- **`architecture.circular-dependency` now handles Python deferred imports consistently across full scans and changed-scan cache hits.** Deferred imports that resolve to a file already reached by an eager import no longer strip that eager edge, context-graph and per-file caches now preserve `deferred_imports`, and deferred-only cycles are retained as Low severity so they are visible under `--profile strict` without becoming default-visible module-load cycles. The per-file cache schema was bumped (3→4) so a cache written before `deferred_imports` existed is rejected and re-analyzed rather than rehydrated with an empty list — which would have dropped the deferred edges and resurrected the phantom cycle on the next cache hit. A strongly-connected component that only forms in the full graph because a deferred edge widened a component that already contains an eager cycle is no longer labelled "deferred-only": the eager sub-cycle is reported as High and no misleading Low finding is emitted for the larger component.

- **`architecture.circular-dependency` no longer reports cycles that exist only through a deferred (function-body) import.** Importing a module *inside a function* is the idiomatic way Python breaks a load-time import cycle — the import runs only when the function is called, so it forms no module-load cycle. The coupling graph still records these as edges (a real, if lazy, dependency that `dead-module`/`excessive-fan-out` must see), but cycle detection now subtracts them, so a deferral is no longer flagged as the very cycle it was written to break. A module imported both eagerly and lazily keeps its eager edge. Measured on the real-repo zoo, this took wagtail from 15 default-visible circular-dependency findings to 6 (all genuine module-level cycles) with `dead-module`/fan-out counts unchanged; fastapi's count rose 1→2 as a real `_compat` cycle, previously masked inside a larger strongly-connected component, is now reported on its own.

- **`language.rust.panic-risk` downgrades a type-inferred `"literal".parse().unwrap()` to Low instead of a visible High.** Parsing a string *literal* (e.g. the default colour/spec tables many crates build with `"path:fg:magenta".parse().unwrap()`) parses authored input — it can still panic (`"999".parse::<u8>()`), but as a deterministic bug caught on the first run, not a runtime panic from external input — yet the `.parse(` external-input signal pushed these to a visible High. The rule now **downgrades** such a call to Low (hidden in the default profile, kept under `--profile strict`) rather than removing it, via a structural syntax-tree check plus a text fallback for the macro form (`vec!["x".parse().unwrap(), …]`) whose body is an unparsed token tree. Only the type-inferred `.parse()` is downgraded: an explicit `.parse::<T>()` is a deliberate typed conversion and a `.parse()` on a runtime value (`raw.parse()`) both keep their default-visible severity. Measured on the real-repo zoo this hid all 5 false positives in ripgrep's `printer/color.rs` from the default profile.

- **`language.rust.panic-risk` no longer treats `panic!`/`unwrap` in Rust test-support modules as production risk.** A `testutil.rs`/`test_utils.rs`/`test_support.rs`/`test_helpers.rs` file is test infrastructure compiled in normal builds (so not behind `#[cfg(test)]`), where `panic!`/`unwrap` are assertion plumbing. Rather than reclassify it as a *test file* globally (which would change every rule), the scanner now tags it with a dedicated `test-support` role *alongside* its production role, and only the panic-risk knowledge pack opts in: `unwrap`/`expect`/`panic!` are **downgraded to Low** — hidden in the default profile but kept under `--profile strict` (the high-recall mode), since the module still compiles in normal builds and the filename alone is not enough evidence to delete a finding outright. Every other rule still sees a normal production file. The collision-prone `test_*` prefix is excluded so production modules like `test_edges.rs` are unaffected. This hid the 5 false positives in ripgrep's `searcher/src/testutil.rs` from the default profile; combined with the literal-parse fix, ripgrep drops from 14 default-visible panic-risk findings to 4 (the genuine library-level `panic!`/`unwrap` calls) while strict still surfaces all of them.

- **`security.secret-candidate` no longer flags high-entropy tokens embedded inside URL values.** A Firebase Storage download URL contains a `?token=<UUID>` query parameter that looks exactly like a secret assignment, but a URL is not a hardcoded credential. The detector now checks whether a matched key (e.g. `token`) falls inside a URL string literal on the same line (between an opening quote and the key, there is a `https://` or `http://` prefix) and skips it. This removed 25 false positives from the nowinandroid zoo repo (all from `topics.json` Firebase image URLs) while leaving eshoponweb's 7 legitimate hardcoded secrets (JWT keys, passwords, connection strings) untouched. URL-embedded patterns like `?alt=media&token=<UUID>` are now silently ignored; a real `auth_token: "fixtureToken-..."` assignment outside a URL still fires.

- **`security.secret-candidate` no longer flags `SCREAMING_SNAKE_CASE` env-var names passed as string literals.** `envvar="GITHUB_TOKEN"` — an argument that references an env var by name — was treated as a secret value because `token` matched a key and `GITHUB_TOKEN` passed the entropy test. An all-caps identifier that contains an underscore is now recognized as an env-var name reference, not a secret value. The underscore requirement is deliberate so that genuinely all-caps alphanumeric secrets without underscores (e.g. an AWS access key id `AKIA…`) still fire.

- **`security.secret-candidate` skips files whose path contains `tutorial`.** Tutorial and docs-src files in frameworks like FastAPI (`docs_src/security/tutorial*.py`) intentionally contain example secret keys that are teaching material. The path-based skip list (already covering `test`, `example`, `fixture`, `mock`) now also covers `tutorial`, removing 4 FPs from fastapi without affecting any real credential detection.

- **`architecture.package-boundary-violation` no longer flags deep imports into
  a package that publishes a wildcard `exports` subpath.** When a workspace
  package's `package.json` declares `"exports": { "./*": ... }`, the author has
  explicitly published every subpath as public API, so a sibling importing
  `@scope/pkg/foo` (resolved to `pkg/src/foo`) is not reaching past a boundary.
  The detector now reads the `exports` map during workspace detection and
  suppresses violations into such packages. Caught by the real-repo zoo:
  excalidraw dropped from 317 false positives to 0; packages without wildcard
  exports keep their boundary.

## [0.18.0] - 2026-06-18

### Fixed

- **`language.rust.panic-risk` no longer escalates a literal
  `Regex::new("…")`/`Selector::parse("…")` to a visible High.** A regex or CSS
  selector built from a string *literal* only fails on a malformed
  compile-time pattern — a deterministic programmer error any test catches, not
  a runtime panic risk from external input — yet on scraper-shaped files the
  context-driven escalation pushed these to a **visible High**. A structural
  syntax-tree check now skips an `unwrap`/`expect` chained onto a literal
  `Regex::new`/`Selector::parse` (handling the multi-line
  `Regex::new(\
    r"…",\
).unwrap()` form the previous text heuristic could
  not see); a pattern built from a runtime value still stays a panic risk.
- **`architecture.dead-module` no longer claims High confidence on monorepo
  files whose importers it cannot resolve.** The "nothing imports this file"
  safety-net only weakened its claim on unresolved *relative* imports, so a
  workspace/monorepo whose internal imports are absolute or package-style
  (`from app.services import x`, the `@/…` path alias, multi-crate Rust paths)
  looked like a fully-resolved graph and every unreferenced file was reported at
  **High**. The resolver now also records an unresolved import as graph-incomplete
  evidence when it is a recognized alias or its leading segment names a directory
  that actually exists in the repository — a workspace package it could not wire
  up — while genuine third-party packages (`react`, `numpy`) stay out. With the
  graph provably incomplete the finding drops to **Low** confidence (the prior
  demotion silently collapsed back to High because `Medium` is the registry's
  "use the default" sentinel), and it is suppressed entirely when an unresolved
  import's final path or dotted segment matches the candidate file's name. On a
  sampled monorepo this moved 61 dead-module findings from High to Low; a cleanly
  resolved repository is unaffected and keeps High-confidence claims. Resolved
  edges (cycles, fan-out) are unchanged — only absence claims are weakened.
- **Rust production modules named `test_*.rs`/`*_test.rs` are no longer silently
  dropped from the scan.** The low-signal path filter applied the singular
  `test_`/`_test` name conventions (Python/Go/JS) to `.rs` files too, so ordinary
  Rust modules such as `test_edges.rs` and `source_without_test.rs` were excluded
  from every audit and from the import graph — matching the gap the refined
  `is_test_file` already closed. For `.rs` files only the plural Rust forms
  (`tests.rs`, `*_tests.rs`) and the `tests/` directory now mark a file as
  low-signal; non-Rust conventions are unchanged.
- **`security.secret-candidate` no longer flags shell expansions or
  inline-test fixtures.** A value that is a shell command substitution
  (`token="$(...)"`, backticks) or a variable expansion is a captured value,
  not a literal secret — and the value is now extracted from its first quoted
  segment, so a trailing line continuation (`PASSWORD="$PGPASSWORD" \`) or a
  Rust `.to_string()` suffix no longer defeats placeholder detection. Secret
  candidates inside an inline `#[cfg(test)]` module (e.g. `password: "short"` in
  a unit test) are also skipped now: the file-path test skip only caught whole
  test files, missing inline test modules in production sources. Real
  assignments in production code are unchanged.
- **`architecture.dead-module` no longer flags Cargo build scripts or
  React/Vite entrypoints.** Entrypoint detection is consulted by the import
  graph after per-file content has been dropped, so it must work from the
  filename alone — but the content-only `fn main()` check meant a `build.rs`
  (`fn main()` present, content unavailable) was reported as a dead module, and every `src/main.tsx`/`index.tsx` Vite/React entry was treated as ordinary
  importable code. `is_app_entrypoint` now recognises `build.rs` and the
  `.tsx`/`.jsx` entry filenames by name, independent of content.
- **`language.rust.panic-risk` no longer escalates a serde *serialization*
  unwrap to High.** `serde_json::to_string(&value).unwrap()` (and `to_value`,
  `to_vec`, `to_writer`, and the YAML/TOML equivalents) serializes an owned,
  in-memory value — an in-process, effectively-infallible operation — yet the
  `serde_json`/`json` external-failure signals escalated it to a **visible High**
  in the default profile, the same way a genuine parse of untrusted input is.
  On real services that persist structured data this was the dominant
  panic-risk false positive. A serialization unwrap is now the ordinary
  (Medium, hidden-by-default) panic risk; *deserialization*
  (`from_str`/`from_slice`/`from_reader`/`from_value`) still escalates to High
  and stays visible.
- **`language.rust.panic-risk` no longer escalates a poisoned-mutex unwrap to
  High just because the lock is named `db`.** A `Mutex`/`RwLock` field called
  `db`/`conn`/`pool` (`self.db.lock().unwrap()`) matched the external-failure
  keyword list (`db.`, `conn.`, `pool.`) and was reported as a **visible High**
  finding in the default profile, even though a lock acquisition is an in-process invariant, not an external I/O or database call. A `.lock()` unwrap
  is now treated as the ordinary (Medium, hidden-by-default) panic risk it is;
  real external-failure unwraps (`.parse()`, `fs::`, query/request paths) still
  escalate to High and stay visible.
- Default finding visibility is now lifecycle- and provenance-aware: low-confidence
  and experimental heuristics stay hidden even when risk scoring ranks them highly, while stable import-graph risks, validated security findings, direct
  runtime evidence, and High-confidence manifest-backed package-boundary
  violations remain visible. `--profile strict` still preserves the complete
  finding set and existing finding IDs/report schemas are unchanged.
- **Rust inline tests no longer poison file-role classification.** A file was
  treated as a *test file* whenever it carried inline tests
  (`has_inline_tests`), but in Rust a `#[cfg(test)] mod tests` block is
  idiomatic in ordinary production modules. This mislabeled most of the codebase
  as test code and made every production-to-production import look like a leak:
  on RepoPilot's own tree `architecture.test-leak` dropped from **294 findings
  to 0**. File role is now decided purely by path/name conventions; the
  inline-test flag stays a separate coverage signal. The singular `test_*`/
  `*_test.rs` Rust name patterns (which are Python/Go/JS conventions and collide
  with production modules like `test_edges.rs` and `source_without_test.rs`) no
  longer classify a `.rs` file as a test — real Rust test files use `tests/`,
  `#[cfg(test)]`, or the plural `*_tests.rs`/`tests.rs`.
- **`architecture.dead-module` no longer flags non-code files.** Docs, config,
  stylesheets, lockfiles, images, and shell scripts (Markup / Shell / Unknown
  language families) are never "imported", so they always had `fan_in=0` and
  were all reported as dead — on real repositories this meant every
  `.claude/*.md`, `*.css`, `*.json`, lockfile, and image. The rule now only
  considers languages the resolver actually wires up (Rust, TS/JS, Python, Go,
  JVM). On three sampled multi-language repos this removed 72–86% of the
  `dead-module` findings.
- **`architecture.dead-module` no longer flags live modules wired with
  `#[path = "..."] mod x;` or `include!("...")`.** The Rust import resolver now
  follows both, so files such as `language_risk/{go,js,managed,python}.rs` and
  the `output/*/sections/*.rs` include-targets are correctly seen as reachable.
  Files that carry their own inline tests are also exempt from `dead-module`,
  since their only importer is often a `#[cfg(test)]` declaration whose edge is
  excluded from the production graph.
- **`language.rust.panic-risk` no longer reports `panic!`/`unwrap`/`expect`
  inside `#[cfg(test)]` blocks.** Test bodies are expected to panic; the AST
  walk now skips `#[cfg(test)]`/`#[test]` items so only production panic risks
  remain.
- Imports gated by `#[cfg(test)]` are kept out of the import graph entirely, so
  test-only `use` statements can no longer form phantom
  `architecture.circular-dependency` edges between production modules.
- `architecture.deep-directory-nesting` now measures nesting depth relative to
  the scan root, so scanning a repository by an absolute path no longer counts
  the directories above the repository and over-reports every file as deeply
  nested.

### Changed

- `architecture.package-boundary-violation` now **auto-enables on a detected
  workspace** — npm/yarn, pnpm, Cargo, or Go (`go.work`). Each workspace package
  is treated as a boundary, so reaching into another package's internals (anything but its `index.ts`/`mod.rs`/`lib.rs` public entry) is flagged
  without any configuration, at **High** confidence because the boundary is
  declared by the repository's own manifests. Explicit `[architecture]
  package_roots` still take priority and keep the Medium default confidence;
  with neither a workspace nor config the rule stays silent. A non-workspace repository (including RepoPilot itself) is unaffected.
- Configuration discovery now walks up from the current directory to the git
  root (stopping at `.git` or the filesystem root) looking for `repopilot.toml`,
  so running RepoPilot from a subdirectory picks up the repository's config
  instead of silently using defaults. An explicit `--config <path>` still wins
  and is never affected by discovery.
- Architecture audits (`circular-dependency`, `excessive-fan-out`, `dead-module`, `test-leak`, `layer-violation`, `package-boundary-violation`) now pinpoint the exact import statement lines in their evidence snippets instead of defaulting to line 1, using language-aware AST extraction across all supported languages.
- Internal: rewrote the strongly-connected-components (Tarjan) search from a recursive `visit` to an explicit loop with a call stack. This prevents stack overflows on pathological dependency graphs (e.g. 10k deep chains) while returning byte-identical results.
- Internal: extracted the AST function-boundary walker shared by the
  `long-function` and `complex-function` audits into `function_spans`, so both
  agree on what a "function" is across the supported languages. `long-function`
  behavior is unchanged (parity tests hold).
- Internal: added a golden before/after harness for the `review` change signals
  (`tests/fixtures/review/<family>/<scenario>/`). Each fixture commits a
  `before/` tree, overlays an `after/` diff, runs the real
  `repopilot review --format json`, and matches the emitted tiered signals
  against an `expected.json` of `expect`/`forbid` constraints. Seeded with one
  proven-firing fixture per family (taint, boundary, behavioral, algorithmic);
  the matrix grows by dropping in directories.
- Internal: added true-positive/false-positive fixtures for the five
  convention-shaped heuristic rules that were previously unfixtured
  (`architecture.too-many-modules`, `architecture.deep-directory-nesting`,
  `architecture.deep-relative-imports`, `architecture.barrel-file-risk`,
  `testing.source-without-test`), pinning their behaviour under the rule
  quality gate. The fixture harness now scans with `detect_missing_tests`
  enabled (matching a real default scan) so the testing audits are exercisable.
- Internal: the rule fixture coverage test now evaluates the whole registry in
  one aggregate gate (`evaluate_rule_fixtures(None, …)`) instead of only the
  rules listed in manual category arrays, so a fixture can no longer fall
  outside the harness by being left off a list. A fixture directory whose name
  matches no registered rule is now a hard error rather than being silently
  skipped, and the test reports which preview/experimental rules still lack
  fixtures.
- Internal: added true-positive/false-positive fixtures for seven previously
  unfixtured web framework rules (`framework.js.var-declaration`,
  `framework.js.console-log`, `framework.react.class-component`,
  `framework.react.prop-types`, `framework.react-native.inline-style`,
  `framework.react-native.flatlist-missing-key`,
  `framework.rn-new-arch-incompatible-dep`). The false-positive fixtures pin the
  known safe shapes — `var`/`console.log` in identifiers or comments,
  `prop-types` absent from a TypeScript project, a `StyleSheet` instead of an
  inline style, a `FlatList` with a `keyExtractor`, and a New-Architecture
  compatible dependency — so the text-/AST-lite matchers stay honest.
- Internal: added true-positive/false-positive fixtures for six previously
  unfixtured code-quality, comment-marker, and Django rules
  (`code-quality.complex-file`, `code-quality.deep-control-flow`,
  `code-marker.todo`, `code-marker.fixme`, `code-marker.hack`,
  `framework.django.raw-sql-query`). The false-positive fixtures pin the known
  safe shapes — a flat low-density file, control flow sitting exactly at the
  nesting limit, a marker keyword appearing only in a string literal or
  identifier rather than a comment, and a parameterized `cursor.execute(sql,
  params)` query — leaving only `architecture.large-file`,
  `architecture.layer-violation`, and `testing.missing-test-folder` uncovered.
- Internal: added true-positive/false-positive fixtures for `architecture.large-file`
  (the false positive sits exactly on the 300-line threshold to pin the
  off-by-one boundary) and `testing.missing-test-folder` (the false positive is a
  project with a `tests/` directory). With these, every Preview/Experimental rule
  now has true-/false-positive coverage: the fixture coverage report drops to
  zero gaps. `architecture.layer-violation` is purely config-driven — it emits
  nothing without `[[architecture.layers]]`, which the default-config fixture
  engine cannot supply — so it stays covered by `tests/architecture_opt_in_rules.rs`
  and is allow-listed in the coverage report rather than duplicated.
- Internal: the `review` golden harness now models **deletions and renames**.
  `expected.json` takes an optional `delete` array of repo-relative paths removed
  from the working tree after the overlay (a rename is `delete` of the old path
  plus the new path in `after/`); `after/` is now optional for pure-deletion
  scenarios. Backwards-compatible — fixtures without `delete` behave as before.
  Five scenarios were seeded: deleting a `src/auth/**` file still flags the
  security boundary, deleting a `*.test.ts` flags removed coverage, moving an auth
  file flags both old and new paths, a local-variable rename stays silent, and a
  >5-file/>200-line data diff trips only the volume/noise note. (A lockfile-only
  change is *not* noise — lockfiles classify as a supply-chain boundary in the
  definitely-sensitive tier — so the planned `noise/lockfile-only` fixture was
  dropped in favour of the real large-diff case.)
- Internal: added a golden snapshot for the AI context brief
  (`tests/ai_context_golden.rs`). It scans one committed sample project
  (`tests/fixtures/projects/ai-context-sample`), applies the default visibility
  profile, and snapshots `output::ai_context::render` for the default and
  `--focus security` variants, so a change to the agent-facing brief is a
  reviewed diff. Determinism is via normalization (scan wall-clock zeroed,
  context-graph cache line and approximate token count pinned, crate version
  templated); bless with `REPOPILOT_UPDATE_GOLDEN=1`. A companion MCP unit test
  asserts `repopilot_context` returns its declared `{ markdown }` output shape.
- Internal: added `scripts/check-scan-performance.js`, a release-checklist smoke
  test mirroring `check-review-performance.js`. It builds the same synthetic
  480-file corpus as `benches/scan_bench.rs` and asserts the warm scan
  wall-clock median stays under a generous budget (default 3000 ms, overridable)
  — a coarse guard against gross regressions, not a CI criterion gate.
- Internal: documented the test-fixture families and how to add/update them in
  `tests/fixtures/README.md`.

### Added

- Added `code-quality.complex-function` (preview): a per-function cognitive-complexity rule that weights **nesting depth** rather than counting
  branches flatly. A deeply nested handler is flagged while a wide-but-flat
  `switch`/`match` dispatcher is not — the case where the file-level
  `code-quality.complex-file` over-reports. Nested closures are scored
  independently rather than folded into their enclosing function. Hidden in the
  default profile (a strict-mode maintainability suggestion); threshold is
  configurable via `[code_quality] complex_function_threshold` (default 15, the
  conventional cognitive-complexity limit). `complex-file` is unchanged. Ships
  with true-positive/false-positive fixtures.
- The dependency graph now models workspace packages as first-class `Package` nodes. The builder detects npm/yarn, pnpm, Cargo, and Go (`go.work`) workspaces and records which package each file belongs to (by longest path
  prefix), so future rules can reason about real package boundaries instead of
  path globs. A non-workspace repository produces no package nodes and leaves
  the graph unchanged. Internal only for now — no command consumes it yet.
- Added a published [rules reference](docs/rules-reference.md) generated
  straight from the rule registry: every rule's id, category, default
  severity/confidence, lifecycle, signal source, recommendation, and known
  false positives. A drift test (`tests/rules_reference_doc.rs`) re-renders it
  in memory and fails if the committed file falls behind the code, so the
  catalog cannot drift from what actually ships. Regenerate with
  `REPOPILOT_BLESS=1 cargo test --test rules_reference_doc`.

## [0.17.0] - 2026-06-11

### Added

- Added four architecture rules that query the import graph.
  `architecture.dead-module` (production files nothing imports that are not entrypoints or public API) and `architecture.test-leak` (production code importing a test or fixture file) are on by default.
  `architecture.layer-violation` and `architecture.package-boundary-violation`
  are **strictly opt-in** and emit nothing until you declare structure: ordered
  `[[architecture.layers]]` (a module may import layers at or below its own, never above) and `[architecture] package_roots` (e.g. `packages/*`, flagging
  imports that reach into another package's internals instead of its public
  API). Each rule ships with true-positive and false-positive fixtures; all
  four are `experimental`.
- Added per-rule configuration: `[rules] disable` drops a rule's findings and
  `[rules.severity_overrides]` sets an absolute severity per rule. Unknown rule ids and invalid severities are surfaced as report diagnostics, not applied.
- Added regression coverage and a release self-review quality gate for
  standard-library/local dependency imports, AST-confirmed recursion,
  prose-only removed-behavior text, and side effects in tests/fixtures.
- Added stdlib Python tests for release-note extraction, version validation, Cargo package allowlisting, pinned Actions, npm orchestration, and removed
  editor packaging.
- Added a real schema `0.18` report fixture and documented report schema
  versioning independently from package versions.
- Review now prints a one-line taint disclaimer when taint-lite signals are present (console and Markdown): they trace input → sink *reachability*, a path
  that exists, not a confirmed vulnerability.

### Changed

- Graph rules built on *absence* claims now reflect import-resolution quality
  in their confidence. The coupling graph build records unresolved relative
  (`./`, `../`) imports; when any exist, `architecture.dead-module` and
  `architecture.high-instability-hub` are reported at `Medium` confidence
  instead of `High`, with the evidence snippet stating how many unresolved
  imports make the graph incomplete (fan-in is then a lower bound).
  `architecture.dead-module` is suppressed entirely when an unresolved import's
  final segment matches the candidate file's name — that import is a plausible
  importer. Edge-existence proofs (`architecture.circular-dependency`,
  `architecture.excessive-fan-out`, test-leak/layer/package rules) are
  unaffected: unresolved imports cannot invalidate a resolved edge. Both
  demoted rules are declared `contextual_confidence` in the registry, and their
  false-positive notes document the demotion.

- `architecture.circular-dependency` findings now lead with the **minimal cycle**
  within a strongly-connected component (e.g. `a -> b -> c -> a`) and carry the
  component size as context, instead of repeating the entire component into every
  evidence snippet. Evidence now points at the files in the shortest cycle only,
  so a large tangled component yields one actionable loop rather than a wall.
- The rule registry is now the single source of truth for finding severity and
  confidence. `populate_rule_metadata` applies each rule's registry default
  (an audit may only lower severity, or raise it up to a declared ceiling), so
  the MCP rules catalog and the emitted findings no longer disagree. Report
  schema bumped to `0.19` (additive). Architecture audits no longer hardcode
  severity literals.
- Internal: moved the coupling graph → graph v2 `GraphSnapshot` conversion out
  of the `architecture.circular-dependency` audit and into a shared graph stage
  (`build_coupling_graph_snapshot`), so future graph v2 consumers can reuse it.
  No user-facing behavior, finding contract, or output schema changed.

- Internal: completed the near-term graph v2 migration so the import-coupling
  rules, review blast radius, and the AI context hot-files fallback share one
  graph model, with every migrated output preserved and guarded by parity tests.
  `architecture.excessive-fan-out` and `architecture.high-instability-hub` now
  derive fan-in/fan-out/instability from a single v2-backed `coupling_file_metrics`
  (degree counting over the shared snapshot, instability owned by
  `NodeDegree::instability`); the AI context hot-files fallback uses the same
  function instead of v1 `compute_metrics`. Review's importer inversion
  (`build_importers_by_target`, feeding blast radius and boundary/tiered signals)
  is sourced from the snapshot via a new one-hop `direct_dependents` algorithm.
  A `graph_capabilities` helper adds bounded, internal metadata describing the
  dependency facts a snapshot carries (no command consumes it yet). Finding IDs,
  severities, evidence, thresholds, and review JSON are unchanged; the Rust facade
  exemption moved to an `import_coupling::rust_facade` submodule to keep each file
  under the 300-line limit.

- Internal: moved the Context Risk Graph summary and the risk graph-impact overlay
  off the v1 `compute_metrics` path onto the shared v2-backed `coupling_file_metrics`,
  and rebuilt the context summary's changed-blast-radius from the shared one-hop
  `direct_dependents` instead of a private edge inversion. This removes the last
  duplicate importer-inversion copy and leaves v1 `compute_metrics` out of every
  production path (it remains only as the parity-test reference). The
  `ContextGraphSummary` (AI context "Context Risk Graph", review CI, report schema)
  and all risk scoring are byte-for-byte unchanged, guarded by existing and new
  parity tests.

- Documented the gate model as one coherent two-axis story: a **finding gate**
  (`--fail-on` by severity/status, or the mutually exclusive `--fail-on-priority`
  by risk; in-diff only on `review`) and a separate, opt-in **review-signal gate**
  (`--fail-on-review`, config peer `[review] fail_on`). Harmonized the `scan` and
  `review` flag help and the CLI/configuration references so the config key
  `[review] fail_on` is no longer mistaken for the CLI `--fail-on`. No flags or
  behavior changed — only help text and documentation.

- Consolidated the AI handoff into a single `ai context` command. Its output now
  bundles repository facts, evidence, the Context Risk Graph edit order, a
  prioritized P0–P3 remediation plan, working rules, and a verification checklist
  in one document. `--no-task` drops the agent guidance (task, rules, verification)
  to emit fact-only context — the form the MCP `context` tool now returns for
  agents that bring their own instructions. The README, CLI reference, GitHub
  Action, and smoke checks now describe one handoff.
- Changed the CLI help, doctor guidance, contributor setup, and documentation to
  lead with changed-code review while preserving full scan and baseline flows.
- Changed the release workflow to pin third-party Actions and installed tools,
  use job-level permissions, serialize releases per tag, call npm publishing
  directly, and require every official publishing channel to succeed.
- Updated `actions/github-script` to v9, `ignore` to 0.4.26, and `chrono` to
  0.4.45. `actions/cache` remains on v4 for compatibility with older
  self-hosted runners.
- Changed the repository self-gate to reject current P0/P1 findings without a
  committed baseline.
- Removed the unsupported Rust `1.87` MSRV declaration and dedicated CI check.
  RepoPilot `0.x` now builds with the pinned Rust `1.95.0` release/CI toolchain without
  promising compatibility with an older compiler floor.

### Removed

- Removed the `inspect` command group (`explain`, `knowledge`, `cache`, `graph`,
  `feedback`, `rules`, `rule`, `eval-rules`) — maintainer/rule-author diagnostics
  that exposed internal concepts (knowledge catalog, rule registry, context graph,
  cache, feedback validation) as product surface. The engines stay: the Knowledge
  Engine, rule registry, and Context Risk Graph still drive `scan`/`review`/`ai
  context`/`mcp`. The rule quality gate moved fully to `cargo test`
  (`tests/rule_eval_fixture_coverage.rs`); the context graph is observable in the
  `scan --format json` report.
- Removed the `compare` and `doctor` commands and their modules. `compare`
  duplicated the baseline/review change story (a JSON-report diff); `doctor`
  diagnosed a setup surface that barely exists for a single static binary, and
  `scan`/`review` already error clearly. `init` keeps config scaffolding
  (`InitOptions` moved to `src/cli/options/init.rs`). This is an intentional
  breaking change under `0.x`: the `repopilot compare`/`repopilot doctor` CLI
  commands and the (previously doc-hidden) `repopilot::compare`/`repopilot::doctor`
  library modules are gone. Track changes and risk with `scan --baseline` +
  `review` instead — the before/after JSON diff is not coming back as a command.
- Removed the standalone `ai plan` and `ai prompt` commands; their prioritized
  plan and operating-rules output is now folded into `ai context`.
- Removed the preview VS Code extension, platform VSIX packaging, editor CI
  matrix, release assets, and related active documentation.
- Removed the stale repository baseline that still referenced deleted files.

### Fixed

- Made review dependency detection workspace-aware: `DependencyContext` now
  collects local package names from Cargo `[workspace].members`, npm `workspaces`,
  and `go.work` members, so importing one local package from another in a monorepo
  is no longer reported as a newly added external dependency. The repo's own scoped
  name (e.g. `@acme/core`) no longer swallows an unrelated bare `core` import, and a
  manifest that exists but fails to parse is reported once on stderr instead of
  silently making every import look external.
- Hardened the AST `AuthCheckRemoved` and `ErrorHandlingRemoved` review signals to
  match only a call's callee (its `object.method` path), never its arguments or
  string literals, and to count each call once. Removing
  `getUserProfile(session.userId)`, `log("authenticate")`, or a role-mutation such
  as `applyRole(x)` no longer reports a removed auth check, and nested calls no
  longer inflate the count. The Go `if err != nil` and Rust `.map_err`/`.unwrap_or`
  error-handling detectors likewise inspect only the condition/callee.
- Recursion signals now require an AST call to the function itself instead of a
  repeated method name in the function text.
- Behavioral runtime side effects are no longer emitted from tests/fixtures,
  and removed auth/error coarse fallbacks no longer run on prose documents.
- Corrected the taint flow module's doc comment: taint seeding is a single
  document-order forward pass (chains like `a = src; b = a` carry through), not
  the "iterated to a small fixpoint" the header previously claimed.

## [0.16.0] - 2026-06-08

RepoPilot 0.16 makes change review the fast, low-noise default and turns the
existing local engine into a practical PR, MCP, and editor integration surface.
Review signals now have stable machine-readable contracts and an explicit
opt-in gate, while the GitHub Action and VS Code extension consume the same
single-pass JSON/SARIF review.

### Added

- Added taint-lite review signals at `preview` for JavaScript/TypeScript, Python, and Go. `repopilot review` now follows HTTP request fields and process arguments through direct use and simple local assignment chains into raw SQL, subprocess/exec, filesystem-write, and outbound-network sinks. Analysis is intra-procedural, limited to changed sink lines, skips test files, and treats parameterized SQL as safe. Signals join the existing confidence tiers under the new `taint` family and can be disabled with `[taint] enabled = false`.
- Added `review --scope changed|full`, `--profile default|strict`,
  `--fail-on-review none|definitely`, and `--sarif-output PATH`. Changed/default
  is now the standard review; full/strict preserves the previous repository
  audit behavior.
- Added stable review signal IDs, namespaced kinds, confidence, line ranges,
  provenance, suppression state, gate eligibility, and merged evidence lines.
- Added review-signal suppressions by `kind` and path glob in
  `.repopilot/feedback.yml`, with a reason and optional expiry date.
- Added a reusable, fork-safe PR workflow and expanded the first-party Action
  with automatic PR refs, JSON/SARIF artifacts, capped annotations, job
  summaries, typed outputs, verified binary caching, and opt-in sticky comments.
- Expanded MCP stdio support for protocol versions `2025-11-25` and
  `2024-11-05`, structured tool output, output schemas, read-only annotations,
  parse errors, workspace-root confinement, cached last-result resources, a
  rule catalog resource, and review/fix prompts.
- Added a platform-specific VS Code extension under `editors/vscode` with
  bundled checksum-verified binaries, Problems diagnostics, Markdown reports,
  status, commands, and MCP registration.
- Added true-positive and false-positive fixtures for six high-confidence React
  Native rules.

### Changed

- Changed review scope now loads the Git diff once, passes resolved changed
  files into the scanner, preserves repository graph context, and removes
  out-of-diff findings from the report.
- Human review surfaces show at most 20 detailed signals/findings and aggregate
  the remainder; JSON remains complete.
- Review SARIF contains in-diff scan findings and concrete taint issues without
  rerunning the scan.
- Bumped the JSON report schema to `0.18`; readers continue to accept `0.16` and
  `0.17` transition reports.

### Fixed

- Taint-lite now clears taint when a tracked local is reassigned to a clean
  value. Compound assignment keeps taint because it combines with the prior
  value.
- Numeric and boolean coercions such as `Number`, `parseInt`, `int`, `bool`,
  and `strconv.Atoi` now neutralize taint while raw sibling values in the same
  expression remain tracked. Context-specific shell, URL, and HTML sanitizers
  are intentionally not recognized yet.
- `review --fail-on-review definitely` now returns exit code `1` for
  unsuppressed, gate-eligible definitely-sensitive signals. Existing
  `--fail-on` and `--fail-on-priority` remain finding-only gates.
- Malformed MCP JSON now produces a JSON-RPC parse error instead of being
  silently ignored.
- JavaScript `process.exit` in the npm CLI entrypoint no longer creates an
  expected-wrapper runtime-risk finding.

## [0.15.0] - 2026-06-05

RepoPilot 0.15 turns review from *scanning the code* into *understanding the
change*. `repopilot review` now reads the diff itself — security boundaries,
behavioral shifts (added network/subprocess/filesystem/SQL, removed error
handling or auth checks), and algorithmic deltas (deeper nesting, a new nested
loop, a function that grew or became recursive) — and presents them grouped
into three confidence tiers, across the console, Markdown, and JSON outputs and
over MCP to AI agents. Every signal is a structural fact, never a verdict: it
flags, it does not prove. New `repopilot snapshot` + `review --since-snapshot`
mark the repository before an agent or manual change and review everything
since — the deterministic, local check an agent can run on its own edits before
handing you the PR. Security-boundary detection now also reads file content via
the shared syntax tree with token-aware matching. Everything new ships at
`preview` and runs entirely locally — nothing uploaded and no AI service called.

### Added

- Added true-positive and false-positive rule-evaluation fixtures so `inspect eval-rules` now covers `architecture.excessive-fan-out` (including the new Rust-facade false-positive case) and the Django and React Native framework rules (`framework.django.debug-true`, `framework.django.missing-allowed-hosts`, `framework.react-native.{architecture-mismatch, async-storage-from-core, deprecated-api, direct-state-mutation}`, `framework.rn-{navigation-compat, reanimated-compat, gesture-handler-old}`).
- Added `repopilot snapshot` and `repopilot review --since-snapshot` so users can mark the repository before an agent/manual change and then review every committed and uncommitted edit since that marker.
- README now opens with a "first five minutes" AI-assisted quickstart (`doctor → scan → ai context → ai plan → ai prompt → review`).
- `repopilot review` now presents its boundary, behavioral, and algorithmic signals as one **"Review signals (preview)"** block grouped into three confidence tiers — *definitely sensitive*, *maybe sensitive*, and *large diff / noise* — across the console, Markdown, and JSON outputs. The old standalone "Security boundary changed" block is folded into the *definitely* tier. The JSON report gains a `tiered_signals` object (`definitely`/`maybe`/`noise` arrays, each signal carrying its family, tier, path, line, neutral headline, detail, and blast radius) plus a `review.tiered_signals` count summary; the `repopilot_review_change` MCP tool returns the same tiers to agents. Every signal is a structural fact, never a verdict. `boundary_signals` and `review.boundary_missing_test` are unchanged — `tiered_signals` is additive.
- Added behavioral change signals ('removed X' family) at `preview` to review removed error handling blocks (try/catch), deleted or emptied test files, and removed authentication/authorization checks.
- Added behavioral change signals ('added X' family) at `preview` to review newly introduced network calls, subprocess executions, filesystem writes, environment variables, dependency imports, database migrations, and raw SQL queries.
- Added algorithmic change signals at `preview`: for each function the diff touched, `repopilot review` now reports structural deltas against the pre-change version — control-flow nesting got deeper, a nested loop (potential O(n²)) appeared, the function grew past a size threshold, or it became recursive. It reports the structural fact ("nesting 2 → 4"), never a verdict, and skips test files. Computed by comparing the pre/post syntax trees over the changed functions.
- Added `[behavioral]` and `[algorithmic]` config sections (each with `enabled`, default true) so the behavioral and algorithmic review signals can be turned off independently.
- Added security-boundary change signals to `repopilot review` (and the `repopilot_review_change` MCP tool). The review now flags when a change touches parts of the repo that decide *who can do what* (auth, sessions, permissions, CORS) or *how the app ships* (CI/workflows, Dockerfiles, IaC, dependency manifests, committed `.env`). It is path/filename classification over the diff — it flags, it does not prove a change is safe, so a false positive costs only a glance. Signals appear in the console and Markdown output and as a structured `boundary_signals` array in the JSON report. Configure or disable via a new `[security_boundary]` config section (`enabled`, `extra_patterns`). Ships at `preview`.
- Security-boundary detection now also inspects a changed file's *content* via the shared syntax tree, not just its path. When the path alone doesn't reveal a boundary, RepoPilot parses the post-change source and flags access-control decorators/annotations/attributes (e.g. `@login_required`, `#[requires_role(...)]`, `@PreAuthorize`) and auth/CORS library imports (passport, jsonwebtoken, casbin, flask-jwt-extended, Spring Security, …) across JavaScript/TypeScript, Python, Rust, Go, Java/Kotlin, and C#. Matching is token-aware: vague words like `auth`, `role`, and `session` must appear as whole tokens, so `author`, `sessionStorage`, and `security_logger` are not flagged, while high-specificity library/scheme names match as substrings. Still a structural hint that flags, never proves.
- Enriched boundary signals with review context only RepoPilot has on hand: each signal now carries its **blast radius** (how many files import the changed boundary file, from the existing coupling graph), and the review reports `boundary_missing_test` when a *code* boundary (auth / request-trust) changed but no test moved in the same diff. Both surface in the console/Markdown output and the JSON report (`boundary_signals[].blast_radius`, `review.boundary_missing_test`).
- Added a reproducible review demo: `scripts/demo-setup.sh` builds the "small login fix that quietly loosens CORS and touches auth without a test" scenario and `scripts/demo-boundary-review.sh` runs `repopilot review` on it, so the review demo GIF can be recorded reproducibly.

### Changed

- `repopilot ai prompt` now grounds its remediation prompt with a **Repository Facts** block (files analyzed, non-empty lines, per-language file counts, and visible-finding count), a **Non-goals** section that tells the assistant not to fix everything at once or add unrequested commands/flags/schema fields, and a **Required Checks** list (always `repopilot scan`/`review`, plus `cargo fmt`/`clippy`/`test` when the repo contains Rust). The final response heading was renamed from "Final Response Format" to "Expected Output".
- Internal: split nine 300–580-line "god files" into focused submodules so every non-facade source file stays under 300 lines, with no behavior, finding, or public API change. `language_risk::pattern` moved each language's AST node-emitter into its sibling pattern module (`go`/`js`/`python`/`managed`), keeping only dispatch + the shared `RiskPattern`/`push_pattern_finding` infrastructure; `rust_panic_risk` extracted its AST candidate-collection into `ast`; `review::signals::behavioral::removed` extracted its AST walks into `removed_ast`; `commands::graph` moved its console/Markdown/DOT/Mermaid renderers into `graph::render`; `secret_candidate` split finding construction, masking, and JWT detection into an included `finding.rs`; `risk::overlays` moved its derivation helpers into `overlays::support`; and the compact console header detail lines into `compact::header`. Large inline test modules (`rust_panic_risk`, `architecture::barrel_file_risk`, `findings::visibility`) were also split into sibling test files. The cohesive `scan::cache` and `graph` facades are intentionally left as-is.
- Internal: split the `review` orchestrator (329 lines) and the scanner into focused modules, and introduced a small command/output dispatch layer, with no behavior, finding, or public API change. `review` moved its blast-radius, CI-gate, content-signal, and report-assembly helpers into `review::{blast_radius, ci, content_signals, report}`; `scan::scanner` separated the full-repository scan path (`scanner::full`) from the changed-files path (`scanner::changed::{file_analysis, finalize, repo_context}`); and CLI command routing and output-format selection moved into `commands::dispatch` and `output::dispatch`.
- Internal: the `repopilot review` diff parser now captures each hunk's added and removed line text (`ChangedFile.hunks`), not just the changed-line ranges it derived before. This is the foundation for content-based review signals; `ranges` and all current output are unchanged and `hunks` is not serialized into the JSON report.
- Internal: added a review-layer content bridge (`review::signals::content`) that re-reads a changed file's pre- and post-change source — from the working tree, or `git show <ref>:<path>` for a ref range — and pairs it with the shared tree-sitter parse view, so content-based signals can analyze each side of a change without keeping scan-time file content in memory.
- Internal: `repopilot review` now unifies its boundary, behavioral, and algorithmic signals into three confidence tiers — *definitely sensitive*, *maybe sensitive*, and *large-diff-or-noise* — on `ReviewReport.tiered_signals`, wired through the review pipeline and reach-enriched from the coupling graph. A network call added inside an auth/request-trust file is escalated to *definitely*; a large diff with nothing flagged surfaces one volume note. `boundary_signals`/`boundary_missing_test` are unchanged; the tiered view is rendered across the console, Markdown, and JSON outputs (see the Added entry above).
- Repositioned and tightened the README around reviewing a change *before you merge* — for humans and for AI agents calling RepoPilot over MCP. The page now leads with the review/boundary workflow and the agent (MCP) angle, demotes `scan` and the rest to a compact capability table, and moves the encyclopedic sections (trust mode, commands, rule quality, reports, CI) to their `docs/` links. Cut from ~326 to ~124 lines, deterministic/local-first framing made explicit.
- Reworked the README visuals to a single hero demo plus real, current console-output examples (scan, review with boundary signals, and a baseline gate catching a newly introduced secret) instead of a GIF per command. Removed the per-command GIFs, including a misleading baseline GIF that showed an already-adopted repo rather than the gate doing its job.

### Fixed

- `architecture.excessive-fan-out` no longer flags pure Rust facade modules — `lib.rs`/`mod.rs` files whose body is only `mod`, `use`, `pub use`, or `extern crate` declarations. A barrel/facade that re-exports many submodules is intentional structure, not change-amplifying coupling, so it is no longer reported by `repopilot scan` (or the `repopilot_scan` MCP tool). The threshold and behavior for real orchestration files that import many internal modules are unchanged.
- Hardened `repopilot review`'s coarse (non-AST) behavioral fallback, which scans raw diff lines when a changed file can't be parsed. It now matches whole tokens instead of substrings, so a removed `author` line no longer reads as a removed `auth` check and a `catchy` variable no longer reads as a removed `catch` block (high-specificity auth substrings like `oauth`/`jwt`/`authentic`/`authoriz` still match). Coarse fallback signals are also demoted out of the *definitely sensitive* tier into *large diff / noise* — they remain visible as hints but no longer sit beside AST-confirmed findings. AST-based detection on parseable files is unchanged.
- `repopilot review` no longer raises a security-boundary signal for *test* files. A change to `auth_service_test.ts` previously matched the access-control boundary on its filename and landed in the *definitely sensitive* tier, even though a test for a boundary decides neither who-can-do-what nor how the app ships. Boundary detection now skips test files; whether a test *moved alongside* a code-boundary change remains a separate signal (`review.boundary_missing_test`), which is unchanged.
- `architecture.large-file` no longer flags stylesheet and markup files (CSS, SCSS, HTML) as oversized source modules. They are now treated as non-logic the same way JSON, YAML, TOML, and Markdown already were — the rule applies only to logic languages — so a long stylesheet is no longer reported as a large file by `repopilot scan` (and the `repopilot_scan` MCP tool). The line-count threshold and behavior for real source files are unchanged.

## [0.14.0] - 2026-05-31

RepoPilot 0.14 is the AI-guardrail release. Every runtime-risk and code-quality
rule now detects from a shared, parse-once syntax tree instead of line text —
fewer false positives, restored `ast` provenance, and one parse per file. And a
new local `repopilot mcp` server lets AI coding agents call RepoPilot's review,
scan, context, and explain capabilities directly over stdio, with nothing
uploaded and no AI service called.

### Added

- Added `repopilot mcp`, a local Model Context Protocol server over stdio so AI agents (Claude Code, Cursor, …) can call RepoPilot as a tool. It speaks JSON-RPC 2.0 synchronously (no async runtime or extra dependencies) and exposes the `repopilot_review_change` tool, which runs the same local scan + diff review as `repopilot review` and returns a JSON report. Nothing is uploaded and no AI service is called.
- Added three more MCP tools to `repopilot mcp`: `repopilot_scan` (full repository audit as JSON), `repopilot_context` (budgeted AI-ready Markdown brief, with optional `focus`/`budget`), and `repopilot_explain_file` (how a single file is classified and which rules/signals apply). Each wraps the existing `scan`, `ai context`, and `inspect explain` pipelines and runs entirely locally.
- Added architecture anti-pattern documentation describing production-scope policy and false-positive expectations for architecture rules.
- Added a Criterion scan-throughput benchmark (`cargo bench --bench scan_bench`) over a generated 480-file multi-language synthetic repository to baseline full-scan performance ahead of the shared parsed-AST work.
- Added a `scan_timings.parse_us` field reporting aggregate tree-sitter parsing time during file analysis (a sub-measure of `file_analysis_us`, excluded from `accounted_engine_us`).
- Added tree-sitter grammars for Go, Java, C#, and Kotlin so code-quality AST audits analyze real syntax trees for those languages instead of line/brace heuristics.
- Added true-positive and false-positive rule fixtures for `code-quality.long-function` so `inspect eval-rules` covers it.
- Added AST-precision false-positive fixtures for the JavaScript/TypeScript, Python, and Go runtime-risk rules, asserting that risky tokens inside comments and string literals are not flagged.
- Documented an AST-backed vs heuristic-fallback signal-source matrix for the rule catalog in the CLI reference.
- Added a `log.Fatalf` case to the `language.go.panic-exit-risk` true-positive fixture so the variadic fatal-log form is covered by `inspect eval-rules`.
- Added a regression test asserting the runtime-risk AST audits stamp `text-heuristic` provenance on the line-scanner fallback path and that enrichment does not overwrite it.
- Added a `repopilot inspect rules --source ast` example to the CLI reference.

### Changed

- Stabilized `architecture.deep-nesting` rule semantics to analyze production directory nesting depth rather than AST control-flow nesting depth.
- Scoped `architecture.deep-nesting` through a shared production architecture path policy so fixtures, tests, docs, examples, generated files, vendor trees, and build output do not become user-facing architecture findings.
- Folded the thin internal `engine` module into the scan pipeline as a co-located `scan::scanner::contract_stage` finding-contract validation stage and tidied scan-engine imports. Internal refactor only; no behavior or public API change.
- Split the 519-line import `resolver` into per-language submodules (`graph::resolver::{rust, ts, python, go, jvm}`) with the dispatch entry point and shared `probe`/`normalize_path` helpers in the module root. Internal refactor only; no behavior or public API change.
- Consolidated the four single-type `analysis` model files (`context`, `file_role`, `module_kind`, `language_family`) into one `analysis::model` module behind the existing `analysis::{ArchitectureContext, FileRole, ModuleKind, LanguageFamily}` re-exports. Internal refactor only; no behavior or public API change.
- Centralized tree-sitter parser instances and grammar selection into a shared `analysis::parse` module (`ParseLanguage`, `parse`, `parse_label`) and migrated the deep-control-flow audit onto it, removing its duplicated thread-local parsers. Internal refactor only; no behavior or public API change.
- Added a lazy, parse-once `ParsedFile` view and a defaulted `FileAudit::audit_parsed` method so the scan pipeline parses each file at most once and shares the syntax tree across audits. The deep-control-flow audit now consumes the shared tree; other file audits inherit the default and are unaffected. Internal change only; no behavior or finding change.
- Migrated the import graph (`graph::imports`) onto the shared `analysis::parse` parsers and the per-file `ParsedFile`, removing the duplicated thread-local tree-sitter parsers in the Rust, TypeScript/JavaScript, and Python extractors. Import extraction and the AST audits now share a single parse per file instead of parsing it separately, roughly halving per-file parse work in full scans. Internal refactor only; no behavior, finding, or public API change.
- Upgraded `code-quality.long-function` to AST-based function-span detection for every parseable language (Rust, TypeScript/JavaScript, Python, Go, Java, C#, Kotlin), restoring `ast` signal-source provenance and cutting heuristic false positives. The line/brace heuristic remains only as a parse-failure fallback and reports `text-heuristic` provenance.
- Extended the `code-quality.deep-control-flow` audit to Go, Java, C#, and Kotlin with language-specific control-flow node handling, sharing the same parse-once syntax tree.
- Upgraded `language.javascript.runtime-exit-risk` and `language.python.exception-risk` to AST-based detection over the shared parse view — `process.exit` calls, library-boundary `throw new Error(...)`, bare `except` clauses, `assert` statements, and `NotImplementedError` are matched from the syntax tree, so the same tokens inside comments or string literals are no longer flagged. This restores `ast` signal-source provenance; a sanitized line scanner with `text-heuristic` provenance remains only as a parse-failure fallback.
- Upgraded `language.go.panic-exit-risk` to AST-based detection over the shared parse view — `panic`, `log.Fatal`/`log.Fatalf`, and `os.Exit` calls are matched from the syntax tree, so the same tokens inside comments or string literals are no longer flagged. Restores `ast` provenance; the line scanner remains a parse-failure fallback.
- Upgraded `language.rust.panic-risk` to AST-based detection over the shared parse view — `unwrap`/`expect`/`unwrap_err`/`expect_err` calls and `panic!`/`todo!`/`unimplemented!` macros are matched from the syntax tree (and infallible `write!`/`writeln!` result unwraps in report renderers are recognized structurally), so the same tokens inside comments or string literals, including multi-line raw strings, are no longer flagged. Severity context (test/CLI/library/domain) and external-input escalation stay heuristic. Restores `ast` provenance; the line scanner remains a parse-failure fallback.
- Upgraded `language.managed.fatal-exception-risk` (Java, Kotlin, C#) to AST-based detection over the shared parse view — generic fatal-exception `throw`s and `TODO()`/not-implemented placeholders are matched from the syntax tree, so the same tokens inside comments or string literals are no longer flagged. Restores `ast` provenance; the line scanner remains a parse-failure fallback.

## [0.13.0] - 2026-05-25

RepoPilot 0.13 is the trust and usability release: cleaner default output,
stronger rule quality checks, safer baseline adoption, and better evidence for
CI and AI-assisted remediation.

### Added

- Added `repopilot inspect rules`, `repopilot inspect rule <rule_id>`, and
  `repopilot inspect eval-rules` for local rule catalog and fixture evaluation.
- Added rule lifecycle, signal source, default confidence, false-positive notes,
  tags, fixture coverage, false-positive risk, and stability gate status to rule
  metadata and inspection output.
- Added finding contract validation with diagnostics, release-test coverage, and
  scan timing for contract validation.
- Added finding provenance with detector, rule lifecycle, signal source, and
  analysis scope.
- Added signal quality summaries to JSON, console, and Markdown reports.
- Added a local signal-quality checker and made release smoke self-scans fail on
  visible low-quality noisy findings.
- Added local rule evaluation fixtures across security, runtime, and
  import-graph rule families.
- Added golden output fixtures for compact console, full console, Markdown, JSON,
  and SARIF report contracts.
- Added a 0.13 release checklist and announcement focused on trust, usability,
  baseline adoption, and release evidence.

### Changed

- Bumped the crate, npm wrapper, optional platform package pins, and GitHub Action default version to `0.13.0`.
- Bumped scan report schema to `0.17` for raw-vs-visible finding counts and signal quality metrics while accepting `0.15` and `0.16` reports during the transition.
- Default scan visibility now surfaces high-trust security, runtime, and stable
  import-graph risks while keeping low-signal testing, marker, and broad
  maintainability noise strict-only.
- Downgraded line/token runtime and long-function rule provenance from `ast` to `text-heuristic` until those rules consume shared parsed facts.
- Updated risk scoring metadata to `risk-v3` with typed risk signal sources and clearer signal reasons.
- Centralized scan finding enrichment before risk scoring and report construction.
- Cached report signal quality on `ScanSummary` so renderers reuse one summary per report path.
- Split rule inspection catalog, fixture evaluation, and rendering out of the CLI command orchestration.
- Updated AI context and AI plan headings to use the stable product names while
  keeping the public CLI as `repopilot ai context|plan|prompt`.
- AI context, AI plan, and AI prompt now use the same default visibility and local feedback behavior as product scans.
- `repopilot review` now uses the shared default product visibility path before diff classification.
- `repopilot compare` now requires current scan reports with matching top-level and envelope schema metadata instead of migrating older scan report shapes.
- `repopilot baseline create` now uses the shared product scan path and supports `--config` and `--ignore-feedback`.
- `scripts/smoke-product.sh` now covers an install-like release path across
  scan, review, baseline creation, `scan --baseline --fail-on new-high`, AI
  context, `inspect eval-rules`, JSON, SARIF, and Markdown output.

### Removed

- Removed default parsing compatibility for pre-current scan report schemas in the compare reader.

## [0.12.0] - 2026-05-20

### Added

- Expanded context classification for functional, declarative, and infrastructure-oriented files.
- Added an internal deterministic context signal model with path, language, and content evidence for classifier decisions.
- Added a pre-1.0 roadmap with the 0.12 through 0.20 release train, local-first learning policy, and v1 release gates.
- Added Knowledge Engine documentation covering built-in rules, metadata, applicability, calibration, local overlays, and the rule lifecycle.
- Added a 0.12 release checklist focused on core foundation work, rule lifecycle completeness, workspace scan behavior, and v1 readiness.
- Added guard coverage for Knowledge Engine catalog rendering, rule lifecycle completeness, and library-level workspace scan merging.

### Changed

- Centralized reusable context signals for infrastructure, declarative, and functional-first classification.
- Split context model and console/Markdown rendering internals into smaller modules without changing public report schemas.
- Introduced an internal workspace scan plan stage model while preserving existing `--workspace` behavior.
- Improved Knowledge Engine taxonomy so future audits can distinguish application code from infrastructure and declarative files.
- Hardened npm distribution by replacing the install-time binary downloader with platform-specific optional `@repopilot/*` native packages.
- Moved workspace scan orchestration from the CLI command layer into the library scan core while preserving existing `--workspace` behavior.
- Split Knowledge Catalog model construction from rendering while preserving the `inspect knowledge` JSON shape.
- Shared workspace report row construction between console and Markdown renderers.

## [0.11.0] - 2026-05-17

### Added

- Added v0.11 release checklist focused on signal quality, GitHub Action parity, and release trust.
- Added first-party GitHub Action support for `command: doctor`, `fail-on-priority`, `min-priority`, `rule`, and `timing`.
- Added product smoke coverage for priority filtering, rule filtering, scan timing, and priority gates.

### Changed

- Reduced RepoPilot self-audit P2 noise by treating `write!`/`writeln!` result unwraps in report renderers as infallible string-rendering boilerplate while still reporting unwraps inside formatting arguments.
- Documented the v0.11 adoption loop: doctor diagnostics, focused scan/review filters, AI context, and CI gates.

## [0.10.0] - 2026-05-16

### Added

- Added doctor adoption checks for readable `repopilot.toml`, readable `.repopilot/baseline.json`, RepoPilot-specific CI gates, and default report/receipt output readiness.
- Added `schema_version: 1` to audit receipt JSON produced by `repopilot scan --receipt`.
- Added typed GitHub Action `receipt` input and `receipt-file` output for scan receipt generation.
- Added context-aware language runtime-risk audits for Go, JavaScript/TypeScript, Python, and Java/Kotlin/C#.
- Added Django security audits for `DEBUG = True`, empty `ALLOWED_HOSTS`, and raw SQL string formatting.
- Added context-aware confidence and recommendations to long-function and Rust panic-risk findings.
- Added `docs/release-checklist-0.10.md` for the adoption UX release.

### Changed

- `repopilot doctor` now distinguishes generic CI from a RepoPilot `--fail-on` gate and recommends an adoption path from config to report, baseline, CI gate, and AI context.
- `repopilot doctor` now renders diagnostics for invalid config files using built-in scan defaults instead of aborting before the report.
- Restored hidden 0.x compatibility commands: `repopilot vibe`, `repopilot harden`, `repopilot prompt`, `repopilot explain`, and `repopilot knowledge`.
- Grouped AI and inspection workflows remain the stable command shape: `repopilot ai ...` and `repopilot inspect ...`.
- Product smoke checks now generate and validate an audit receipt.

## [0.9.0] - 2026-05-13

### Added

- Added audit registry metadata for file, project, and framework audits so registered audits declare their scope and emitted rule IDs.
- Added a bundled RepoPilot Knowledge Engine foundation for language, framework, runtime, paradigm, and rule applicability decisions.
- Added a tiered language corpus covering rule-aware, context-aware, import-aware, and detect-only support levels across common and emerging languages.
- Added `repopilot explain` for inspecting file context classification and optional Knowledge Engine rule decisions.
- Added `repopilot knowledge` to inspect the bundled Knowledge Engine catalog.
- Added section filtering for languages, frameworks, runtimes, paradigms, and rule applicability records.
- Added JSON and Markdown output support for the knowledge catalog.
- Added stable AI command family: `repopilot ai context`, `repopilot ai plan`, and `repopilot ai prompt`.
- Added advanced inspection command family: `repopilot inspect explain` and `repopilot inspect knowledge`.
- Added CLI stabilization tests covering help surface, legacy AI/inspect compatibility, exit codes, and high-severity self-audit cleanliness.
- Added `scripts/smoke-product.sh` for product-readiness smoke checks across first-run, scan, review, AI, inspect, and legacy compatibility flows.
- Added `docs/product-readiness.md` to document release gates, CLI stability expectations, CI behavior, local-first guarantees, and distribution checks.
- Added product documentation for installation, security model, AI-assisted workflows, language support, and configuration.

### Changed

- Language detection now uses the Knowledge Engine corpus instead of a hardcoded extension table.
- Context-aware audits can suppress or adjust findings based on file role, runtime, paradigm, test/config/generated status, and rule applicability.
- Top-level `vibe`, `harden`, `prompt`, `explain`, and `knowledge` commands are hidden from primary help while remaining available as 0.x compatibility commands.
- CLI runtime errors now exit with code 3, invalid user input uses code 2, and findings threshold failures use code 1.
- GitHub Action inputs now prefer typed arguments for common scan, review, and AI workflow options while retaining `args` for advanced use.
- Release verification now delegates end-to-end binary smoke checks to the product-readiness smoke suite.
- The curl installer now fails closed when the release checksum file cannot be downloaded, no SHA256 tool is available, or checksum verification fails.

## [0.8.0] - 2026-05-11

### Added

- Added `repopilot vibe` command (alias: `v`): scans a project and formats findings as LLM-ready markdown for direct use in Claude Code, Cursor, or ChatGPT. Output includes risk level, tech stack summary, findings grouped by category with evidence snippets and fix recommendations, and a token-budget estimate.
  - `--focus security|arch|quality|framework|all` — restrict output to one category.
  - `--budget 2k|4k|8k|16k` — control approximate output token count (default: 4k).
  - `--no-header` — omit the intro block for piping into an LLM API.
- Added `repopilot harden` command (alias: `h`): scans a project and emits a Markdown hardening plan with P0/P1/P2/P3 priorities, locations, rule IDs, recommendations, and verification commands.
- Added `repopilot prompt` command (alias: `p`): scans a project and emits a paste-ready Markdown remediation prompt with embedded RepoPilot context.
- Added `--preset strict|balanced|lenient` flag to `scan` command for one-shot threshold tuning without editing `repopilot.toml`.
  - `strict`: tighter thresholds — catches more issues, suitable for green-field projects.
  - `balanced`: factory defaults.
  - `lenient`: relaxed thresholds for legacy codebases adopting RepoPilot incrementally.
- Added `--verbose` flag to `scan` command: prints scan phase timing (engine ms, render ms) to stderr after the report.
- Java and Kotlin language support: long function detection, import extraction for the coupling graph, and JVM import resolution supporting Maven and Gradle source-root layouts (`src/main/java`, `src/main/kotlin`, `app/src/main/java`, `app/src/main/kotlin`).
- Python framework detection: Django, Flask, and FastAPI are detected from `requirements.txt` (with pinned version when present) and included in the tech-stack summary produced by `repopilot vibe`.
- Go framework detection: Gin, Echo, and Fiber are detected from `go.mod` and included in the tech-stack summary.
- Added scan input controls on `repopilot scan`: `--exclude`, `--include-low-signal`, `--max-file-size`, and `--max-files`.
- Added JSON scan accounting fields: `files_discovered`, `files_skipped_low_signal`, and `binary_files_skipped`.
- Added default ignores for `.nuxt`, `.cache`, `vendor`, `Pods`, and `DerivedData`.

### Changed

- First-party GitHub Action now supports `command: vibe`, `command: harden`, and `command: prompt` without passing unsupported `--format` flags.
- Release publishing keeps npm Trusted Publishing in `publish-npm.yml`; optional crates.io and Homebrew channels are skipped when their secrets are absent.
- Workspace scans (`--workspace`) now run per-package scans in parallel using rayon, giving roughly 50% speedup on monorepos with ten or more packages.
- Import deduplication in the coupling graph now uses `HashSet` instead of `BTreeSet`, reducing import extraction time by 3-7% on large TypeScript/Rust projects.
- Coupling graph construction avoids a redundant `PathBuf` clone per file; `compute_metrics` no longer pre-allocates two full-size maps — both reduce allocations on large graphs.
- `files_count` now represents analyzed text files; skipped large, binary, low-signal, and capped files are tracked separately.
- Console scan input reporting now labels files skipped by `--max-files` as limit-skipped instead of ignore-skipped.

## [0.7.0] - 2026-05-08

### Added

- Added per-workspace scans: `--workspace` flag on `scan` command detects npm, yarn, pnpm, and Cargo workspace packages and runs audits scoped to each package root.
- Added React Native dependency health audits: `framework.rn-navigation-compat`, `framework.rn-async-storage-legacy`, `framework.rn-reanimated-compat`, `framework.rn-gesture-handler-old`, and `framework.rn-new-arch-incompatible-dep`.
- Added first-party GitHub Action (`action.yml`) for running RepoPilot audits in CI with optional SARIF upload to GitHub Code Scanning.
- Automated crates.io publishing in the release workflow via `CRATES_IO_TOKEN` secret.
- Automated Homebrew tap formula updates in the release workflow via `HOMEBREW_TAP_TOKEN` secret.
- Complete rule registry: all 36 rule IDs emitted by audits now have `RuleMetadata` entries (title, description, recommendation, docs URL) across architecture, code-quality, security, testing, framework JS/React, React Native, and code-marker categories.
- SARIF enrichment: `tool.driver.rules[*].help.text` is now populated from the registry's `recommendation` field for every rule that has one; `results[*].properties` now always includes `category` (e.g. `"security"`) and `workspacePackage` (when set).
- Workspace Risk Summary: `--workspace` scans now render a compact per-package severity breakdown table in console and markdown output.
- React Native rule metadata completeness: `framework.react-native.architecture-mismatch` now links to the official New Architecture docs; all five `framework.rn-*` dependency-health findings now carry `docs_url`.

### Changed

- Version 0.6.0 was published to npm without a matching git tag; v0.7.0 is the first fully tagged release since v0.5.0 and restores version consistency across crates.io, npm, and GitHub Releases.

## [0.6.0] - 2026-05-08

### Added

- Added JavaScript, React, and React Native framework audits.
- Added React Native architecture profiling for project kind, Expo config, Android/iOS New Architecture, Hermes, Codegen, package manager, and platform mismatch signals.
- Added framework project detection for JavaScript workspaces through `package.json` workspaces.
- Added React Native findings for architecture mismatch, Hermes mismatch, missing Codegen config, AsyncStorage from core, old React Navigation imports, and direct state mutation.
- Added npm package wrapper for installing RepoPilot as a Node CLI package.
- Added React Native documentation, sample report, baseline + SARIF workflow example, release template, labels metadata, and v0.7 roadmap notes.

### Changed

- React Native old-architecture detection now uses the shared architecture profile instead of duplicate config string checks.
- Release workflow now validates npm packaging and can publish the npm package when `NPM_TOKEN` is configured.

## [0.5.0] - 2026-05-07

### Added

- Added `code-quality.long-function` audit detecting function bodies that exceed the configured line threshold across Rust, Go, Python, TypeScript, and JavaScript.
- Added `architecture.excessive-fan-out` audit for files that import more project-internal files than the configured threshold.
- Added `architecture.high-instability-hub` audit for files with high fan-in and high fan-out (high instability), which amplify change propagation risk.
- Added `architecture.circular-dependency` audit for import cycles across Rust, TypeScript, JavaScript, Python, and Go.
- Added `security.env-file-committed` audit with Critical severity for committed `.env`, `.env.local`, `.env.production`, `.env.staging`, and `.env.development` files.
- Added multi-language import graph (Rust, TypeScript/JavaScript, Python, Go) used by coupling and circular dependency audits.
- Added SARIF 2.1.0 output format (`--format sarif`) for `scan`, `review`, and `compare` commands.
- Added GitHub Code Scanning integration: documentation and copy-paste workflow at `docs/integrations/github-code-scanning.md`.
- Added blast radius computation in `review` reports: shows which files import changed files and may need extra review.
- Added `max_function_lines` config key under `[architecture]` in `repopilot.toml` (default: 50).
- Added `--force` flag to `baseline create` for overwriting an existing baseline file.

### Changed

- Enhanced `code-quality.complex-file` audit with branch-count density calculations for more accurate complexity measurement.
- Enhanced `review` console output with metadata (path, git root, changed files count) and clearer in-diff vs out-of-diff grouping.
- Enhanced `compare` console and Markdown output with file/LOC deltas, new findings, resolved findings, and severity changes.

## [0.4.0] - 2026-05-06

### Added

- Added `repopilot review` for Git diff-aware review of changed lines.
- Added working tree review against `HEAD`, including staged, unstaged, and untracked files.
- Added `repopilot review --base <ref> [--head <ref>]` for branch and CI review.
- Added console, JSON, and Markdown review output with changed files, in-diff findings, out-of-diff findings, severity counts, and baseline status.
- Added review CI gate support so `--fail-on` evaluates only in-diff findings.
- Added review diff parser, Git integration, renderer, and CLI tests.

## [0.3.0] - 2026-05-06

### Added

- Added `repopilot baseline create` for creating a baseline of accepted existing findings.
- Added baseline JSON format with stable finding keys.
- Added `repopilot scan --baseline` support for marking findings as `new` or `existing`.
- Added CI gate support with `--fail-on new-low`, `new-medium`, `new-high`, and `new-critical`.
- Added `--fail-on low`, `medium`, `high`, and `critical` thresholds for strict scans without a baseline.
- Added baseline creation, reading, stable key, and CI failure tests.

### Changed

- Updated scan output with baseline-aware information when a baseline or CI gate is used.
- Updated JSON output with baseline summary metadata when a baseline is used.
- Updated default scan ignores to include `.repopilot/`.

## [0.2.0] - 2026-05-05

### Added

- Added `repopilot init` for generating a default `repopilot.toml`.
- Added project-level `repopilot.toml` configuration support.
- Added config loading with built-in defaults.
- Added tests for config generation, config loading, and scan behavior with config.

### Changed

- Updated `scan` so project configuration is used automatically when available.

## [0.1.0] - 2026-05-05

### Added

- Initial public release.
- Added repository scanning with gitignore-aware walking.
- Added language detection by file extension.
- Added file and directory counting with non-empty lines-of-code measurement.
- Added evidence-backed findings with stable rule IDs, categories, severity levels, and source snippets.
- Added code marker findings for `TODO`, `FIXME`, and `HACK`.
- Added architecture findings for large files, too many modules, and deep nesting.
- Added testing findings for missing test folders and source files without detectable tests.
- Added security findings for secret-like values, private key candidates, and committed `.env` files.
- Added console, JSON, Markdown, and HTML scan output.
- Added `--output` for writing reports to files.
- Added `compare` for diffing two JSON scan reports.
- Added CI workflow, release workflow, distribution docs, release docs, and ruleset docs.

[Unreleased]: https://github.com/MykytaStel/repopilot/compare/v0.30.1...HEAD
[0.30.1]: https://github.com/MykytaStel/repopilot/compare/v0.30.0...v0.30.1
[0.30.0]: https://github.com/MykytaStel/repopilot/compare/v0.29.0...v0.30.0
[0.29.0]: https://github.com/MykytaStel/repopilot/compare/v0.28.0...v0.29.0
[0.28.0]: https://github.com/MykytaStel/repopilot/compare/v0.27.0...v0.28.0
[0.27.0]: https://github.com/MykytaStel/repopilot/compare/v0.26.0...v0.27.0
[0.26.0]: https://github.com/MykytaStel/repopilot/compare/v0.25.0...v0.26.0
[0.25.0]: https://github.com/MykytaStel/repopilot/compare/v0.24.3...v0.25.0
[0.22.0]: https://github.com/MykytaStel/repopilot/compare/v0.21.0...v0.22.0
[0.21.0]: https://github.com/MykytaStel/repopilot/compare/v0.20.0...v0.21.0
[0.20.0]: https://github.com/MykytaStel/repopilot/compare/v0.19.0...v0.20.0
[0.19.0]: https://github.com/MykytaStel/repopilot/compare/v0.18.0...v0.19.0
[0.18.0]: https://github.com/MykytaStel/repopilot/compare/v0.17.0...v0.18.0
[0.17.0]: https://github.com/MykytaStel/repopilot/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/MykytaStel/repopilot/compare/v0.15.0...v0.16.0
[0.15.0]: https://github.com/MykytaStel/repopilot/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/MykytaStel/repopilot/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/MykytaStel/repopilot/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/MykytaStel/repopilot/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/MykytaStel/repopilot/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/MykytaStel/repopilot/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/MykytaStel/repopilot/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/MykytaStel/repopilot/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/MykytaStel/repopilot/compare/v0.5.0...v0.7.0
[0.6.0]: https://www.npmjs.com/package/repopilot/v/0.6.0
[0.5.0]: https://github.com/MykytaStel/repopilot/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/MykytaStel/repopilot/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/MykytaStel/repopilot/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/MykytaStel/repopilot/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/MykytaStel/repopilot/releases/tag/v0.1.0
