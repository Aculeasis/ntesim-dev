# Proposal

## Why

Targets can have independent Mental resistance. Grouping all damage by character element also hides both direct Mental damage and Nova.

## What Changes

- Accept an optional Mental resistance on targets with the common resistance as default.
- Display it alongside the six elements and separate Mental DPS from its owners' elemental contributions.

## Capabilities

### New Capabilities

### Modified Capabilities

- `script-execution` supports the target override.
- `combat-execution` applies the override and measures settled Mental DPS.
- `studio-application` displays the resistance and partitions the Element chart.

## Impact

Rust script execution, trial summaries, WASM results, Studio reports, playback and saved reports share the changes.
