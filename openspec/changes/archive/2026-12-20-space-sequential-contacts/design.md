# Design

## Context

The Rust queue already separates cast work by generation for native and WASM execution. Several owners enqueue an entire sequence at the primary impact time.

## Goals / Non-Goals

Preserve the caller's explicit research timing and existing hit counts, caps and follow-up gates. Leave Worker and UI transport, reaction cadence and unrelated owner rules unchanged.

## Decisions

Use owner montage events and bound trigger periods in integer microseconds. Uniform subdivision of recovery would tie damage to unrelated input windows. Keep the existing primary and schedule child packets on the same action clock so pauses, interruption and replay see the same work. Use the existing independent producer rules where an actor has already launched.

## Risks / Trade-offs

- Native playback rates and projectile travel may differ from the exported markers. Record fallback assumptions in the owner cards.
- A switch can redirect an ongoing Skill. Check both this path and actual cancellation so a general removal rule cannot erase continuing work.
