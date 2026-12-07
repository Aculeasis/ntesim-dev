# Proposal

## Why

Character changes reach into shared validation, field transitions, scheduling and other kits. A recent Exe change required edits to the hold exclusion lists for both Baicang and Blackbird, even though Exe already validates his own held attacks.

The same ownership problem appears in player inputs, vitals settlement, and static build projection. Studio also builds the same trial result in both Worker runners, so a report field change reaches each runner independently.

## What Changes

- Resolve each hold to its command owner and ask that kit to validate it. Include authored entry holds, stock reservations, and canonical packet binding.
- Route field entry and exit through the existing registry and keep each kit's transitions next to its state.
- Expose active DoT effect counts and eligible spread donors through their owners. Preserve Zankou's spread policy and Sakiri's effect-count bonus.
- Share owner follow-up gate decisions between source lookahead and ordinary action admission.
- Route typed callback scheduling through the runtime context and assign clock policy alongside the character timers and callbacks it governs.
- Keep player input availability and kit-specific state transitions behind the existing character boundary.
- Move Adler's shield-break overflow policy to Adler and route equipment healing notifications through gear dispatch.
- Use owner-provided static HP contributions in native builds and Studio projections. Cover Edgar A5, Eternal Waltz and Koinobori.
- Share trial-result assembly between sequential and parallel Studio runners.
- Verify equivalent action admission, causal reports, resource totals and replay through the existing Rust and native/WASM checks.

## Capabilities

### New Capabilities

### Modified Capabilities

This refactor preserves the accepted requirements in `runtime-content`, `combat-execution`, `script-execution`, `script-inspection`, `studio-application`, `wasm-transport`, `characters/exe`, `characters/lacrimosa`, and `characters/zankou`. The change metadata records `skip_specs: true`.

## Impact

The implementation touches internal Rust boundaries in `ntesim-content` and the TypeScript Worker orchestration in Studio. The CLI and Studio use the same engine. Native replay, build projection parity, and Worker streaming, replay and aggregation checks cover the affected paths. The current DSL, request and report shapes remain the acceptance baseline.
