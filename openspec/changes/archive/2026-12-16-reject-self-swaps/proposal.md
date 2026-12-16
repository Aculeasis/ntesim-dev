# Proposal

## Why

Repeated swaps to the active character can spend the rest of a rotation in input delay and still produce a successful DPS result. Authors need to see the first redundant press and its source location.

## What Changes

- **BREAKING** Reject an explicit swap to the active character at input admission in live scripts and their replays.
- Explain how to guard a conditional switch and how to wait deliberately.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `script-execution` requires a distinct incoming character for an authored swap.

## Impact

Rust admission serves CLI and Studio through WASM. Existing failure reports carry the diagnostic. Independently scheduled research commands keep their current semantics.
