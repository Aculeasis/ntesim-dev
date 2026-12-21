# Design

## Context

The native flattener already aligns and verifies concrete steps with source locations.

## Goals / Non-Goals

Reuse these steps for terminal review. Keep simulation, ordinary trials, WASM and Studio unchanged.

## Decisions

- Group verified inputs into visits at switch presses. Retain the source offset for automatic boundaries and allow an explicit actor for scripts with several switch sites.
- Compress consecutive identical inputs and bounded repeating button groups within a visit. Keep state changes and timing visible. Leave automatic effects to the engine.
- Print compact text only on request. An optional output path retains ordinary verified source and overwrite protection.

## Risks / Trade-offs

A recurring switch may be a short support pass. Show the chosen boundary, support manual selection and avoid inferring missing actions in the last round.
