## Why

Observed Nova damage depends on whether the same calculation owner reapplies it. The simulator currently replaces any Nova on the target and dispatches status-end effects even during an early detonation.

## What Changes

- Give each damage owner an independent Nova timer on the same target.
- Detonate a pending packet immediately when the same owner reapplies Nova.
- Dispatch Nova status-end effects when the last Nova expires naturally.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `combat-execution` defines Nova reapplication and target status removal.

## Impact

Shared Rust reaction state and character callbacks supply corrected timings to the native CLI and Studio.
