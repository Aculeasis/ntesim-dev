## Why

The simulator creates switch reactions before Support connects. Blossom also deals damage and grants Charge at launch. A fixed flight interval approximates the visible delay while keeping targets stationary.

## What Changes

- Trigger all six switch reactions and their observers on Support contact.
- Resolve original and copied pistils 0.5 seconds after launch.
- Preserve launched shots through bud cleanup. Evaluate hit effects at arrival.

## Capabilities

### New Capabilities

### Modified Capabilities

- `combat-execution` — require Support contact and separate Blossom launches from impacts.

## Impact

Shared Rust simulation, reaction tests and mechanics documentation. No script or transport changes.
