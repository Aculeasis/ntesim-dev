# Proposal

## Why

The simulator currently copies Anima Blossom damage into a Hexed follow-up. The inspected Global PC 1.4 client rejects the reaction-damage tag on the base pistil before testing its element.

## What Changes

- Exclude damage marked as reaction damage from the Hexed follow-up. Eligible direct Anima and Incantation hits continue to produce follow-ups.
- Record the client evidence and update the existing regression scenario and model description.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `combat-execution` defines which incoming damage can trigger Hexed.
- `characters/linko` uses the shared eligibility rule when applying Linko's Hexed effects.

## Impact

The shared Rust combat engine changes for both the CLI and Studio. Follow-up hit counts and damage totals change for affected rotations.
