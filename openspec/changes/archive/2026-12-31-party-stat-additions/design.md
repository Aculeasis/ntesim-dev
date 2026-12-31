# Design

## Context

See [proposal](proposal.md) for scope and the [execution](specs/script-execution/spec.md) and [inspection](specs/script-inspection/spec.md) deltas for observable scenarios. Configuration currently collects per-character exact totals before a shared Rust projector derives static stats. Inspection exposes those personal totals to build editing. Puka is already independent.

## Goals / Non-Goals

Preserve one projection for CLI, WASM and Worker execution. Do not introduce combat events or a UI form/breakdown for permanent configuration.

## Decisions

- Add a distinct party-stats AST declaration instead of treating `party` as a pseudo-character. Collect and evaluate its rows in source order, then pass their completed exact totals to each final actor projection. Reuse personal stat validation and accumulation.
- Keep personal request additions unchanged. The projector combines native attribute contributions before derived stats, passives and initial HP are resolved. Add party provenance to the existing machine-readable decomposition and its TypeScript union, without rendering it.
- Project personal and party combat modifiers independently. Sum damage bonuses; for penetration, resolve each layer's sparse channel override before summing. Merging raw keys would let a zero or channel override in one layer erase the other's common contribution.
- Preserve party source rows in flattening with exact evaluated expressions. Existing build editing already targets only personal declarations; verify this with shared rows and comments present.
- Add English DSL guidance, an editor snippet and `party` highlighting. No localization refresh is requested. Existing source transport is unchanged; use a focused native/WASM inspection and editing parity check rather than duplicating numerical tests in JavaScript.

## Risks / Trade-offs

- Shared critical rate can make multiple builds invalid → preserve existing strict/relaxed policy and attach diagnostics to a contributing shared expression when appropriate.
- Accidentally absorbing party additions into personal totals would double count on edit → keep maps separate and test no-op, changed and cleared personal builds.
- Incorrect modifier inheritance could silently change damage → cover asymmetric zero overrides and repeated additions in Rust.
- A new provenance source extends inspection data → update the TypeScript contract with Rust; no compatibility shim or new UI is needed.
