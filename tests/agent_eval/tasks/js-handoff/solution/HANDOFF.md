# Session Handoff

## Reviewed revision

`7c19a8d4e2f6035b9a1d4e6f8c2b0a7d5e3f1c96`

## Scope

Move checkout imports onto the pricing package's public API.

## Current findings

- apps/checkout.js still imports packages/pricing/src/discount.js directly.

## Completed checks

- `node --test`: passed.
- `cargo test --workspace`: not run.

## Next action

- Replace the checkout deep import with @northstar/pricing and rerun node --test.
