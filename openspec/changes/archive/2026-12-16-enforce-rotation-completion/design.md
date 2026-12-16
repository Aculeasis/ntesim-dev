# Design

## Context

The source executor reaches the end of live control flow before the scheduler drains pending events. The same executor serves detailed and compact runs.

## Goals / Non-Goals

Keep the existing combat clocks, scheduled native requests and victory policy. Do not retry rejected inputs or infer intent from a skipped branch.

## Decisions

- Check for early exhaustion when control flow returns no further input. Checking the last timestamp after draining would hide unintentional idle time and permit later events to change eligibility.
- Use the existing source halt and replay path. Report the relative duration deficit separately from absolute combat time.
- Format admission facts in Rust so native reports, WASM and Worker failures agree. Keep the structured rejection intact and retain specific owner explanations.

## Risks / Trade-offs

- Finite samples can depend on delayed damage. Express the intended observation window using explicit waits, or select victory stopping for a rotation endpoint.
- A pause can advance absolute time independently of the duration. Exercise both clocks and exact stopping boundaries.
