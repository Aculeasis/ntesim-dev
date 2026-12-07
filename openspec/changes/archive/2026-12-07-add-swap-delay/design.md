## Context

The live source runner reaches a timing boundary before admitting a player press. A command for an inactive actor can reach two boundaries, one for the implicit switch and another for the requested action. The existing delay helper advances the combat clock and settles intervening events at either boundary.

## Goals

Keep the delay policy in the shared Rust source runner so native execution, WASM and Worker samples use the same timing and replay data. Preserve exact duration parsing and the ordinary source edit in Studio Settings.

## Decisions

- Pick the scenario delay at each press boundary. The first boundary uses the swap setting for an explicit `swap` or an implicit switch. An incoming ability after an implicit switch uses the ordinary setting at its own boundary. A single first-press flag covers the whole rotation. The existing helper consumes any local delay and records the resulting interval in the same delay category used by replay.
- Compile both durations to exact microseconds. The static source compiler rejects nonzero `swap_delay` with the same live-execution requirement as `input_delay`. The native and WASM compiled options expose both durations, and Studio reads and writes both via the shared option editing API. Saved Team List calculations retain the option data from the engine that produced them.
- Treat both fields as scenario controls. The possible effect of server latency on NTE swaps remains a gameplay hypothesis. The simulator uses the configured duration after the resolved switch gate and cinematic release.

## Risks / Trade-offs

An existing nonzero `input_delay` changes the timing of its switches. Set `swap_delay` to the same value to reproduce the previous timing. Use different nonzero values in timing and transport checks to expose double charging or routing a press to the wrong field.
