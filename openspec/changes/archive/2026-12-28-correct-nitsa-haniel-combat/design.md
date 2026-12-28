# Design

## Context

The [proposal](proposal.md) covers the affected inputs and damage. The [combat scenarios](specs/combat-execution/spec.md) exercise changes that a single total or equal-rank build can conceal.

## Goals and limits

Keep one causal event stream for source execution, command replay and both Rust front ends. Preserve action identity, live target checks, absolute and World clock separation and exact fractions. Keep input syntax, command formats, Worker and UI unchanged. Enemy movement, missed hits from range and human input latency remain outside this model.

## Decisions

### Team ATK

Both Haniel custom magnitudes look up Skill by character. The Ace carrier also adds a scalable flat attribute at its own Ultimate rank. Resolve the two terms independently and combine them in the existing Ace grant since they end together. Using the Ultimate coordinate for both terms changes every unequal-rank rotation. A rounded grant loses the fractional contribution. Apply Hootie's aura before the throw impact. Preserve the existing observation boundary for a new summon's Harmony counter so creation alone cannot earn its first stack. Keep the existing zero-flight approximation and interruption boundaries.

### Weapon effects

Distinguish a wearer who has never entered from one who has left. The PlayerChanged return path clears earned front stacks. Departure installs the active ally's bonus without removing the front effect. Decide the triggering side on damage and check its cooldown in the delayed callback. Use the existing World clock for the cue and cooldown. Prevent callbacks from granting stale effects after defeat or return. Preserve the active-ally recipient when switching between allies. Keep independent owner state.

### Nitsa

Scattered Thoughts and Sow Fear cooldown reductions have separate maps. A completed Checkmate clears accumulated charge. Suppress further charge at three Emotion while keeping the cooldown map live. Suppressing all gains during Hyperempathy would also discard the gains possible after spending one stack. Leave an uncommitted interruption outside the conversion path.

Use the existing staged Normal input support for a sustained hold from rest, with a single opener contact followed by Checkmate. Only the held branch starts its buffs and pause. Use the final Dread Manifest's own 300 ms hold condition for the direct shortcut. The elapsed time for an ordinary opening is a projection from the connected first contact and held branch. Avoid a global change to unrelated hold thresholds. The held transition requires Condensed Emotion. With no Emotion the opening remains an ordinary Normal with its usual follow-ups. Retain the authoritative hitlag and cancellation paths for both stages.

Haniel's throw supplies a contact cue for Fractured Psyche. Arm the observation once per eligible cast, including playback. Resolve it on the first direct hit with positive HP loss and validate the actors again. Keep the original command parent, bonus before damage and fragment after damage. Leave unmeasured casts on their existing trigger rules.

## Risks and verification

- A change in one attack can change RNG consumption and later resource gates. Compare isolated hit fractions, state transitions and whole rotations independently.
- Unobserved transitions include the shortest ordinary hold, switches during a pending weapon grant and interrupted holds before the branch. Keep assumptions explicit in the mechanics cards, test the modeled boundaries and preserve exact request rejection.
- A new Hootie should not reset an existing summon's earned Harmony on refresh. Exercise both refresh and expiry, including replay.
- Rust owns both CLI and WASM behavior. Existing build, replay and simulation checks cover the shared result. No package or transport migration is required.
