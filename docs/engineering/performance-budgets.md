# Performance Budgets

RepoPilot scan performance is part of the product contract. A local-first safety
pass must stay fast enough for pre-commit, AI-agent loops, and CI adoption.

## Initial Budgets

These budgets start with RepoPilot self-scan fixtures and should be tightened as
larger fixture repositories are added:

| Scenario | Budget |
|---|---:|
| Warm full scan accounted engine time | <= 600ms |
| Report finalization | <= 100ms |
| Changed scan cache lookup and reuse | No material regression after cache warmup |

A benchmark update should be explicit when a legitimate scan-engine improvement
changes expected work. Otherwise, avoid merging changes that regress an existing
budget by more than 10%.

## Measurement

Use:

```bash
repopilot scan . --profile strict --timing --format json --output /tmp/repopilot-self-scan.json
```

Track `scan_timings.accounted_engine_us()` from the timing breakdown and
`scan_timings.report_finalization_us` from the JSON report. Keep wall-clock
numbers as supporting context only; the budget should focus on accounted engine
timing so CI host variance does not create noisy failures.

## Benchmark

A Criterion benchmark builds a synthetic 480-file multi-language repository
(Rust, TypeScript, Python, Go) in a temp directory and measures full-scan wall
time:

```bash
cargo bench --bench scan_bench
```

The benchmark lives in `benches/scan_bench.rs`. Use it to record a baseline
before scan-engine changes — notably the shared parsed-AST work — and to prove
the expected speedup afterwards. Criterion stores results under
`target/criterion` and reports the delta versus the previous run, so benchmark
`main` first, then the change branch.

## v0.20 Benchmark Matrix

The following matrix extends the initial budgets for the 0.20 release. The
`self-scan` rows use accounted engine time (see Measurement above). The
synthetic small/medium/large rows below use wall-clock time from
`cargo bench --bench scan_bench` (Criterion, in-process function calls) —
accounted engine time is not yet plumbed through these fixtures, so budgets for
these rows are wall-clock and carry more headroom accordingly.

Synthetic sizes follow `SyntheticSize` in `tests/support/synthetic_repo.rs`:
small ~60 files, medium ~1000 files, large ~3000 files (Rust/TypeScript/Python/Go).

| Scenario | Size | Budget | Notes |
|---|---|---:|---|
| Warm full strict scan | self-scan | <= 600ms | existing 0.19 budget, accounted engine time |
| Report finalization | self-scan | <= 100ms | existing 0.19 budget, accounted engine time |
| Cold changed review | small synthetic | <= 150ms | baseline ~90ms (86-96ms observed); wall-clock, `cargo bench` |
| Warm changed review | small synthetic | <= 200ms | baseline ~124ms (108-132ms observed); at this scale, parsed-cache load/lookup overhead can exceed reparse savings — see note below |
| Warm full strict scan | medium synthetic | <= 700ms | baseline ~442ms (424-460ms observed); ~1000 files; wall-clock |
| Warm full strict scan | large synthetic | <= 1800ms | baseline ~1231ms (1212-1257ms observed); ~3000 files; wall-clock |
| Cold changed review | medium synthetic | <= 500ms | baseline ~303ms (265-339ms observed); ~1000 files; wall-clock |
| Warm changed review | medium synthetic | <= 350ms | baseline ~192ms (156-225ms observed); after cache warm; wall-clock |

Baselines recorded 2026-07-06 on a local Apple Silicon macOS dev machine
(`cargo bench --bench scan_bench`, release profile) — see "Measurement
environment" below; run-to-run variance up to ~30% was observed on this
machine between separate `cargo bench` invocations, which the budgets above
absorb. The release-only smoke gate (`scripts/check-scan-performance.js`,
`npm run scan:performance`) independently measures the medium full-scan and
medium changed-review scenarios by spawning the release binary; its budgets
(`MEDIUM_SCAN_BUDGET_MS`, `MEDIUM_CHANGED_COLD_BUDGET_MS`,
`MEDIUM_CHANGED_WARM_BUDGET_MS`) are separate, generous wall-clock ceilings
tuned for that measurement method and are not expected to match the Criterion
numbers above exactly.

### Small-scale cache overhead

The small-synthetic warm changed review (~124ms) is consistently *slower* than
its cold counterpart (~90ms), reproduced across repeated runs. At ~60 files,
loading and looking up the parsed-facts cache costs more than reparsing the
handful of unchanged files it would save; the benefit only appears at the
medium/large scale, where warm changed review is clearly faster than cold
(~192ms vs ~303ms). This is expected engine behavior, not a benchmark defect.

### Entries marked "to be baselined"

Historical note: the rows above were baselined in this PR (#270). Future
scenarios added to this matrix should follow the same process — a stable
synthetic fixture and a recorded measurement on the pinned environment before a
hard budget is set. The PR that introduces each fixture must record the
baseline and propose a budget. Until then the regression threshold (no more
than 10% unexplained regression) applies relative to the first recorded
measurement.

### Peak memory

Measure peak RSS using `/usr/bin/time -v` (Linux) or `/usr/bin/time -l` (macOS)
as a practical proxy. Record the result alongside the benchmark run. A hard
memory budget should be set only after baseline data from the pinned environment
is available.

### v0.23 scan resource matrix

The release binary can run the synthetic medium matrix with one cold and three
warm samples for full scans, plus one cold and three warm samples for changed
scans:

```bash
npm run scan:resource
```

The command writes `/tmp/repopilot-scan-resource-matrix.json` and records the
host profile, sampler source, workload, medians, maxima, and ceilings. The
checked-in `tests/benchmarks/scan-resource.toml` policy uses 65,536 KiB for
full cold, full warm, and changed cold, and 49,152 KiB for changed warm. The
gate runs on the Ubuntu CI job; unsupported samplers or missing samples fail
the command instead of becoming zeroes.

The reference local run on `darwin-arm64` (2026-09-08, 250 files per language)
reported maxima of 40,240 KiB full cold, 41,664 KiB full warm, 45,664 KiB
changed cold, and 38,400 KiB changed warm. These numbers describe this host
and fixture; changing either requires a new measurement before changing a
ceiling.

### Thread determinism

Output determinism must be verified for 1-thread and multi-thread runs. The
determinism test compares the full JSON report (excluding wall-clock timing)
across `RAYON_NUM_THREADS=1` and default thread counts. `tests/perf_matrix.rs`
enforces this as a `cargo test --all` CI gate across 1/2/4 `RAYON_NUM_THREADS`
on the small and medium synthetic repos (`tests/support/synthetic_repo.rs`),
alongside the pre-existing tiny-fixture determinism tests in
`tests/parallel_scan.rs` and `tests/scan_changed_cache_cli.rs`.

### Cache behavior

Benchmark runs should record cache hit, miss, and invalidation rates for warm
scenarios. The cache benchmark covers:

- unchanged workspace (expect full hit);
- single file changed (expect targeted miss);
- new file added (expect miss for new file, hit for others);
- file removed (expect invalidation for removed file and its dependents).

`tests/perf_matrix.rs` enforces these four scenarios as a `cargo test --all` CI
gate against the parsed-cache v2 (#268) `cache_telemetry` fields on a small git
fixture. Wall-clock timing for the matrix above stays release-only
(`scripts/check-scan-performance.js`) since Criterion-scale timing is too noisy
for a per-PR gate.

### Measurement environment

Pin the benchmark environment to a specific machine profile or CI runner type.
Record the profile alongside results so regressions are comparable. Local
developer machines are acceptable for relative comparisons; absolute budgets
should be validated on the pinned environment.

### Rules for budget changes

- A benchmark update must be explicit and justified when a legitimate engine
  improvement changes expected work.
- Do not silently increase a budget. Any budget increase requires a PR
  description explaining the reason.
- Do not claim a speedup before it is measured on the pinned environment with the
  full benchmark matrix.
- The 10% regression threshold applies to accounted engine time. Wall-clock
  regressions are supporting context only.

### Separating accounted engine time from wall-clock time

Accounted engine time (`scan_timings.accounted_engine_us()`) includes parsing,
rule execution, graph construction, and report finalization. It excludes process
startup, argument parsing, I/O to the output file, and terminal rendering.
Wall-clock time is useful for user experience but is affected by system load,
I/O scheduling, and terminal speed. Budget enforcement uses accounted engine time
only.

### Baselining a change

Before measuring a change branch:

```bash
git switch main
cargo bench --bench scan_bench       # record baseline
git switch <change-branch>
cargo bench --bench scan_bench       # compare against baseline
```

Criterion stores results under `target/criterion` and reports the delta. The
baseline measurement must be on the same machine profile as the change
measurement.

### v0.24 large-diff changed review

`npm run review:performance` includes a real historical review of the pinned
123-file range `b2ec92e731f1035461e20871086f88aa04e315ce` to
`c6656898cd706b5e4759e6727c50f2fa2c6ef2ca`. It performs one warm-up, checks
that the full normalized JSON reports agree across five measured runs, verifies
all 123 paths appear in the report and its requested-file coverage, and enforces
a median wall-clock budget of 2,100 ms. Normalization omits only scan/review
timings and cache telemetry. CI fetches full Git history so both pinned commits
are available.

On the same local `darwin-arm64` host, the pre-change release binary measured
4,461 ms median and the batched implementation measured 1,649.37 ms median
(2.7× faster); its review-signal timing fell from 3,976 ms to 707.37 ms
(5.6× faster). The
earlier 9.4 s / 122-file observation remains the roadmap motivation; the pinned
range and same-harness comparison provide the reproducible baseline for this
gate.

The same script also runs an integrity workload
(`scripts/review-performance-integrity.js`): a 20-file working-tree change of
10 TypeScript test files (40 tests each, with a shared helper) and the 10
sources they cover, where every test file skips one test, renames one, and
drops an assertion from a third. After one warm-up it measures seven runs and
enforces a median under 1,000 ms (RP24-023) and an absolute integrity analysis
budget (`review_timings.integrity_us`) of at most 50 ms (replacing the earlier
10% share gate, which flaked once Linux CI wall medians dropped below 100 ms).
The first version passed locally (5.4–5.6% on `darwin-arm64`) but failed on the
Linux CI runner, where the review is faster: 36 ms of a 172 ms median (21%).
After the first fix, CI measured 9.4–11.8%, still too close to the limit.
Integrity analysis now walks each side of a file once with a single tree
cursor and credits assertions to the enclosing test and helper bodies in that
pass. A `kind_id` lookup skips nodes no recognizer can match, and call chains
are followed by child position instead of a field-name search (the profile's
top cost was `strncmp` inside `child_by_field_name`). Rename tokens are
computed only for removed and new tests, and files are scanned in parallel.
Locally, integrity analysis went from 26–27 ms to 9.9 ms on one thread and
2.8 ms on all cores, about 0.7% of a 435 ms median.

## Fixture Direction

Small, medium, and large synthetic repositories now exist
(`tests/support/synthetic_repo.rs`, shared by `benches/scan_bench.rs`,
`tests/perf_matrix.rs`, and `scripts/check-scan-performance.js`). Determinism
and cache behavior are hard CI gates today via `tests/perf_matrix.rs`
(`cargo test --all`). Scan wall-clock timing remains release-only
(`scripts/check-scan-performance.js`, `verify-release.sh`); changed-review
wall-clock timing also has a pinned real-diff CI budget through
`scripts/check-review-performance.js`.
