# Proposal

## Why

Repeated live trials dominate the running time of expensive Studio teams. Much of the interpreter and event work is identical across a group of independent seeds when only damage varies.

## What Changes

- Evaluate compatible compact trials together while keeping each seed's own RNG, HP and exact damage. Use ordinary execution whenever the common control flow cannot be guaranteed.
- Reduce redundant Worker work and measure CPU, memory and elapsed time on the same four cores.
- Delay construction of the hidden playback view until Replay or a timeline inspection needs it.
- Keep detailed samples, recovery, diagnostics, streaming order, cancellation and outputs equivalent.

## Capabilities

### New Capabilities

### Modified Capabilities

## Impact

Internal changes span Rust combat execution, research observations, the WASM adapter and Studio scheduling. The existing script, transport and replay requirements stay in force. No public format, gameplay rule or new dependency is required.
