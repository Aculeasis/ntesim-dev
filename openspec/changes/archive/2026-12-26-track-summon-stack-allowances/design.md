# Design

## Context

The [proposal](proposal.md) covers a collision between unrelated causes of Regression. An action number, incoming event number and party position can all be zero. None identifies a summon throughout a battle.

## Goals / Non-Goals

Implement the [combat scenarios](specs/combat-execution/spec.md) while preserving hit attribution, lamb type selection, AI deadlines and Exe's existing caps. Reaction behavior is outside the change.

## Decisions

- Give each new lamb a serial allocated by its Iroi. Keep the serial, kind and causal trigger together until removal. Exe already scopes its ledger to the attacking actor. A per-ally counter alone would collide across simultaneous lambs.
- Treat restoration as removal because it ends the AI's activity and the next transformation starts fresh cooldowns. Reapplying Regression to a live lamb keeps its serial. The represented ally retains its own combat history.
- Keep lifecycle decisions with each Rust owner. Hotori can reuse a command for a new cast, so a replay flag alone cannot determine whether a summon was refreshed. Native and WASM share these decisions. No transport, Worker or UI changes are needed.

## Risks / Trade-offs

The client defines a source limit but leaves its lifetime across temporary restoration uncertain. Record this inference with the mechanics evidence and isolate it in Iroi's lifecycle so a future observation can refine it.
