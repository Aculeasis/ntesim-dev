# Design

## Context

The compiler already applies declared sets and explicit additions once. The native authoring command can produce these inputs independently of combat.

## Goals / Non-Goals

Return a reproducible grid and exact totals for level-20 orange modules. Leave inventory, roll legality, DPS search, preset migration and the WASM and Studio paths outside this change.

## Decisions

Keep the consumed shapes, boards and specialization coefficients in typed Rust scoped to planning. Search complete tilings in descending priority of filler counts. Each set uses twelve cells, so only four partitions of the remaining eight cells exist. Try every valid placement at the first free cell and backtrack on conflicts. Include required modules in specialization. Use exact integer units and format decimal DSL values once.

## Risks / Trade-offs

Trial layouts show repeated shapes. Assume independent copies are available. Comparison recipes scale with the layout and report the resulting line count. Keep cartridge main and recipe choices explicit so the base calculation needs no assumed rolls.
