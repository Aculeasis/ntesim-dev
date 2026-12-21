# Proposal

## Why

Team authors need to recognize repeatable button sequences and variations across visits. A full single-seed script makes these patterns hard to scan.

## What Changes

Add a compact terminal view to `flatten-script` with repeated inputs, character visits, a possible opening and selectable round boundaries. Keep verified script export available in the same invocation.

## Capabilities

### New Capabilities

### Modified Capabilities

- `script-execution` gains a human-readable view of a verified native rotation.

## Impact

Rust content export, CLI, native tests and author guidance. Simulation, WASM and Studio behavior stay unchanged.
