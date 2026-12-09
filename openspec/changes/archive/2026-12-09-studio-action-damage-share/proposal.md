# Proposal

## Why

The Actions card omits a separate QTE count and cannot show which types of actions contributed to each character's damage.

## What Changes

- Order and relabel the action categories and include admitted QTEs.
- Add a Damage share view with a full-width breakdown for each character who dealt damage. Segment details show the share and mean damage.
- **BREAKING** Require per-character damage by action type in portable results.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `studio-application` gains an ordered action breakdown with Counts and Damage share views.

## Impact

Rust report aggregation, compact WASM observations, portable Studio reports and the Actions card.
