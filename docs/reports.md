# Reports

RepoPilot can render scan results as console, JSON, Markdown, HTML, and SARIF.

Use JSON when another tool, CI job, script, or future RepoPilot command needs to
read scan output.

```bash
repopilot scan . --format json --output repopilot-report.json
```

## Human-readable scan decisions

Console, Markdown, and HTML scan reports begin with the same decision summary.
It states the `PASS`, `REVIEW`, `BLOCK`, or `NOT ASSESSED` result, explains why
it was selected, names the evidence limits, and gives a next action. The
decision covers only analyzed files and the selected visibility profile; it is
not a runtime or human-usability guarantee. Hidden strict-only suggestions are
called out with a command to inspect them.

The decision is a presentation of existing scan evidence. JSON, SARIF, MCP,
exit codes, and finding semantics remain unchanged.

Review Proof Cards choose the next action from the proof state. Failed,
unavailable, stale, or unselected required checks, incomplete file coverage,
and a missing proof policy receive different remediation guidance; the same
wording is carried by the proof receipt used by JSON and SARIF readers.

## JSON report schema

JSON scan, baseline-scan, and review reports share schema `0.27`. This is
independent of the RepoPilot package version. The examples below are partial
output excerpts, not complete input fixtures for a report reader.

```json
{
  "schema_version": "0.27",
  "repopilot_version": "0.30.0-rc.1",
  "report": {
    "kind": "scan",
    "schema_version": "0.27",
    "repopilot_version": "0.30.0-rc.1"
  },
  "root_path": ".",
  "files_analyzed": 42,
  "assessment_status": "assessed",
  "directories_count": 12,
  "non_empty_lines": 3200,
  "languages": [],
  "risk_summary": {
    "total": 3,
    "counts": { "p0": 0, "p1": 1, "p2": 2, "p3": 0 },
    "average_score": 58
  },
  "raw_findings_count": 12,
  "visible_findings_count": 3,
  "hidden_suggestions_count": 9,
  "health_score": 91,
  "maintainability_score": 84,
  "raw_signal_quality": {
    "findings_total": 12,
    "evidence_coverage_percent": 100,
    "recommendation_coverage_percent": 100,
    "docs_coverage_for_high_risk_percent": 100,
    "contract_violations": 0
  },
  "visible_signal_quality": {
    "findings_total": 3,
    "evidence_coverage_percent": 100,
    "recommendation_coverage_percent": 100,
    "docs_coverage_for_high_risk_percent": 100,
    "contract_violations": 0
  },
  "signal_quality": {
    "findings_total": 3,
    "evidence_coverage_percent": 100,
    "recommendation_coverage_percent": 100,
    "docs_coverage_for_high_risk_percent": 100,
    "contract_violations": 0
  },
  "local_feedback": {
    "feedback_path": ".repopilot/feedback.yml",
    "suppressions_loaded": 1,
    "suppressed_findings_count": 1,
    "unmatched_suppressions_count": 0,
    "invalid_suppressions_count": 0,
    "unmatched_suppressions": [],
    "parse_error": null
  },
  "diagnostics": [],
  "findings": []
}
```

### Top-level metadata

| Field | Type | Description |
|---|---|---|
| `schema_version` | string | RepoPilot JSON report schema version. |
| `repopilot_version` | string | RepoPilot binary version that produced the report. |
| `report` | object | Versioned report envelope for consumers that prefer metadata under one stable object. |
| `assessment_status` | string | Scan and baseline-scan scope: `assessed` when at least one file was analyzed, otherwise `not_assessed`. This is not a safety verdict; review carries its canonical proof in `change_proof` and its compatibility readiness record in `merge_readiness`. |
| `risk_summary` | object | Aggregate priority counts and average risk score derived from finding risk assessments. |
| `health_score` | number | Visible health after the selected profile and explicit filters; retained for compatibility. |
| `maintainability_score` | number | Stable score for findings hidden by the default visibility policy, computed before explicit filters. |
| `raw_findings_count` | number | Findings before the default visibility profile hides strict-only suggestions. |
| `visible_findings_count` | number | Findings rendered in the current report after visibility, feedback, and explicit filters. |
| `hidden_suggestions_count` | number | Findings hidden by the default profile but available through `--profile strict`. |
| `raw_signal_quality` | object | Aggregate confidence, lifecycle, source, coverage, and contract metrics before visibility filtering. |
| `visible_signal_quality` | object | Aggregate quality for findings visible in this report. |
| `signal_quality` | object | Compatibility alias for `visible_signal_quality`. |
| `cache_telemetry` | object | Optional changed-scan cache summary with hits, misses, changed-file reasons, per-file cache decisions, and cache timing impact. |
| `scan_timings` | object | Optional engine timing metadata. `file_scan_us` remains the compatibility aggregate; newer fields break out `discovery_us`, `file_analysis_us`, `parse_us` (tree-sitter parsing within file analysis), `enrichment_us`, `risk_scoring_us`, `contract_validation_us`, and `report_finalization_us`. |
| `workspace_coverage` | array | Present for `scan --workspace`; one file-coverage record for the workspace root and each detected package. |
| `local_feedback` | object | Optional summary of `.repopilot/feedback.yml` suppressions applied during this scan or review. |
| `diagnostics` | array | Optional structured warnings/errors captured during a scan, such as workspace partial failures. |
| `rule_false_positive_notes` | object | Optional map of rule id → registry false-positive notes for every rule that fired, so consumers can self-triage without a catalog lookup. |

Diagnostics use `{ code, severity, message, path? }`. Recoverable diagnostics
with `warning` severity are report-only and keep the scan exit code at `0`
unless a finding gate fails. A reportable `error` diagnostic is written into the
requested report/receipt and then exits with RepoPilot runtime code `3`.

`schema_version` is intentionally separate from the binary version. Patch releases
may fix bugs without changing the report schema, while future minor releases can
evolve the schema in a documented way.

### Workspace file coverage

`scan --workspace --format json` adds `workspace_coverage`. Each entry contains a
repo-relative package `path`, discovered and analyzed counts, skipped and
unsupported counts, a language breakdown, and bounded reasons where evidence is
incomplete. The root entry covers files outside detected packages; package entries
cover each package separately.

`files_discovered` follows the scan counters after ignore and exclude filters.
`files_skipped` sums low-signal, oversized, binary, and `--max-files` skips.
`repopilotignore_skipped` is reported separately because those files are excluded
before discovery. `files_unsupported` counts files whose language has no registered
language support profile; those files still receive generic file checks, so this
count can overlap `files_analyzed`. Recognized languages also carry a
`support_level`. Language rows count analyzed and per-file skipped files; package
limit and ignore exclusions are only available in the package totals.

Each `reasons` item has a stable `code`, count, explanation, and up to three
repo-relative `examples`. Current reasons identify low-signal policy skips,
parser syntax failures, unresolved local imports, and package scan failures.

Binary `0.30.0-rc.1` emits schema `0.27` for scan, baseline-scan, and review; 0.23–0.27 changes to that schema are additive.
Schema numbers are monotonic contract revisions, not predictions of the next
RepoPilot package version.

### Assessment boundaries

`assessment_status` applies to scan and baseline-scan scope: `assessed` means
that at least one file was analyzed, while `not_assessed` means that the
requested scope produced no analyzed files. This is not a safety verdict.
`PASS` and health scores describe the analyzed scope only; unsupported scope
and excluded files remain outside that claim and must not be read as silently
verified.

### Compatibility

RepoPilot renders JSON through explicit report DTOs instead of serializing the
internal scan model directly. Schema `0.13` intentionally renamed scope counters
for accuracy:

- consumers should read `files_analyzed`, `non_empty_lines`, and
  `large_files_skipped`;
- future tools can branch on `schema_version` when parsing reports;
- consumers should prefer `report.schema_version` when they want a single
  envelope object, while top-level `schema_version` remains present for direct
  scripts.

Schema `0.14` adds optional `local_feedback` metadata to scan, baseline-scan,
review, and receipt output.

Schema `0.15` adds finding provenance, typed risk signal sources, `risk-v3`,
finding-contract diagnostics, and `signal_quality` metrics.

Schema `0.16` adds context graph report and cache diagnostics. Schema `0.17`
adds raw-vs-visible finding and signal-quality metrics so default-profile
reports do not look clean when meaningful strict-only findings were hidden.
Schema `0.18` adds the stable review-signal contract, suppression/gate metadata,
and the explicit review gate result. Schema `0.19` makes the rule registry the
single source of truth for finding severity/confidence and adds the optional
`rule_false_positive_notes` map. Schema `0.20` adds optional replayable Knowledge Engine decision provenance to
findings. Schema `0.21` adds occurrence identity and canonical decision records;
schema `0.22` adds bounded dependency impact paths; schema `0.23` adds
deterministic verification plans for review signals; schema `0.24` adds the
stable `maintainability_score` alongside the compatible visible `health_score`.
Schema `0.25` adds explicit local verification outcomes to review. Verification
outcomes may additionally carry the additive `diagnostics` record described in
[`verification-provenance-v1.md`](engineering/verification-provenance-v1.md);
this does not change the schema version or existing fields. Schema `0.26`
adds `assessment_status` to scan and baseline-scan. Review also uses `0.26`
because all three DTOs share the schema version; it does not gain that top-level
field. Schema `0.27` adds deterministic shortest import routes to each review
impact entry. Existing direct and transitive dependent lists keep their prior
meaning.

Migration from pre-`0.13` reports is intentionally consumer-owned:

| Historical field | Current field |
|---|---|
| `files_count` | `files_analyzed` |
| `lines_of_code` | `non_empty_lines` |
| `skipped_files_count` | `large_files_skipped` |

The current scan-report reader accepts `0.16`, `0.17`, `0.18`, `0.19`, `0.20`,
`0.21`, `0.22`, `0.23`, `0.24`, `0.25`, `0.26`, and current `0.27` scan reports. Older
versions (including `0.15`) and unknown schema versions are rejected.
This is current-reader ingestion of older scan output, not evidence that older
released readers accept new output or that review reports are scan-reader input.
Consumers that reject unknown schema versions may need an update even for
additive fields. Baseline snapshot files follow their separate baseline schema
policy; they are not baseline-scan output reports.

The [version-provenanced compatibility matrix](engineering/v0.23-compatibility-matrix.md)
separates released-producer support, old-reader rejection, synthetic transition
fixtures, and surfaces that do not ingest scan JSON. In particular, released
0.20.0 and 0.21.0 Rust readers reject schema 0.26 by design; 0.22.0 and later accept it.

When a stored history receipt cannot be compared with the current run,
RepoPilot emits warning `history.comparison-unavailable` with a stable mismatch
reason. It omits the risk delta and does not classify any prior finding as
resolved. Console, Markdown, and JSON output all expose the reason; the warning
does not change the scan or review exit code.

## Baseline JSON reports

When a scan is rendered with a baseline, the JSON report also includes the same
schema metadata:

```bash
repopilot scan . \
  --baseline .repopilot/baseline.json \
  --format json \
  --output repopilot-baseline-report.json
```

Example shape:

```json
{
  "schema_version": "0.27",
  "repopilot_version": "0.30.0-rc.1",
  "report": {
    "kind": "baseline-scan",
    "schema_version": "0.27",
    "repopilot_version": "0.30.0-rc.1"
  },
  "root_path": ".",
  "files_analyzed": 42,
  "assessment_status": "assessed",
  "risk_summary": {
    "total": 12,
    "counts": { "p0": 0, "p1": 2, "p2": 5, "p3": 5 },
    "highest_priority": "P1",
    "average_score": 46
  },
  "baseline": {
    "path": ".repopilot/baseline.json",
    "new_findings": 2,
    "existing_findings": 10,
    "resolved_findings": 1
  },
  "resolved": [
    {
      "key": "security.secret-candidate:src/old.py:9c1a2b3d4e5f6789",
      "rule_id": "security.secret-candidate",
      "severity": "high",
      "path": "src/old.py",
      "message": "Possible secret detected"
    }
  ],
  "diagnostics": [],
  "findings": []
}
```

`resolved` lists baseline findings absent from this scan and is omitted entirely
when empty. Each entry carries only what the baseline snapshot itself stored —
`key`, `rule_id`, `severity`, `path`, `message` — not a full `Finding`, since
the source location that produced it may no longer exist to re-derive one
from.

## Review JSON reports

Envelope excerpt (the remaining review fields are omitted here):

```json
{
  "schema_version": "0.27",
  "repopilot_version": "0.30.0-rc.1",
  "report": {
    "kind": "review",
    "schema_version": "0.27",
    "repopilot_version": "0.30.0-rc.1"
  }
}
```

`repopilot review --format json` uses the same envelope policy with
`report.kind = "review"`. Review reports include scan scope, changed files,
blast-radius files, `risk_summary`, structured diagnostics, baseline metadata,
optional `local_feedback`, CI gate metadata when requested, and per-finding
`in_diff` / `baseline_status` classification. `tiered_signals` entries include
`signal_id`, namespaced `kind`, `family`, `tier`, `confidence`, path and line
ranges, merged evidence lines, headline/detail/blast radius, provenance,
suppression state, and gate eligibility. `family` is one of `boundary`,
`behavioral`, `algorithmic`, `taint`, `integrity` (tests newly skipped,
focused, removed, or weakened assertions: `integrity.test-skipped`,
`integrity.test-focused`, `integrity.test-removed`,
`integrity.assertions-removed`, `integrity.assertions-weakened`,
`integrity.assertions-unreachable`, `integrity.assertions-trivialized`,
`integrity.async-assertions-detached`,
`integrity.suppression-added`,
`integrity.gate-relaxed`, `integrity.required-check-removed`,
`integrity.dependency-lock-mismatch`,
`integrity.review-suppression-added`), or `volume`.
Integrity signals never create a verification obligation. `review_gate` is independent from the
finding-only `ci_gate`. `review_timings` reports `diff_loading_us`,
`review_signals_us`, `gating_us`, `rendering_us`, and `integrity_us` (the integrity
analysis share of `review_signals_us`).

When a changed JS/TS declaration index is available, review reports also include
`symbol_impact`: matched declaration changes, before/after direct callers and
test calls, coverage limits, and unresolved or ambiguous call reasons. This
field is informational and does not affect findings or gates. SARIF carries the
same map under `runs[].properties.symbolImpact`.

`impact_paths.files` retains `direct_dependents` and `transitive_dependents` and
adds `routes`. Each route names a `dependent` and a deterministic shortest
static import path in `files`, beginning with the changed file and ending at
that dependent. Routes stop at the configured impact depth. They show graph
evidence for where to look; they do not establish runtime reachability.

`integrity.assertions-weakened` is a maybe-tier candidate for an existing JS/TS
test that changes object matching from exact `toEqual` to partial
`toMatchObject` or `toEqual(expect.objectContaining({...}))` matching.
It also follows a changed named value export through a directly resolved named
import to an unchanged test that calls it directly. This is limited to one
helper hop and requires an unambiguous helper and test name. The signal asks
whether that weaker matcher is intentional; it does not prove the test would
miss a real regression.

The semantic test-integrity pilot emits maybe-tier signals for assertions after
supported unconditional returns or constant-dead branches, for a negative DOM
query inside `waitFor` when a dominating `unmount()` already removed the tree,
and for JavaScript/TypeScript `.resolves` / `.rejects` matchers in async tests
that are neither awaited nor returned. It supports straight-line code and
bounded `if` / `else` flow in JavaScript/TypeScript, Rust, Python, and Go.
Loops, exception flow, match/switch, nested callback effects, and other
unsupported constructs suppress the reachability conclusion. These signals
describe a syntax pilot, not compiler-level proof.

When supplied, a review also carries `change_proof.intent_drift` with the
bounded declared scope, observed changed/impacted paths, canonical contract
families, configured critical-path intersections, and missing selected
verification IDs. Its status is `not-supplied`, `within-scope`, or `drifted`.
`not-supplied` is informational; `drifted` adds an additive `intent-drift`
proof reason and never suppresses findings or failed verification. The same
record is returned by the MCP review tool and retained in stored MCP analysis
handles.

For `behavioral.removed-export-still-imported`, B2.1 adds the optional
`target_path` field to the canonical review signal. `path` and its line range
remain the direct import evidence in the surviving caller, while
`target_path` is the changed exporter whose named or default export was removed. The
signal is High-confidence and definitely-sensitive only after RepoPilot's local
AST and target-matched resolver checks prove the relationship. It is change-aware evidence for
direct named and default `.ts`, `.tsx`, `.js`, and `.jsx` imports/exports; path aliases,
package imports, namespace forms, re-exports, CommonJS/dynamic forms, and
imports whose selected-target resolver selection is not the changed exporter are not
reported as broken code. A changed exporter that still forwards the name through
`export { name } from "..."`, or that can forward any name through
`export * from "..."`, is not reported either. Its verification plan
asks the user to inspect the change and run the repository's declared
type-check, build, or test command manually—RepoPilot does not execute those
commands.

Direct default-export removal supports JS/TS declaration and expression forms,
plus `export default local` and `export { local as default }` when a top-level
local declaration proves the binding. Default and named exports have distinct
symbol names. Imported aliases and forwarding remain uncertain; a surviving
forwarded default suppresses removal proof. Parse errors, namespace/dynamic/
CommonJS forms and unsupported extensions remain outside this proof. The same
caller occurrence is retained by CLI and MCP review and changed scans (including
cached runs). Full scans have no historical exporter facts and do not infer
removal. These claims are backed by synthetic fixtures, not measured zoo accuracy.

This optional field is backward-compatible in serialized review JSON: existing
signals continue to omit it. It is nevertheless a source compatibility change
for Rust users that construct the public `ReviewSignal` with a struct literal;
those literals must now provide `target_path`, normally as `None`.

Review JSON also carries an additive top-level `evidence` object. It contains
the evidence class (`observation`, `supported-proof`, `suspicion`, or
`unknown`), coverage status and scope counts, plus analyzer/schema provenance,
selected checks, unavailable inputs, and a canonical projection hash. When Git
resolves the reviewed refs, `provenance.base_commit` and `provenance.head_commit`
record the exact commits and those revisions are no longer listed as
unavailable; a working-tree review identifies its head by the workspace
revision instead. The object is derived from the same `change_proof` used by
the human renderers; older readers may ignore it without changing existing
fields or exit codes.

`change_proof.coverage.policy_skipped_files` (omitted when zero) counts test,
fixture, example, and generated files the scanner skips by audit policy. They
are disclosed but do not reduce coverage: `excluded_files` counts only
size-limit, binary, file-limit, and `.repopilotignore` exclusions.

Review JSON also carries an additive top-level `decision` object. It is the
single primary assessment for the review and contains `verdict` (`PASS`,
`REVIEW`, `BLOCK`, or `NOT_ASSESSED`), `meaning`, `why`, `limitations`, one
`next_action`, and separate `gates.ci` / `gates.review` states. The decision
verdict maps from `change_proof`; a configured gate failure is also recorded as
a proof reason where applicable, while the gate field reports its threshold
result separately. Without any configured or recorded verification check, a
`REVIEW` whose only reasons are that missing setup becomes `PASS` with a
`limitations` entry that the change is not verified; `change_proof.verdict`
stays `REVIEW`. `merge_readiness` is a compatibility record with older
`ready` / `review` / `blocked` semantics and can differ from Change Proof when
the selected proof policy is insufficient. See
[Read the review result](commands.md#read-the-review-result) for the user-facing
mapping and example.
Empty, unsupported, or partially analyzed scopes remain `NOT_ASSESSED` or
`REVIEW` and are never promoted to `PASS`.

Console, Markdown, and HTML use this same `decision.next_action` as the primary
next step. At console findings detail, a separate `Details` hint points to
`--detail full` for the complete inventory and evidence; it does not add
another action or alter the structured decision.

## Review HTML reports

`repopilot review --format html --output review.html` writes a self-contained
local report. Its first screen is the canonical decision block and Proof Card:
one primary decision, meaning, reasons, one next action, independent CI/review
gate states, Change Proof verdict, evidence class, legacy merge readiness,
proof policy, analyzed scope, verification evidence, and provenance inputs.
`SUPPORTED PROOF` is emitted only for a
complete supported scope; limited coverage is shown as `SUSPICION`, while an
unavailable scope is `UNKNOWN`.
The Change Map then links changed files to
typed contract/consumer deltas and bounded impact paths, followed by review
signals, verification outcomes, and findings.

The report embeds its CSS and small navigation script. It does not load remote
fonts, scripts, source files, or repository data. Repository-controlled paths,
evidence, signal details, and finding text are HTML-escaped before rendering;
large signal and finding lists remain bounded in the human report while JSON
retains the complete machine-readable record.

### MCP ChangeProof parity

When an MCP review returns an `analysisHandle`, pass that handle to
`repopilot_context`, `repopilot_explain_finding`, or
`repopilot_explain_review_signal`. The returned structured content includes the
same canonical `change_proof`, `evidence`, and additive `decision` objects that
were emitted by the review. The `repopilot://analyses` resource exposes all
three objects in its stored-analysis summary as well. Context content remains
Markdown, while the proof, evidence, and decision stay machine-readable in
`structuredContent`. Finding explanations retain their finding-level
`decision` field and expose the review-level object as `review_decision` to
avoid a name collision.

## Audit receipt JSON

Use `--receipt` when a CI job, release process, or audit trail needs compact
evidence of what RepoPilot scanned without storing the full report:

```bash
repopilot scan . \
  --format markdown \
  --output repopilot-report.md \
  --receipt .repopilot/receipt.json
```

Receipt JSON is intentionally smaller than a scan report and has its own schema:

```json
{
  "schema_version": 6,
  "report": {
    "kind": "receipt",
    "schema_version": "6",
    "repopilot_version": "0.30.0-rc.1"
  },
  "tool": "repopilot",
  "version": "0.27.0",
  "generated_at": "2026-05-16T00:00:00Z",
  "root_path": ".",
  "git": {
    "is_git_repo": true,
    "branch": "main",
    "commit": "abc123",
    "dirty": false
  },
  "scope": {
    "files_discovered": 42,
    "files_analyzed": 40,
    "directories_count": 12,
    "non_empty_lines": 3200
  },
  "findings": {
    "total": 3,
    "critical": 0,
    "high": 1,
    "medium": 2,
    "low": 0,
    "info": 0
  },
  "languages": [],
  "diagnostics": [],
  "local_feedback": null,
  "health_score": 91,
  "maintainability_score": 84
}
```

Receipts do not replace reports. Use reports for human review or downstream
finding details, and receipts for provenance, release evidence, and artifact
upload.

## Finding fields

Every finding includes stable fields documented in [rulesets.md](rulesets.md):

| Field | Type | Description |
|---|---|---|
| `id` | string | Stable finding ID derived from rule, path, and line. |
| `rule_id` | string | Stable rule identifier, for example `security.secret-candidate`. |
| `title` | string | Short human-readable summary. |
| `description` | string | Explanation of why the finding matters. |
| `recommendation` | string | Concrete remediation guidance. Older reports without this field still deserialize, but new reports include it. |
| `category` | string | Finding category. |
| `severity` | string | One of `INFO`, `LOW`, `MEDIUM`, `HIGH`, or `CRITICAL`. |
| `confidence` | string | One of `LOW`, `MEDIUM`, or `HIGH`; used to separate impact from certainty. |
| `risk` | object | Explainable prioritization assessment with `score`, `priority`, stable `signals`, and `formula_version`. |
| `provenance` | object | Detector, lifecycle, signal source, analysis scope, and optional `knowledge_decision` replay data. |
| `docs_url` | string? | Optional documentation link for the rule. |
| `workspace_package` | string? | Optional monorepo package name. |
| `evidence` | array | One or more evidence locations. |

### Canonical finding explanation

Machine reports include an additive `decision.explanation` object alongside
the existing finding fields. It is built once from finding provenance and
reused by JSON, review, baseline, AI-context, SARIF, and MCP projections:

```json
{
  "decision": {
    "explanation": {
      "claim": "The example contract is indicated by this signal.",
      "evidence_basis": {
        "source": "ast",
        "scope": "file",
        "lifecycle": "stable",
        "location_count": 1
      },
      "limitations": [
        "Static evidence describes a structural signal; it does not by itself prove runtime behavior or user impact."
      ],
      "next_action": "Confirm the cited evidence, then apply the recommendation."
    }
  }
}
```

`claim` is the rule description, while `evidence_basis` states how the
finding was produced. `limitations` are conservative boundaries: they do not
turn static evidence into proof of runtime reachability, exploitability, test
execution, or user impact. Heuristic, preview/experimental, non-file-scope,
import-graph, and missing-location cases receive additional limits. The
existing `occurrence_key`, evidence locations, recommendation, and verification
plan remain authoritative and unchanged.

### Knowledge-decision provenance

Knowledge-aware findings may include:

```json
{
  "knowledge_decision": {
    "base_severity": "MEDIUM",
    "signal": "rust.panic",
    "action": "upgrade",
    "decided_severity": "HIGH",
    "reason": "panic in reusable domain code"
  }
}
```

The nested field is omitted when a finding does not use a Knowledge Engine
decision. `decided_severity` is the Knowledge Engine output; the finding-level
`severity` remains authoritative after detector-local policy.

### Risk object

RepoPilot uses `risk-v4` for deterministic, explainable prioritization. Priority is
derived from the score and capped by the finding's severity (see the
[risk engine](risk-engine.md)):

```json
{
  "score": 67,
  "priority": "P2",
  "formula_version": "risk-v4",
  "signals": [
    {
      "id": "severity.medium",
      "label": "severity",
      "weight": 45,
      "reason": "medium severity finding",
      "source": "severity"
    },
    {
      "id": "cluster.repeated",
      "label": "cluster",
      "weight": 7,
      "reason": "same rule appears repeatedly in the same repository area",
      "source": "cluster"
    }
  ]
}
```

Markdown and console reports include a Top Risk Clusters section that groups
repeated findings by rule and repository area. JSON keeps individual findings so
baselines, SARIF, and scripts can continue to address exact evidence locations.

See [Risk Engine](risk-engine.md) for priority buckets, signal families, and
calibration policy.

SARIF output carries the same category, recommendation, confidence, baseline
status, and workspace package metadata in result properties when available.
Review SARIF additionally carries optional run-level `changeProof` and
`evidence` and `verification` properties. `changeProof` and `evidence` are the
same gated canonical records used by review JSON/Markdown/HTML projections;
`changeProof` is the canonical proof and `evidence` records its claim strength,
coverage, and provenance. The Action summary reads this object when present and
keeps a compatible fallback for older review JSON. `verification` preserves
the recorded check outcomes, including skipped and revision-incompatible states,
and may include complete normalized test-node diagnostics or an explicit
unavailable limitation.
Scan and baseline SARIF omit these review-only properties.

## Recommended usage

For local review:

```bash
repopilot scan . --format markdown --output repopilot-report.md
```

For scripts:

```bash
repopilot scan . --format json --output report.json
```


## Machine-readable DTO ownership

All machine-readable JSON DTOs live in `report::schema`:

- scan JSON reports;
- baseline scan JSON reports;
- review JSON reports;
- report envelope parsing helpers.

Output modules should render these DTOs instead of owning separate schema
structures. This keeps CLI output, embedded API usage, and compatibility parsing
aligned.
