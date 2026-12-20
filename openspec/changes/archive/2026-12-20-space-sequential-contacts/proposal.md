# Proposal

## Why

Several attacks deliver all hits at the press. This prevents partial damage on interruption and settles energy and buffs too early.

## What Changes

- Audit the roster for sequential contacts that share a timestamp.
- Bind each supported sequence to its own timing evidence and preserve simultaneous deliveries.
- Apply cancellation only to outstanding cast work.

## Capabilities

### New Capabilities

### Modified Capabilities

- `combat-execution` will settle each sequential contact at its own deadline in source execution and replay.

## Impact

Rust combat execution shared by native and WASM, character mechanics cards and tests. Existing scripts can produce different damage and resource totals. The DSL and transport stay unchanged.
