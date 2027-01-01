# Proposal

## Why

Selecting Lacrimosa's fifth awakening currently halts runs at the first Nightmare tick. Players need the resulting target HP and self-healing to affect later combat.

## What Changes

- Settle source-owned Nightmare ticks with a temporary target MaxHP reduction and periodic self-healing.
- Reconcile proportional HP changes separately from damage in native and browser reports. Retain the existing Fadia transfer rules and A3 diagnostic.

## Capabilities

### New Capabilities

### Modified Capabilities

- `combat-execution` covers structural target HP changes and timed self-healing.

## Impact

Rust combat state, compact trials, report validation, Studio replay and Lacrimosa's mechanics card change. Existing scripts select the effect. Enemy healing inputs remain outside this change.
