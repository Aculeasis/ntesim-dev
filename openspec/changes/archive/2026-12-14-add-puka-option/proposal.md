# Proposal

## Why

Repeating Puka Boot Camp stats for every party member makes it easy to miss a character or count a bonus twice.

## What Changes

- Accept an optional team-wide `puka` level in `options`.
- Expose Puka Boot Camp in Settings. Clearing it omits the option. Zero stays explicit and grants nothing.

## Capabilities

### New Capabilities

### Modified Capabilities

- `script-execution` applies the selected level to each party member.
- `studio-application` edits the level in the shared script.

## Impact

Rust compilation, inspection, CLI and WASM execution, Studio Settings and the script reference share this option. Existing scripts keep their stats.
