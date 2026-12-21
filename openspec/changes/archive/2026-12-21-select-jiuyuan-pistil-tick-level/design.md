# Design

## Context

Jiuyuan stores separate Seed, BudEnd and BudBoom packets when planting. Seed and Bud use the same periodic packet. The settled Pistil hit identifies its owner even after a swap.

## Goals / Non-Goals

Select the tick level once per new Pact. Keep the existing damage owner, clocks, A2 handling and effect metadata. The CLI and WASM share this Rust path. Worker and UI contracts stay unchanged.

## Decisions

Compare the settled hit's actor with Jiuyuan when processing the planting hit. Looking up the active character would lose ownership across switches. Resolve the first row of the existing Seed curve for an ally's hit. Hardcoding a final multiplier would bypass the distinction between ordinary and A2 ticks. Keep the Normal coordinate for both settlements.

## Risks / Trade-offs

The client's level lookup for another actor is unconfirmed. Document level 1 as a simulation assumption and cover the distinction with otherwise identical builds. This confines future revisions to the planting decision.
