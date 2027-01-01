## Why

Replay can show a mark and its timer while hiding the bonus that a particular attacker gains from it. Players need to see why the same action can deal different damage to two targets.

## What Changes

- Record exact, read-only personal damage bonuses for each eligible target in detailed runs.
- Let players choose a target beside Active effects and see applicable bonuses with their sources, conditions, channels and timers.
- Keep existing stats, row pinning, hit calculations and playback controls intact.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `combat-execution` records target-dependent personal bonuses separately from general stats.
- `studio-application` shows these bonuses in the selected character's existing effect list.

## Impact

Rust detailed timeline, shared native and WASM report consumers, Replay validation and Combat state. No change to combat outcomes, scripts or compact trials.
