# Blossom and Lone Stride timing

## Why

The simulation grants Shinku hit resources at the start of a timed effect. Iroi's copied shots finish early and Blossom ignores the owner's active DEF Ignore bonuses. These differences affect skill admission and damage.

## What Changes

- Separate Lone Stride's immediate ATK stack from its delayed hit and hit credit.
- Align Iroi's copy launches with observed timings while retaining independent expiry and fixed projectile travel.
- Read the preserved Blossom owner's live DEF Ignore on each impact.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `combat-execution` governs copied launches, impact mitigation and Charge follow-up timing.

## Impact

Shared Rust content affects CLI and WASM results for existing scripts. No script or transport changes.
