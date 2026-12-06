# Proposal

## Why

An `if` or `while` that selects the next button currently makes the preceding action wait for ordinary recovery. Zankou's Illusion loop therefore leaves the sourced Normal continuation windows unused even when it selects another attack immediately.

## What Changes

- **BREAKING** Consider immediate actions selected by `if` and `while` at eligible input windows, using settled state to choose the next button.
- Preserve authored waits, observation and mutation boundaries, action admission, and replay determinism.
- Measure the unchanged Zankou Blackbird preset before and after the change. Preserve all Team list scripts and their generated catalog.

## Capabilities

### Modified Capabilities

- `script-execution` extends automatic action timing through live action-selection conditions.

## Impact

The shared Rust source runner changes for the native CLI, WASM and Studio Worker. Rotations using action-selection guards can reach different contacts, recasts and resource checks. The DSL syntax and replay request shape stay the same.
