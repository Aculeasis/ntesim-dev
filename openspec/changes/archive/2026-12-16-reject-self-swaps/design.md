# Design

## Context

The simulator admits live inputs and their replays through the same Rust switch handler. Standalone research schedules also use that handler and exercise recovery and pending hits across redundant switch commands.

## Goals / Non-Goals

Preserve normal input delays, stop boundaries, and source occurrence identity. Keep independently timed research schedules and real field changes unchanged.

## Decisions

Identify script admission by source timing together with input ordering after settled events. Scheduled research commands can use source timing alone. Reject the active target in the existing same-character branch, preserving specific entry parry failures. An earlier script check could reject an input that never reaches admission. The existing rejected action and timed diagnostic reach native and WASM callers through the same report. Worker and Studio need no new fields.

## Risks / Trade-offs

Scripts that unconditionally select a character can fail. Check the shipped rotations and document the on-field guard. A loop that needs time to advance must still perform an action or wait.
