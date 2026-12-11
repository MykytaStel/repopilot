# RP30-11 — Semantic test contracts

Status: implementation and local gates complete; PR pending.

## Scope

Add a deterministic, bounded semantic IR and control-flow projection for
JavaScript/TypeScript, Rust, Python, and Go. Record simple assignments, direct
calls, `if` branches, returns, source ranges, and unsupported constructs. Build
basic blocks for straight-line code and supported `if`/`else` statements; do
not infer reachability through assigned variable conditions, loops, exception
handlers, match/switch, or dynamic control flow. Only literal boolean branch
conditions are pruned, avoiding guesses across shadowed bindings.

Use the projection in test-integrity review to detect assertions made
unreachable by a supported return or constant branch, the observed
React-Testing-Library negative query after `unmount()`, and detached
JavaScript/TypeScript promise matchers that lack `await` or `return`. Existing
constant-only assertion filtering remains in place.

## Evidence and controls

- Pin [`rolling-scopes/rsschool-app#2987`](https://github.com/rolling-scopes/rsschool-app/pull/2987)
  (`ih-083`) at base `e6d077ac2028f937dd105971370d48bfa7259b57` and head
  `946feae530d2c8319670bb30b72f0c07cb89781e` as the motivating
  post-`unmount()` assertion regression.
- Keep `ih-084`, `ih-003`, and `ih-082` as justified assertion-change controls;
  an async test with awaited `userEvent` operations and a returned promise
  matcher are safe async controls.
- Add one minimal paired unreachable-assertion gap probe each for Rust, Python,
  and Go. Record baseline and updated detector outcomes and safe-control results
  as fixture counts. These probes measure the stated cases only; they are not a
  language-family accuracy estimate.

## Measured fixture results

| Check | Count | Result |
|---|---:|---|
| `ih-083` post-unmount regression | 1 | 1/1 emits `integrity.assertions-trivialized` |
| Rust unreachable assertion probe | 1 | Baseline count-only comparison 0/1; CFG pilot 1/1 |
| Python unreachable assertion probe | 1 | Baseline count-only comparison 0/1; CFG pilot 1/1 |
| Go unreachable assertion probe | 1 | Baseline count-only comparison 0/1; CFG pilot 1/1 |
| Targeted safe controls (`ih-084`, `ih-003`, `ih-082`, awaited interaction, returned matcher) | 5 | 0 new semantic signals; `ih-084` retains its existing removed-assertion signal |

The Rust/Python/Go baseline result follows from equal pre/post assertion counts
in each paired fixture, which the existing count-only rule treats as unchanged.
These are controlled probes, not an independent benchmark or a family-level
precision/recall estimate.

## Acceptance

- IR schema version, operation order, block IDs, edges, ranges, and unsupported
  records serialize deterministically under fixed source and budgets.
- Source, node, function, block, operation, and nesting budgets fail closed to
  partial/unavailable coverage; unsupported control flow never yields a
  reachability claim.
- Review emits additive integrity signals for newly unreachable/trivialized
  assertions and detached async matchers; safe controls remain quiet.
- Rust, Python, and Go each have a paired regression test that fails under the
  pre-change detector and passes with the bounded CFG pilot.
- CLI and MCP retain the same signal kinds and evidence. Existing test
  accounting, parser, and review gates remain unchanged outside these signals.
