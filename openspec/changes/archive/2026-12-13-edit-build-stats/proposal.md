## Why

The build dialog shows saved totals while users edit and requires manual script changes for additive stats. Users need to check the impact of a build before applying it.

## What Changes

- Limit edited character and weapon levels to their caps.
- Edit summed additions and preview changes to projected stats without saving.
- **BREAKING** Include exact additive totals in the complete build edit request.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `script-inspection` — verify and consolidate changed additions.
- `studio-application` — link levels to caps, edit additions and compare projected stats.

## Impact

Rust source editing, the existing WASM request, Studio build controls, tests and references.
