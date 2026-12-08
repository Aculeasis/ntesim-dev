## Context

The shared engine already captures the reaction's damage owner and uses separate world-clock deadlines for the Mental packet and status expiry. The observations and client limits are recorded in `docs/mechanics/shared/cycle-source-findings.md`.

## Decisions

- Store Nova generations by target and damage owner. Retain the single target status until the final generation expires. Use generation identifiers to reject stale expiry and duplicate damage.
- Run party callbacks only when a living target's final generation expires naturally. Blackbird keeps an accumulator per generation and discards it when that generation does not end the target status. The final generation supplies the accumulator and existing bounded child lineage.
- Keep one Discord trigger per qualified application. When a new Scorch overlaps several live Novas, use the most recent Nova generation for pair tracking. Further Nova applications can each trigger with the live Scorch.
- Both the native CLI and Studio use this Rust behavior. The report schema and Worker transport need no new fields.

## Risks

The client exports do not identify the native source field. The model keys observable coexistence to the captured damage owner. Discord with overlapping Novas and Blackbird's accumulator selection use the stated model pending a direct measurement.
