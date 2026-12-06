# Proposal

## Why

Rotation authors can use the existing recovery boundary to compare how a sequence plays when each action has time to recover. A scenario option makes this possible with the same authored rotation.

## What Changes

- Accept `rotation_timing=normal|full_recovery` in live scripts. Omission selects normal timing.
- Use the modeled completion boundary for automatic follow-ups in full recovery mode.
- Expose the option in Studio Settings and omit the source setting when applying Normal.

## Capabilities

### New Capabilities

### Modified Capabilities

- `script-execution` gains a scenario policy for automatic follow-up timing.
- `studio-application` gains a source-backed rotation timing setting.

## Impact

Rust live source execution and source editing, Studio Settings and WASM inspection, the DSL reference, and focused native and Worker coverage.
