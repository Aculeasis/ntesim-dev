# Trim simulation observations

## Why

Compact trials still prepare diagnostic records that their summaries discard. Studio processes and transfers redundant observations, and detailed reports repeat identifiers and final state that readers can resolve from the canonical data.

## What Changes

- Collect compact trial inputs, damage, energy, healing and shield observations at the granularity used by statistics. Reserve detailed trace, random draws and audit history for inspectable runs.
- Aggregate Studio results only for delivered updates and transport each sample once per chunk.
- **BREAKING** Use catalog links for per-hit identity and canonical final state for detailed report termination. Update native, WASM, replay, validation and export consumers together.
- Establish native throughput and peak resident memory before and after the complete change on the same single logical CPU.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `wasm-transport` defines the canonical detailed report and compact chunk observations shared by native and Studio.

## Impact

Rust execution, RNG, batch statistics, CLI and WASM reports, Worker messages, Studio playback and report import. Combat results, deterministic order, failure inspection and verified resume stay observable across both modes.
