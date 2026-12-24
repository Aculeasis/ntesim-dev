# Design

## Context

The hit calculator already keeps uncapped chance. Compact trials may share combat events.

## Goals / Non-Goals

Preserve combat outcomes and replay. Omit time metrics and build advice.

## Decisions

Carry relaxed admission through the replay request. Count at settlement because hit bonuses can vary within one action. Pool counts, excess sums and extrema across samples and compact trials. Guaranteed damage is common to grouped trials. Use the existing actor damage totals for the denominator. Keep notifications distinct from blocked inputs in Rust and combine them for display.

## Risks / Trade-offs

Compact observations must carry denominators even on trials without excess. Update WASM framing and Worker consumers together and test pooled results.
