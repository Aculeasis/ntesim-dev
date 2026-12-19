# Proposal

## Why

Debugging live rotations requires a runnable record of the decisions made by one seeded execution, not just an event log. A verified straight-line script gives humans and agents a reproducible starting point for diagnosis and simplification.

## What Changes

- Add CLI `flatten-script SOURCE OUTPUT [--seed SEED]` to emit a standalone `.nte` for one execution.
- Resolve configuration and reached action parameters to exact values; omit variables, branches and loops. Ordinary action counts remain permitted.
- Preserve player inputs, implicit switching, waits, delays, manual state writes, scenario assumptions and the settled endpoint without duplicating automatic combat effects.
- Re-execute the emitted script and verify exact combat behavior before creating the output file. Preserve recorded admission failures as failures; reject unrepresentable source failures explicitly.
- Keep recording and formatting out of ordinary execution and compact batch paths.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `script-execution`: verified native export of one concrete live rotation as executable DSL.

## Impact

Rust content source execution/export helpers, CLI parsing and file output, focused Rust and CLI tests, and native usage documentation. No new dependencies, WASM bindings, Worker or Studio UI changes.
