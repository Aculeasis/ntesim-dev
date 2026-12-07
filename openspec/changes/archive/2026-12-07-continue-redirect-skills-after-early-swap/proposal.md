# Proposal

## Why

Players can switch away while some Redirect Skills finish casting beside the incoming character. Waiting for full recovery when the first legal swap is unknown can overstate field time and understate rotation DPS. A documented provisional window lets the simulation represent that overlap before direct switch timings are measured.

## What Changes

- Give each eligible Redirect variant its own provisional direct switch coordinate, initialized from the identified Jump window. Preserve applicable switch restrictions and cinematic release, and prefer a resolved, source-backed switch window for the exact variant when one exists. Zero's armed Redirect Skill uses a provisional 500 ms opening.
- Transfer field control when the switch is admitted. Let the outgoing Skill finish, with its remaining effects and hits retaining the original cast, owner and timing alongside its committed costs.
- Preserve existing behavior for Chiz held Skills and their buffered Full Grain tap, Iroi's held Transform, Linko's Redirect variants, Skia's under-roof variant, and Lacrimosa's five Devilish Gift techniques. Apply the Jump-derived rule to Morning Tomato. Keep Devilish Gift's 250 ms switch rule tied to its extracted transformation marker.
- Document the provisional windows and their source coordinates in the affected mechanics references. Replace individual modeled windows when direct client evidence or playback measurements establish a better binding.

## Capabilities

### New Capabilities

### Modified Capabilities

- `combat-execution` changes switch admission and the lifetime of an eligible Redirect Skill after field exit.
- `script-execution` uses the resolved Redirect Skill switch deadline for a following explicit or implicit switch in normal rotation timing.

## Impact

- Shared Rust switch admission and character-owned effect producers serve the native CLI, replay, and the Studio WASM Worker. Script syntax and transport can use their existing inputs and receipts.
- Earlier switches can change packet overlap, field time, reaction timing and DPS in existing rotations. Recheck affected maintained rotations and the exact behavior of the exceptions.
