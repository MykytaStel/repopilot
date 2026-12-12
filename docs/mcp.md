# MCP Server

`repopilot mcp --root PATH` runs RepoPilot as a local Model Context Protocol
server over stdio. It supports protocol versions `2025-11-25` and `2024-11-05`.
RepoPilot does not upload source or telemetry. MCP responses are returned to the
configured client over stdio; that client's own processing and data handling
are outside RepoPilot's control.

All filesystem arguments are resolved under `--root`; paths outside that
workspace are rejected.

## Register

Generate a generic configuration with `repopilot init --mcp-client generic`, or
use this equivalent entry in any compatible client:

```json
{
  "mcpServers": {
    "repopilot": {
      "command": "repopilot",
      "args": ["mcp", "--root", "."]
    }
  }
}
```

The [MCP Registry listing](https://registry.modelcontextprotocol.io/v0.1/servers?search=repopilot)
uses the server name `io.github.MykytaStel/repopilot`. The repository keeps its
registry, npm, and Cargo version metadata together in `server.json`; the
published listing and package availability should be checked after each release.

## Agent Skill

The standalone `repopilot-review` Agent Skill works with GitHub Copilot and
other clients that support the Agent Skills format. Install it with the GitHub
CLI:

```bash
gh skill install MykytaStel/repopilot repopilot-review --agent copilot
```

The universal `skills` CLI can install it with:

```bash
npx skills add MykytaStel/repopilot
```

The skill lives at `skills/repopilot-review/SKILL.md` in this repository. It
uses RepoPilot MCP when configured and falls back to the local CLI when
installed.

Client-specific bootstrap examples are also available through
`repopilot init --mcp-client` with `claude`, `codex`, `copilot`, `cursor`, or
`gemini`. They are thin adapters over the same `repopilot mcp --root .` server
command:

| Client | Where the entry goes |
|---|---|
| `claude` | `claude mcp add repopilot -- repopilot mcp --root .` |
| `codex` | `codex mcp add repopilot -- repopilot mcp --root .` |
| `copilot` | repository Settings → Copilot → MCP servers (`"type": "local"`) |
| `cursor` | the MCP configuration Cursor uses |
| `gemini` | the `mcpServers` entry in `.gemini/settings.json` |

## Tool Contract

Tools advertise `outputSchema`, return `structuredContent`, and retain readable
text as a fallback for older clients. Scan and review text blocks are concise
Markdown summaries; explain tools show a human-readable decision summary. The
full machine-readable reports remain in `structuredContent`. Scan, context, and
explanation tools carry MCP annotations for read-only, non-destructive,
idempotent, closed-world behavior. The review tool's annotations describe its worst case:
`readOnlyHint=false`, `destructiveHint=true`, `idempotentHint=false`, and
`openWorldHint=true`, because its optional `verify` input can run configured
checks.

Review results add `structuredContent.workflow_summary`, a bounded projection
of the existing decision and evidence contract. It carries the review scope,
decision, coverage and verification state, one evidence occurrence with its
locator, the `analysisHandle`, `workspaceRevision`, and the canonical next
action. The Markdown content block renders these same fields for clients that
only read legacy text responses. Full findings and signals remain available in
the report and through pagination. `repopilot://analyses` lists retained
handles and a `stale` flag so clients can select a report before continuing.

The default review analysis does not run configured verification checks. A
non-empty `verify` array requests configured check IDs; each check runs only
after a separate form-mode Elicitation approval from a client that negotiated
protocol `2025-11-25` and declared `elicitation.form`. The prompt shows the
resolved executable, exact arguments, and working directory. Executable
resolution and SHA-256 content identity are rechecked before cache reuse or
launch; an unresolved executable is skipped without a prompt. A declined,
form-cancelled, timed-out, malformed, unsupported, or stale approval skips
execution while static review completes. Cancelling the MCP tool call aborts
that whole call. Consent applies only to that check in that call.
Exact arguments are sent to the MCP client and may contain credentials; do not
put secrets in program or argument fields.
The configured process runs on the host with the user's filesystem and network
permissions. RepoPilot does not sandbox it, and it never accepts a shell command
string through MCP.
Repository-derived findings, paths, configuration, and caller-supplied prompt
values are untrusted data. The agent prompt marks workflow values as literal
data, and findings cannot select or construct a verification command.
See the [security model](security.md#explicit-verification-commands).

| Tool | Purpose | Additional inputs |
|---|---|---|
| `repopilot_review_change` | Changed/full review with findings, signals, blast radius, gate result, optional intent drift, and explicitly selected verification checks | `base`, `head`, `config`, `baseline`, `intent`, `intent_path`, `scope`, `profile`, `fail_on_review`, `detail`, `analysis_handle`, `offset`, `limit`, `signal_offset`, `signal_limit`, `verify` |
| `repopilot_scan` | Repository or changed-scope JSON scan | `config`, `profile`, `scope`, `base`, `offset`, `limit` |
| `repopilot_context` | Budgeted AI-ready Markdown context | `config`, `profile`, `focus`, `budget`, `analysis_handle` |
| `repopilot_explain_file` | File-role evidence and ordered rule decision trace | `rule`, `signal` |
| `repopilot_explain_finding` | Replay a file-scoped finding by stable ID and optional occurrence locator; returns a stored-only fallback when safe replay is unavailable | `finding_id`, `source`, `analysis_handle`, `evidence_path`, `line_start` |
| `repopilot_explain_review_signal` | Explain one review signal with provenance, gate state, impact, verification, and limitations | `signal_id`, `path`, `line`, `analysis_handle` |

Every `tools/call` result includes `workspaceRevision`. Successful scan and
review results additionally include `analysisHandle`; the server retains the
eight most recent full analysis reports in memory. Pass a handle to
`repopilot_explain_finding` to select that report rather than the latest result,
or to `repopilot_context` to require that the generated context still belongs
to the same workspace revision. Unknown, expired, or stale handles fail
explicitly and report the current revision. Handles are session-local and are
not persisted to disk. Pass a review handle back to `repopilot_review_change`
with page or detail options to continue the same review without rescanning; the
workspace revision must still match, and only pagination/detail inputs are
accepted with a stored handle.

`repopilot_review_change` accepts either an inline bounded `intent` object or a
repository-rooted `intent_path`, never both. The object uses `version = 1`, an
optional display-only `summary`, repository-relative `paths`, canonical
`contract_families`, configured `critical_paths`, and configured verification
IDs. Input is limited to 16 KiB and cannot execute commands. The returned
`change_proof.intent_drift` is `not-supplied`, `within-scope`, or `drifted`;
drift is evidence, not a suppression mechanism.

`repopilot_explain_file` returns additive JSON fields for explicit scope,
role evidence, applicability checks, every ordered override, severity
transitions, and the final default-profile visibility decision. It resolves
executable-package manifest context from the MCP root so `cli-executable`
classification matches normal scanning. Its rule base severity comes from
detector-specific signal defaults when known, then falls back to the rule
registry when a known `rule` is supplied.

`repopilot_explain_finding` consumes a stable file-scoped finding ID from
either `repopilot://last-scan` or `repopilot://last-review`. It uses the stored
`provenance.knowledge_decision` inputs to replay the rule against the current
workspace and returns the emitted finding, stored decision, full file/decision
trace, and a `matched` or `drifted` comparison. A drift result means the source
file or current bundled knowledge no longer reproduces the recorded action,
severity, or reason. Repository, workspace, Git-diff, and framework-project
findings are rejected explicitly because correct replay requires rebuilding
their wider analysis context. The finding-level severity remains authoritative
when detector-local policy differs from the Knowledge Engine output.

A finding ID is stable baseline identity, not guaranteed occurrence identity.
When the selected report contains several entries with the same ID,
`repopilot_explain_finding` returns:

```json
{
  "status": "ambiguous",
  "finding_id": "…",
  "candidates": [
    {
      "evidence_path": "src/config.rs",
      "line_start": 10
    },
    {
      "evidence_path": "src/config.rs",
      "line_start": 20
    }
  ]
}
```

Pass one candidate back as `evidence_path` plus `line_start` to select the exact
occurrence. The stable finding ID and baseline matching contract remain
unchanged.

Review signal IDs can also repeat when one rule emits multiple locations in a
file. `repopilot_explain_review_signal` then returns `status: "ambiguous"` and
the candidate `path`/`line` pairs. Pass one or both as inputs to explain the
intended occurrence. The CLI has the matching `--explain-signal-path` and
`--explain-signal-line` options.

Every tool accepts a workspace-relative `path` where applicable. Review defaults
to `scope=changed`, `profile=default`, `fail_on_review=none`, and
`detail=compact`. Compact output returns at most 20 findings and 20 combined
review signals, with totals and next offsets in MCP pagination metadata;
`detail=full` returns all items unless a page is requested. Scan
and review accept `filters.min_severity`, `filters.min_confidence`,
`filters.min_priority`, and `filters.rules`.

Scan accepts zero-based `offset` plus `limit` (1-1000) for the top-level
`findings` array. Review uses those fields for findings and `signal_offset` plus
`signal_limit` (1-1000) for signals, flattened in `definitely`, `maybe`, then
`noise` order while preserving their original tiers in the response. Pagination
metadata includes totals, returned counts, and nullable next offsets; report
fields remain schema-compatible. A later page can pass the same
`analysis_handle` and desired offsets to avoid rescanning. Each page still
observes the handle's workspace-revision check.

Review signals keep the same structured evidence across MCP clients. The
`behavioral.quiet-fallback-introduced` signal is a maybe-tier, medium-confidence
candidate for a changed empty JS/TS `catch` or pass-only Python `except` around
a call or import; it is not proof of harm and is not gate-eligible. Inspect the path and preserve an
intentional recovery behavior. This signal is in the review result; the
existing automatic stop hooks continue to block only their configured
integrity and security signals.

Serialized tool results are bounded to 1 MiB by default. Configure the bound
with `repopilot mcp --max-response-bytes N` (`N >= 1024`). A result that still
exceeds the bound is replaced with a small in-band error carrying
`responseTruncated`, `responseLimitBytes`, `workspaceRevision`, and the analysis
handle when one was created. Use filters, pagination, compact review detail, or
a smaller context budget to stay below the limit.

Each newline-delimited MCP request is limited to 1 MiB. Oversized lines are
discarded and receive JSON-RPC error `-32600`; the server then continues with
the next line. This input limit is fixed and independent of the configurable
response limit.

For agent-assisted remediation, treat default-profile tool output as the product
view, not the full recall set. Use `profile=strict` when auditing false positives,
validating that a downgrade remains recoverable, or checking whether hidden
suggestions still exist. Changed-scope tools are optimized for edited files and
cache reuse; run a full scan when repository-wide architecture/framework findings
or aggregate counts must be authoritative.

Tool failures use MCP `isError: true`. Malformed JSON produces JSON-RPC error
`-32700`; a valid JSON value that is not a JSON-RPC 2.0 request produces
`-32600`. RepoPilot does not dispatch envelopes whose `jsonrpc` field is
missing or differs from `"2.0"`, whose ID is neither null, a string, nor a
number, or whose explicit `params` is not an object or array. A null ID is
still a request and receives a response. A duplicate active request ID is
rejected with `-32600` without replacing the original request.

## `repopilot_scan` Persistent Cache

`repopilot_scan` may reuse a local persistent cache for repeated scans of an
unchanged repository state. The cache is read-only from the MCP client's
perspective: it only stores scan reports produced by local RepoPilot analysis and
never uploads source, telemetry, or results.

Cache files are stored in Git-owned metadata, resolved with:

```bash
git rev-parse --git-path repopilot/cache/mcp-scan
```

RepoPilot disables the disk cache if that Git metadata path cannot be resolved
safely. Full scan reports are not written under the repository working tree
(`.repopilot/cache/mcp-scan` is not used), so users cannot accidentally commit
cached evidence snippets.

A cached `repopilot_scan` result is invalidated by RepoPilot version or cache
schema changes, scan arguments (`profile`, `scope`, `base`, filters), the
resolved commit for a changed-scope `base` ref, committed/staged/unstaged or
untracked changes anywhere in the Git worktree, explicit or discovered
`repopilot.toml` content, `.repopilot/feedback.yml`, `.repopilotignore`, parent
`.gitignore` and `.ignore` files, `.git/info/exclude`, and the effective global
Git ignore file. If any cache input is uncertain, RepoPilot prefers a fresh scan
over a cache hit.

The cache can be deleted safely. RepoPilot recreates it on demand. Retention is
best effort: after a successful store, RepoPilot keeps at most 32 valid scan
reports per repository cache directory, removes the oldest valid entries first,
ignores cleanup errors, and leaves unrelated files in that Git-owned cache
directory untouched.

## Resources

The server exposes:

- `repopilot://rules`: the rule catalog;
- `repopilot://repository-summary`: workspace/config/baseline/feedback and
  session-result availability without triggering a scan;
- `repopilot://analyses`: newest-first summaries for retained scan/review handles;
- `repopilot://last-scan`: the last successful scan in this session;
- `repopilot://last-review`: the last successful review in this session.

Last-result resources appear after the corresponding tool has run.
Workspace-dependent MCP tools are evaluated on every call so edits, manifest
changes, feedback, ignore files, configuration, and review state cannot be
hidden behind an arguments-only result cache. `repopilot_scan` keeps its separate
persistent cache described above; that cache validates Git/config/input
fingerprints and prefers a fresh scan whenever an input is uncertain.
Successful scan and review calls always replace `repopilot://last-scan` and
`repopilot://last-review` with the exact result returned to the client.

When `repopilot_review_change` selects a configured check through `verify`, it
uses the same verification cache policy as the CLI. A check opts in with
`cache = { enabled = true }`; only passing, revision-compatible evidence is
reused, and the structured outcome carries `reused: true`. Cache lookup does
not weaken cancellation or transactional publication: a cancelled request does
not publish a cached or newly executed result. See
[Configuration](configuration.md#explicit-local-verification) for key inputs,
storage, and unsafe opt-in cases.

In B2.1, `repopilot_review_change` can return the review-only
`behavioral.removed-export-still-imported` signal. It is High-confidence and
definitely-sensitive only when a direct named or default import in a supported local
`.ts`, `.tsx`, `.js`, or `.jsx` caller has the resolver, using the selected
review target's file inventory, select a changed module that removed the
corresponding named or default export. The signal's `path` is the caller evidence and its
optional `target_path` is the exporter used for impact lookup. Use the
existing `repopilot_explain_review_signal` tool with the retained `signal_id`
to replay its canonical provenance, impact, gate state, verification plan, and
limitations. This adds no MCP tool; `scan --changed` shares the occurrence facts: path
aliases, package imports, namespace imports, re-exports, CommonJS/dynamic forms,
and imports whose selected-target resolver selection is not the changed exporter are
outside the broken-code claim. RepoPilot never runs arbitrary commands supplied
by an MCP caller; the returned verification plan is guidance unless the caller
explicitly selects an allowlisted repository check through `verify`.

## Prompts

- `review-change`: retains its original prompt name and accepts an optional
  `workflow` argument: `review` (default), `prepare`, `explain-evidence`, or
  `choose-check`. The other optional arguments pass a path/base, an existing
  analysis handle, one finding or signal ID and occurrence locator, or one
  configured check ID. Use `prompts/list` to discover the argument descriptions.
- `fix-top-risk`: retains its original prompt name; it now asks for one exact
  finding occurrence, explains it from the originating scan handle, and plans
  one bounded remediation.

The workflow order is deliberate:

| Scenario | MCP prompt | Tools-only route | Manual CLI route |
|---|---|---|---|
| Prepare a change | `review-change` with `workflow=prepare` | `repopilot_review_change` → `repopilot_context` with the returned `analysis_handle` | `repopilot ai context PATH`, then `repopilot review PATH --format json --detail full` (add the same `--base REF` when reviewing a branch) |
| Explain one occurrence | `review-change` with `workflow=explain-evidence` | `repopilot_explain_finding` or `repopilot_explain_review_signal` with the selected ID, occurrence locator, and review `analysis_handle` | `repopilot review PATH --format json --detail full`; for a signal, use `--explain-signal ID` and its `--explain-signal-path` / `--explain-signal-line` options |
| Select one check | `review-change` with `workflow=choose-check` | Make a fresh `repopilot_review_change` call with the same path/base and exactly one configured `verify` ID; the client may request one-time consent | `repopilot review PATH --verify CHECK_ID` with the same scope and `--base REF` if used |

After the first MCP review, pass its handle to context, explain, and pagination
calls so they use the same retained report and workspace revision. Review pages
accept the handle with offsets; only pagination/detail inputs may accompany it.
If a handle is stale or the workspace changes, obtain a fresh review before
continuing. Verification selection cannot be appended to a retained handle:
repeat the review with its original scope and selected check to create a fresh
analysis. Clients that do not support MCP prompts can follow the tools-only
route from the `initialize` instructions and tool descriptions.

## Lifecycle

Clients must call `initialize`, send `notifications/initialized`, then use
`tools/*`, `resources/*`, or `prompts/*`. The `initialize` result carries
`instructions` that map common questions to the right tool; each tool
description also says when to use a sibling tool instead. Tool calls run through one background
worker built with standard-library channels, so the stdio loop can receive
`notifications/cancelled` while analysis is running. Calls that include
`_meta.progressToken` receive start/completion `notifications/progress`.
Cancellation for an unknown or already completed request ID is ignored and is
not retained as state for a future request.
The worker executes one tool call at a time and retains at most eight waiting
calls. When that queue is full, an additional call receives JSON-RPC error
`-32000` with `MCP tool queue is full; retry later`; the server does not retry
the call automatically. Queue admission and cancellation remain responsive
while the active tool owns analysis state. No async runtime is used.

HTTP transport, hosted MCP, sampling, and source upload are outside the current
local stdio MCP scope.

## Manual Smoke Test

```bash
printf '%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}' \
  '{"jsonrpc":"2.0","method":"notifications/initialized"}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
  '{"jsonrpc":"2.0","id":3,"method":"resources/list"}' \
  | repopilot mcp --root .
```
