## Why

Studio and source scripts currently apply the same extra delay to character switches and other player inputs. Independent settings let users compare rotations under different switch and ordinary input timings.

## What Changes

- Add `options swap_delay` and a **Swap delay (ms)** field in Studio Settings, both defaulting to zero.
- Apply `swap_delay` to explicit and implicit switch presses after the first player input. Apply `input_delay` to other presses after the first player input. Local `delay()` still adds to the next press.
- **BREAKING** An existing script with a nonzero `input_delay` needs the same value in `swap_delay` to reproduce its previous switch timing.

## Capabilities

### New Capabilities

### Modified Capabilities

- `script-execution` covers independent scenario delays and their effect on resolved input timing.
- `studio-application` covers editing and sharing both delay options through the script.

## Impact

Rust source compilation and execution, native and WASM compiled options, Studio Settings and the DSL timing reference change together.
