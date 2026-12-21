# Proposal

## Why

One unavailable input currently hides all later issues in a draft. Players need to see the DPS impact and frequency of blocks across trials while preserving strict validation by default.

## What Changes

- Allow scripts to opt into waiting for recoverable actions and skipping unavailable inputs with structured warnings.
- Group warnings by cause and character with source lines, wait time and skips.
- Keep progress and draft feedback in a stable position across Studio views.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `combat-execution` defines admission safety.
- `script-execution` defines strict and relaxed input behavior.
- `wasm-transport` preserves trial warning summaries.
- `studio-application` exposes the setting and warning strip.

## Impact

Rust source execution, shared trial reporting, CLI, WASM, Worker and Studio change together.
