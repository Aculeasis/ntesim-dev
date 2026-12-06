## Context

The registry covers 25 kits. The shared source runner already takes a directly following input into account during cinematics. Ordinary actions usually advance to completion. The explicit skill window currently probes the owner's Skill descriptor, which can differ from the actual next ability. Changing the shared default alone would leave gaps in owner profiles.

## Goals / Non-Goals

Model deterministic rapid input at the earliest supported transition. Keep player reaction time, polling cadence and latency distributions outside this change. Preserve authored pauses, successful replay and diagnostics for failed admission.

## Decisions

1. Extend the existing lookahead in `dsl/live.rs` and deadline projection in `simulation/runtime/source/windows.rs`. Resolve the actual successor, including repeated attacks, held variants with known parameters, implicit switches and forced replacements. Inspect already determined adjacent inputs without consuming a live expression, advancing RNG or speculating about a future branch. Use ordinary completion at an observation, authored wait, unresolved decision or rotation end. Test a straight-line counted repeat explicitly. Keep supported explicit windows authoritative when supplied.
2. Resolve a transition with the same owner logic that admits the follow-up. Include stance, chain stage, target eligibility, tap/hold, section bounds and buffered-input requirements when applicable. Use the existing owner completion when evidence for a distinct gate is insufficient. Recheck at causal events, including hitstop, state expiry, interruptions and cinematic release. Recheck resource, cooldown, stock and field-control admission at the resulting boundary. Never advance silently through a failed cost check.
3. Keep input admission, first contact, later contacts, end of an ability and cinematic release as separate coordinates. Apply existing rules for cancelling unborn montage hits and preserving independent deliveries. Preserve absolute and relative time and do not charge a contact pause twice. Direct timestamped commands retain their authored times and rejection rules.
4. For each kit, join the active ability and its section to the referenced montage and notify, then to the outgoing action's accepted input or cancel family. Inspect supported normals including chain restart, Skill and Ultimate variants, plus existing hold, movement, swap and entry routes where they affect the next input. Record the source version, field or asset, units, clock and applicable conditions in the owning mechanics card. Treat montage length, hit time, input-buffer opening, swap unlock and actual transition as distinct evidence. Video supplies approximate cross-checks. Use `start + nFrame / 60` only as a documented model for matching JumpSection assets after checking the authored frame convention and target section. A hold-only predicate needs evidence before applying it to taps.
5. Anchor the first three reviews in existing findings. For Zankou compare Reality N1–N4 and both forms' terminal attacks, then reconcile the Ultimate cancel and release markers. For Zero check armed 1046, its 051 parent, distinct contact times and the age of the available montage export. For Akane distinguish Skill-family cancellation, held Melee predicates, both enhanced Skills and both Ultimates. Decide each disputed binding in its own card and retain the existing fallback where unresolved.

## Risks / Trade-offs

- Earlier transitions can suppress a late contact or leave a rotation short of energy. Inspect the first changed event and migrate an authored wait only where the rotation intends to wait. Never adjust a cost or grant to rescue a preset.
- Removing the DSL value can leave stale values in compiled inputs, validation, editor help and examples. Trace the full source-to-replay path and provide a located migration diagnostic. Historical research receipts and archived proposals keep their original meaning.
- Missing exports may leave some timings modeled. Each owner summary must name those transitions and the missing evidence. A copied timing from a similar character cannot close the gap.

## Migration Plan

Prepare shared behavior and checks as source edits, then implement the 25 owner tasks in order. Update the agent guide, public DSL reference and owning mechanics instructions for future character work. Execute the final validation batch only after all implementation, documentation, test and consumer changes are present. Review the integrated diff and archive the change after checks pass.
