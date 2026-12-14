# Proposal

## Why

Relative Replay keeps playing through periods when its clock stands still. Hotori's Time Stop can leave the player waiting several seconds for the next instant of combat.

## What Changes

- Play and seek on the selected clock, skipping recorded pauses in Relative.
- Retain the effects of skipped hits and allow exact manual inspection in either view.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `studio-application` updates Verified Replay to follow the selected clock.

## Impact

Studio playback controls, rotation navigation and their tests use the sample's existing pause records.
