# Design

## Context

The client gives Solid wearers separate additive modifiers for CRIT Rate, Mental and Psyche. Game Changer checks the damage effect's type and grants one timed CRIT DMG effect.

## Goals / Non-Goals

Support the Arc at every legal level and refinement in native and Studio runs. Character kits and damage formulas stay unchanged.

## Decisions

Use the typed weapon packs, existing gear projection and one Rust proc. Keep the script identity `fork_nitsa` independent of punctuation in the display name. Share the owner hit check between direct and reaction delivery. Apply the timed bonus in the proc phase to preserve causal order. Nova retains its fixed formula. Studio and Worker use the same compiled scenario as the CLI.

## Risks / Trade-offs

The damage callback does not establish all live ordering or reaction cases. Record assumptions on the mechanics card and exercise owner isolation, refresh and expiry in Rust. Reuse the Worker catalog parity test for transport.
