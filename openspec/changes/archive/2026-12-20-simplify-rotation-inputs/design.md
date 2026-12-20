## Context

The source runner predicts the next input, while execution admits a command at its actual timestamp. A legal cancel can precede a final hit. Manual windows can also select a gate unrelated to the button that follows.

## Goals / Non-Goals

Keep scripts concise, make intentional clipping reproducible and preserve replay and early switch continuation. Do not infer frame-perfect timings from videos, add latency by default or extend independent fields to completion.

## Decisions

Use the selected input and existing owner gates. Protect outstanding cancellable contacts on automatic offensive transitions, rechecking after events and pauses. Keep Jump and Dodge as deliberate movement and retain ordinary recovery before waits. Remove both timing modes and authored window hints in one migration.

Use an incoming action's after duration measured on the absolute axis from the last press. Replace configured latency on that press. Reject missing anchors, elapsed deadlines and ambiguous local delays. An implicit switch is the first press. Reuse actual command timestamps on replay.

Allow the owner's Ultimate to cancel an attack or Skill with ordinary resource and state checks. Release only the interrupted Elyms Skill pause. Keep settled work and separately launched effects. Recorded early Skill interruptions and player reports motivate this policy. Linko remains an assumption.

## Risks / Trade-offs

Deliberate cancellations can lose damage. Overprotecting independent deliveries would delay ordinary rotations. Compare direct hit receipts, pause clocks and replay, and check migrated scripts for changed timings. Existing scripts using retired syntax require edits.
