# Proposal

## Why

Adjacent damage totals above the safe integer range can round to the same floating-point value. A compact trial can therefore claim more over-cap damage than its actor dealt.

## What Changes

- **BREAKING** Carry exact actor damage in each compact CRIT slot in JSON and binary chunks.
- Reconcile actor totals with damage bins and over-cap subtotals before accepting a chunk. Pool the exact amounts before computing the displayed share.

## Capabilities

### New Capabilities

### Modified Capabilities

- `wasm-transport` requires exact damage reconciliation for compact CRIT observations.

## Impact

Rust observation producers, the shared collector, WASM codecs and the Studio sample reader change together. Combat, saved reports and script syntax stay unchanged.
