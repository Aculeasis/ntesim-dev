# Compact replay player

## Why
Comparing a rotation with the game requires frequent stepping and seeking. The two control rows take space and scroll out of reach while inspecting events.

## What Changes
- Combine transport, speed, clocks and sample selection above the full-width seek bar on wide screens.
- Offer a toggle after Load sample for a floating player at the lower right of Replay.

## Capabilities
### New Capabilities
None.

### Modified Capabilities
- `studio-application` gains a browser preference for replay controls.

## Impact
Studio UI, browser preference storage and playback checks. Simulation inputs, reports and engine behavior stay unchanged.
