## Why

Esper Cycle ownership changes damage, resistance channels, and downstream character effects. The shared loop selects damage owners using Cycle Intensity alone, and Lacrimosa's Discord callback admits Tomato Banquet without checking the target's Broken state.

## What Changes

- Audit Blossom, Hexed, Scorch, Nova, Stain, Remora, Charge, and Discord through the shared combat engine, including character producers and listeners.
- Select the Blossom, Scorch, and Nova switch owner using each participant's level-scaled reaction base and live Cycle Intensity.
- Use the Blossom owner's damage element and apply the Chaos Scorch owner's Diabolos resistance ignore.
- Require the target to be Broken before the Discord event for Tomato Banquet to deal damage.
- Require breakthrough two for Daffodil's Blade Draw and report failures when Hexed cannot read its live inputs.
- Trigger Mint's selected Attendance Bonus from allied Blossom and Hexed.

## Capabilities

### Modified Capabilities

- `combat-execution` defines the switch ownership rule and its attribution.
- `characters/lacrimosa` specifies the Broken-state boundary for Tomato Banquet.

## Impact

The shared Rust engine changes damage and source attribution in native and WASM results. Existing receipt fields carry the selected owner and switch participants.
