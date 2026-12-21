# Design

## Context

The attack section following a paid Critical Dodge has its own BP_JumpSection. The Dodge marker that selects the counter does not describe the attack after it. Several owners already bind their counter transitions.

## Goals / Non-Goals

Keep input admission, Normal-stage queries and actual packets consistent for existing grounded attacks. Preserve separate held, airborne, swap and Skill routes. No new counter actions or syntax are introduced.

## Decisions

Use the active owner's montage clock and the destination section from the attack notify. Project opening and exclusive end with reached hit pauses. Reading an unconditional stored stage until the ordinary combo timeout would leak the shortcut past its window. Read the outgoing selection before cancelling the old action and reuse the owner's ordinary stage machinery for hits and resources.

Rust owns these rules for native and WASM execution. Worker and Studio require no additional data.

## Risks / Trade-offs

The frame-to-input mapping is a modeling choice. Use the existing 60 Hz frame convention with the explicit trigger delay and document the uncertainty. Check exact boundaries and delayed commands as well as automatically timed sequences.
