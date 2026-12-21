# Proposal

## Why

Older Team list rotations schedule swaps from simulation time and hidden cooldowns. Players need high-damage rotations they can reproduce from visible cues.

## What Changes

- Rework all selectable Team list rotations under the existing authoring rules and comparison profile.
- Compare alternatives on the current engine, preserve team identities and builds, and refresh saved scores.
- Correct the off-field Authority and replay interaction that prevents a valid Nanally rotation from completing during Hotori's Ultimate.

## Capabilities

### New Capabilities

### Modified Capabilities

- `studio-application` applies the player-facing rotation guidelines to curated teams.
- `combat-execution` distinguishes a recorded Skill from a new player input after an early switch.

## Impact

Studio preset scripts and generated Team list data, Nanally's Skill in the shared Rust simulator, and affected native and replay tests. The DSL and transport formats remain unchanged.
