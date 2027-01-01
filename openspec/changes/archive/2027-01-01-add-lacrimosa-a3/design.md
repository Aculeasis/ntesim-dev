# Design

## Context

The [proposal](proposal.md) covers both forms. The existing per-target queue already tracks pending ticks and the stack count that damage and A5 read.

## Goals / Non-Goals

Implement the [combat scenarios](specs/combat-execution/spec.md) in Rust while preserving ordinary refresh and decay. Native and WASM share the same hit reports, so Worker and UI contracts stay unchanged.

## Decisions

Choose detonation on the connected finisher when applying its stack. Replace pending deliveries with immediate Blood hits for the refreshed duration. Summing the entire decay schedule would include repeated extensions after each stack expires. Combining damage into one hit would lose independent crits and per-hit effects.

## Risks / Trade-offs

The order of stack application and native tick count lack direct measurement. Record these assumptions on the mechanics card and cover both stances with numerical tests. Keep stacks available through the last hit so A5 observes it.
