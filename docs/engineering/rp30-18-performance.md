# RP30-18: performance baseline and MCP pagination

Measurement date: 2026-12-11. Host: `darwin-arm64`. RepoPilot: `0.29.0`.

The baseline Rust sources are the parent of the item 17 commit (`f5a84c4`);
item 17 changed scripts and evidence only. The candidate contains the MCP scan
pagination refactor in this item. Both measured binaries use the regular
optimized, stripped release profile:

| Binary | SHA-256 |
|---|---|
| Baseline | `0cadd87b5e1189fe8b1a988302858e45f07f3a7770da859d5cf9e106f8bd7de6` |
| Candidate | `24400f3bd52efb6eb7d87f7c928a27507b015d1bc72bf377795704353330c370` |

## Baseline workloads

`scripts/scan_resource_matrix.py --files-per-language 250` runs cold and warm
full and changed scans on a 1,000-code-file corpus. Its peak RSS comes from
`/usr/bin/time -l`; warm scenarios have three samples. Wall times are local
supporting measurements, not CI budgets.

| Scenario | Before: wall / peak RSS | After: wall / peak RSS |
|---|---:|---:|
| Full cold | 537.483 ms / 40,880 KiB | 534.885 ms / 40,432 KiB |
| Full warm (median / max RSS) | 613.185 ms / 41,952 / 42,144 KiB | 674.011 ms / 41,760 / 41,824 KiB |
| Changed cold | 347.560 ms / 45,904 KiB | 345.214 ms / 46,544 KiB |
| Changed warm (median / max RSS) | 234.321 ms / 44,096 / 44,592 KiB | 226.789 ms / 43,504 / 43,632 KiB |

The matching `scripts/check-scan-performance.js` workload reports the same
graph summary in each binary: 481 graph files / 357 import edges at 480 code
files, and 1,001 graph files / 747 import edges at 1,000 code files. For the
1,000-file case, warm full-scan wall median was 831.77 ms before and 785.28 ms
after; changed-review cold was 535.04 / 469.18 ms, and warm median was
236.75 / 234.29 ms. The five-run median `post_scan_audits_us` was 59,575 / 56,521.
That stage includes graph analysis and other post-scan audits, so it is not a
graph-only timing. The scan matrix met its RSS ceilings before and after.

The pinned 123-file review (`b2ec92e7..c6656898`) measured 1,325.95 ms before
and 1,331.36 ms after; review-signal medians were 604.43 / 606.59 ms. The
20-file integrity review measured 546.47 / 548.67 ms with 20 integrity signals
in both runs. These are effectively unchanged on this local host; the release
budgets passed.

## MCP profile and selected refactor

`scripts/mcp-pagination-benchmark.js` creates 200 TypeScript files with an
import chain and 1,000 TODO markers. RepoPilot reports 1,203 findings; the
benchmark returns 50 findings per page over 25 MCP calls. Each number below is
the median of five fresh-process runs. Server RSS is sampled from `ps` every
25 ms during the run.

| Metric | Before | After |
|---|---:|---:|
| First scan plus first page | 321.94 ms | 277.71 ms |
| Continuation page | 60.44 ms | 50.32 ms |
| Sampled server peak RSS | 52,752 KiB | 38,304 KiB |
| Median page response size | 208,917 bytes | 208,915 bytes |

Both the canonical findings-set SHA-256
(`86663ee7d927674217f7f8e25e4178312931e38f36a71c35f00ad795c989699a`) and
the page-ordered SHA-256
(`1d8b922b923a808d6005705f06438f78a48d8e94ce5c02ca5e224f58f8574065`) matched
across all repeated runs. Finding count, page count, offsets, and response sizes
also matched. The continuation-page median fell about 17%; sampled peak RSS
fell about 27%.

A separate 8-second macOS `sample` capture on the same MCP workload used a
temporary unstripped, `debuginfo=1` release build solely to identify stacks.
Active page calls repeatedly entered `serde_json::Value::deserialize` while
`prepare_analysis_result` materialized the complete findings array. The profile
also showed workspace revision hashing on each request. Pagination now uses a
bounded `DeserializeSeed`: it retains only the selected findings and consumes
the rest as `IgnoredAny`, while preserving report fields and metadata. The
workspace revision check remains unchanged so every page still rejects stale
handles. The profile binary and `.sample` file are temporary local artifacts;
they are not the binaries used for before/after timings.

Only MCP analysis pagination was selected for refactoring. No standalone graph
module appeared as a justified target in this profile; the graph workload is
reported above with exact node/edge counts and the combined post-scan audit
timing. The local scan timings vary between runs, so this evidence makes no
general scan-speed claim.

## Checks

| Check | Result |
|---|---|
| `cargo build --release --bin repopilot` | Passed |
| `cargo fmt --all -- --check` | Passed |
| `cargo clippy --bin repopilot -- -D warnings` | Passed |
| `cargo test --bin repopilot pagination::tests` | Passed: 3 tests |
| `cargo clippy --all-targets --all-features -- -D warnings` | Passed |
| `cargo test --all` | Passed: 1,406 library tests, 129 binary tests, integration tests; 2 library tests ignored |
| `python3 -m unittest scripts/tests/test_scan_resource_matrix.py` | Passed: 5 tests |
| `python3 scripts/release-contract.py check` | Passed after adding RP30-17 and RP30-18 to the engineering index |
| Cold/warm scan resource matrix, before and after | Passed all policy ceilings |
| Scan throughput matrix, before and after | Passed all wall-time budgets |
| Pinned large-diff and integrity reviews, before and after | Passed all budgets; stable within local noise |
| `cargo run -- scan . --fail-on-priority p1` | Failed on existing `language.rust.panic-risk` at `src/analysis/parse.rs:76`; the file matches `origin/main` |

The full pre-handoff gate ran; its only failing command was the P1 self-scan
above. The finding is also present on `origin/main` and outside this diff. The
release contract reported that the zoo repositories are not cloned under
`.zoo/`, so no zoo measurement was available. Package-specific npm checks were
not run because this change does not alter package or release contracts.
