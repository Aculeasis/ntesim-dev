# Design

## Context

Zero has one catalog identity. The existing kit binds male native effects and timing. See [proposal](proposal.md).

## Goals / Non-Goals

Keep build identity and action selection independent. Exclude new actors, aliases, appearance assets and mid-fight switching.

## Decisions

Carry an optional typed gender in Rust and the Studio inspection and edit contracts. Resolve omission to male at execution so unrelated saves can keep it absent. The Worker transports the same script to WASM that native commands consume.

Select native packets and input gates from the fixed build. Keep shared rules in one kit to prevent progression drift. A coefficient override alone loses QTE resource splits and different contact counts.

## Risks / Trade-offs

Static montage markers leave live timing uncertain. Retain the established projection without extra hit pauses and document it. Model female N2 as a spawned pair whose second hit can cross a stage boundary. Test early cancellation separately from continuation after spawn.
