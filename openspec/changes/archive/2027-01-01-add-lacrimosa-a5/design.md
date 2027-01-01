# Design

## Context

The [proposal](proposal.md) covers a reached awakening whose damage and healing vary with crit rolls. The existing target ledger assumes every cap reduction clamps current HP.

## Goals / Non-Goals

Preserve packet DPS and Fadia's clamp while implementing the [combat scenarios](specs/combat-execution/spec.md). Keep the A3 halt and the existing stationary dummy inputs.

## Decisions

- Store exact reductions per source on each target so extraction, the one-HP floor and rollback share one balance. Use proportional current HP for Nightmare after direct damage. Give that operation a distinct receipt cause and validate it in Rust and Studio with integer arithmetic. Native and WASM share execution and the Worker passes through the same receipt.
- Use the owner's rounded Blood packets for both effects. Accumulate across targets, then round the base heal upward once per World window. Keep source and replay independent of field swaps.
- Run A5 trials independently because the heal and target cap can diverge across seeds.

## Risks / Trade-offs

The damage basis, rounding, reset, pause and exit rules are modeled. Record evidence and limits on the mechanics card. Keep temporary HP loss visible in the structural ledger without changing damage rankings.
