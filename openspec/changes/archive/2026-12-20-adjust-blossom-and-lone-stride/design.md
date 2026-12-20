## Context

The client grants ATK on effect begin and calls the damage cue on removal. Recorded copied shots begin later and repeat slightly more slowly than the previous uniform half-second interval. The same generation shows different damage as a party bonus expires.

## Goals / Non-Goals

Preserve Charge eligibility, cooldowns, captured source, active clocks and projectile travel. Keep movement, missed shots and encounter-specific clock corrections outside stationary combat.

## Decisions

Use a World timer for the half-second Shinku effect. Deliver the hit using the existing packet and resource rules. Give Iroi a measured first launch and repeat interval. Derive copy cleanup from the final scheduled launch on the existing lifetime clock. Read the general live DEF Ignore modifier once per impact and apply the shared cap. The Rust content layer serves both native and WASM execution. Worker, UI and transport are unchanged.

## Risks / Trade-offs

The cadence approximates observed shots and can move skill availability across an input boundary. Preserve rejected attempts when comparing rotations. The displayed room clock and visible damage labels do not establish exact collision times.
