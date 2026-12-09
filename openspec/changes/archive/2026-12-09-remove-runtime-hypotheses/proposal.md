## Why

Hypothesis descriptions document modeling choices. The simulator also validates and collects them during execution, adding work to action and hit processing and coupling combat to report metadata.

## What Changes

- Use one executable model for each supported mechanic. Keep its rationale and uncertainties in the owning mechanics reference.
- **BREAKING** Remove the runtime hypothesis catalog, declarations, acceptance gates, and report fields. Update native, WASM, Studio, and research consumers to the current contract together.
- Keep exact combat behavior and explicit failures for reached unsupported dependencies.
- Measure native release timing and peak process memory before and after on the same logical CPU and workload.

## Capabilities

### Modified Capabilities

- `combat-execution` adopts the current execution and report contract without hypothesis declarations.

## Impact

Rust execution, build compilation, research and public contracts, CLI and WASM, Studio report validation, maintained fixtures, and mechanics references.
