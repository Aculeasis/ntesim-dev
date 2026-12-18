## Why

The client defines a personal lock after leaving the field. The current switch check allows immediate returns and can block the wrong character.

## What Changes

- **BREAKING** Reject early returns until 900 ms of absolute time after field exit. Keep other ready characters available immediately.
- Preserve input delays, action restrictions and explicit scenario timing overrides.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `combat-execution` gains personal re-entry eligibility for real character switches.

## Impact

Rust admission, Support readiness, projected swaps, tests and mechanics documentation change. Team List rotations stay untouched and outside validation.
