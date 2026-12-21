# Design

## Context

The live runner currently stops on every admission failure. Studio conditionally removes progress on draft edits.

## Goals / Non-Goals

Preserve the strict default, exact timing and incomplete-run rules. Limit recovery to known live input blocks. Keep unsupported execution fatal.

## Decisions

- Store strictness in source so CLI, replayed trials and Studio share the policy. Retry via the event scheduler to preserve clock and RNG order. A skipped input cannot generate effects.
- Distinguish typed kit restrictions from internal failures. Classify shortages by the gauge visible to the player. Preserve fractional thresholds.
- Summarize counts and bounded line samples in Rust. Deliver the same summaries through WASM and Worker updates. Associate details with the executed source to avoid navigating a stale draft.

## Risks / Trade-offs

A skipped action can leave a loop without time progress. Retain execution safeguards. Retrying through a stance change must respect current admission. Avoid allocating per-event text in aggregate trials.
