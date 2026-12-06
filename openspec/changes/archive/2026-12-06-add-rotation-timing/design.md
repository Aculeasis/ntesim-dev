# Design

## Context

The live interpreter can advance to an owner-specific follow-up window or to ordinary completion. Studio uses Rust-backed inspection and option editing through WASM.

## Goals / Non-Goals

Use the existing modeled recovery boundary for the optional timing policy. Asset playback measurements and owner timing profiles are outside this change.

## Decisions

- Parse a typed scenario policy with an omitted normal default. Expose a nondefault selection through compiled inspection options so Studio can display and edit the source setting.
- Select the existing recovery continuation for automatic follow-ups in full recovery mode. The same causal loop settles queued events and cinematic release, and actual presses use the existing delay and admission paths. Explicit windows retain priority.
- Replay uses the resolved command and timing receipts, so the low-level scheduled request keeps its existing timing contract.

## Risks / Trade-offs

- Recovery can move a press outside its original combo or state window. Use normal owner admission at the resulting instant and retain the existing failure diagnostic.
- Applying other Settings changes must keep the normal value implicit. Rust option editing handles adding the nondefault value and removing a value on reset while preserving surrounding source.
