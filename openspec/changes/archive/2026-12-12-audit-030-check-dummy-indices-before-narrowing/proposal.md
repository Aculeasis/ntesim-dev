# Proposal

## Why

With one target, WASM accepts 4294967296 as target zero in two declarations. The same source fails on native.

## What Changes

- Resolve numeric incoming sources and dummy targets through one checked declaration path.
- Keep named target diagnostics consistent across native and browser builds.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `wasm-transport` will require equivalent target resolution and diagnostics across host widths.

## Impact

Rust DSL compilation, native diagnostics and Studio validation change for oversized indices. Valid script syntax stays intact. No prerequisite change.
