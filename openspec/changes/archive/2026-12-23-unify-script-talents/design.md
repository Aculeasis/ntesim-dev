# Design

## Context

Native commands and the Studio Worker share Rust configuration and source editing through the CLI and WASM.

## Goals / Non-Goals

Keep validation and source locations consistent across both forms. Combat progression and the scenario and inspection wire formats remain unchanged.

## Decisions

Keep a shared expression as one syntax node so symbol lookup and evaluation visit it once. Validate its result against each ability. Replace the entire talent value on investment changes so the editor can expand and collapse it without touching adjacent fields.

## Risks / Trade-offs

Saved scripts outside the repository can fail validation. Migrate all distributed sources together and check invalid arities, diagnostics and edit round trips.
