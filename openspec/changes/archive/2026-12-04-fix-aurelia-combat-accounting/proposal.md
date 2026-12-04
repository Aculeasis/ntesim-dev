# Proposal

## Why

Aurelia's native Cycle rows are absent from combat accounting. Public Skill and Burst timing also uses generic values that can change damage and energy results.

## What Changes

- Bind native packet resources to the existing owner and AoE ledgers.
- Use Aurelia's client markers for public Normal, Skill and Burst actions.
- Expose the authored plunge and ordinary Critical Riposte through public inputs.
- Reconcile the mechanics reference with implemented behavior and source limits.

## Capabilities

### Modified Capabilities

- `runtime-content` gains requirements for Aurelia's combat packets and public timing.

## Impact

Rust content, native packet data and the Aurelia mechanics reference.
