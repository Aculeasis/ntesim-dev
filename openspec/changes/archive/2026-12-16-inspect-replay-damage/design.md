# Design

## Context

The first trial already carries a detailed report. Collecting sources there would add work even for one ordinary trial. Combat frames also omit hit-specific modifiers.

## Goals / Non-Goals

Explain the selected packet without changing combat, CLI output, replay exports or batch accounting. Keep the existing executed script viewer. Defer comparison between runs.

## Decisions

- Request one deterministic replay from the existing Worker on first expansion. Capture exact evaluator inputs with an optional recorder indexed by settled hit, including typed bonus categories. This avoids inferring damage from a later frame. Leave bypassed paths explicit.
- Return only inspection evidence and identities from WASM. Check the sample and hits before display and cache the result for that loaded execution. Keep the original cursor and report authoritative.
- Group events by owner, cast origin and ability. Preserve native order, distinguish unbound hits, and use the exact event prefix for seeking. Keep the compact strip inside event details so Rotation and the player retain their positions.

## Risks / Trade-offs

- Regeneration adds latency on first use. Show progress and handle a busy Worker or unavailable seed without interrupting playback controls or a simulation.
- Large casts can expand the log. Bound the hit strip and use responsive factor rows.
- Some modifiers combine several effects. Label their actual categories and avoid guessing individual sources.
