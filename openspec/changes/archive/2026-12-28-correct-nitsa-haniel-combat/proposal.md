# Correct Nitsa and Haniel combat

## Why

Haniel's second Skill hit misses its ATK aura, her Ultimate uses the wrong talent for part of its bonus, and her weapon can lose Psyche damage too early. Nitsa can carry unavailable charge into the next cycle, start a held attack through the wrong transition and spend Emotion before an allied attack connects.

## What Changes

- Apply Hootie's ATK when it appears and evaluate both additive parts of Paranormal Ace at their own ranks.
- Preserve Blow up the Crowd's front effects on delayed damage after departure and reset the earned front stacks on return. Respect the delayed stack checks.
- Separate a held transition out of Dread Manifest from the ordinary Normal opening. Preserve one Checkmate pause and account for the opening contact when starting from rest.
- Keep Scattered Thoughts and cooldown reduction independent. Clear the charge on committed Checkmate conversion and prevent carry from the three-Emotion cap.
- Resolve Fractured Psyche from Haniel's Redirect Skill once on contact. Preserve the existing Support and playback contracts.
- Retain the stationary, in-range target model, existing Burst, Checkmate and Break durations, and unverified limits on other follow-up paths.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `combat-execution` covers the team ATK grants, weapon effects, Nitsa's held and replacement inputs and allied conversion.

## Impact

Shared Rust combat content, source input scheduling, deterministic replay, relevant examples, tests and mechanics guides. Existing rotations can change damage and action times. The DSL syntax, transport and Studio controls stay the same.
