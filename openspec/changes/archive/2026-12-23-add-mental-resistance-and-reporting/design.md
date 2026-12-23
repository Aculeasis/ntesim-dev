# Design

## Context

The results card groups whole actor rates. A first-trial replay cannot describe a distribution across all seeds.

## Goals / Non-Goals

Preserve attribution, time bases and reaction-specific rules. Mental remains separate from the six character elements.

## Decisions

- Extend the existing resistance map with MENTAL and resolve direct and standard Nova resistance from the same target value. Fixed additional damage already settled by an owner keeps its rules.
- Classify by packet kind in both detailed and grouped Rust trials. Carry per-owner Mental rates through the native aggregate to WASM and Worker consumers. This avoids inferring damage from action names or averaging durations.
- Keep the six resistances in two rows on desktop with Mental beside them. Stack the Mental entry on narrow cards.

## Risks / Trade-offs

Validate saved summaries and compare grouped and detailed totals. Explicit zero must survive transport. Reuse the current unavailable-rate policy.
