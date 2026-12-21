# Design

## Context

The native flattener and the Studio generator share the Rust simulation. Previously saved results can reference an earlier engine.

## Goals / Non-Goals

Improve playable DPS while keeping rosters, investment, encounter settings, prescribed swap delay and historical controls intact. No DSL restrictions, timing changes or difficulty tiers.

## Decisions

- Retain the original sources and measure them on the current engine. Inspect verified compact traces on multiple seeds and compare alternative openers, support passes and carry windows.
- Prefer repeated swap sequences and visible cues. Check longer horizons and delayed inputs to expose drift or fragile transitions. Retain the named reactions and useful support visits.
- Use matching seeds for the final comparison and regenerate the public ranking through the existing WASM workflow.
- Check Nanally's field presence when Authority would start. Her Skill can finish during Hotori's cinematic after a switch. Playback deals the recorded hits without pressing Nanally's Skill button, changing her cooldown or activating a field-only effect. Use the existing playback identity in Rust and repeat comparisons on the corrected engine.

## Risks / Trade-offs

A short sequence can score well by losing later support visits. Inspect late actions and use actual reaction and resource receipts. Update preset-dependent assertions when action counts change while preserving the behaviors they exercise.
