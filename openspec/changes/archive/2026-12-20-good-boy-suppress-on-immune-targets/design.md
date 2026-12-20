# Design

## Context

The hit pipeline currently routes successful control applications to equipment. Sakiri already limits her Suppress request to the first connected Ultimate packet per target.

## Goals / Non-Goals

Preserve the cast owner, order, original expiration and real control receipts. Keep the existing immunity model and all downstream DEF rules.

## Decisions

Carry the attempt from the control request to equipment on the same hit. Use the existing weapon window and refinement data. Only the weapon uses this signal. The CLI and WASM share the Rust path with no Worker, UI or transport change.

## Risks / Trade-offs

The measured case supports the bonus size and order. The game's internal trigger remains uncertain. Document the likely game bug and the scope of extrapolation in the weapon card.
