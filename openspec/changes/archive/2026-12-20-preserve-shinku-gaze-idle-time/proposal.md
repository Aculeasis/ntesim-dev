# Proposal

## Why

Recordings show A0 Shinku sometimes gaining a stack within a second of returning to the field. Restarting the full Menacing Gaze delay on every entry excludes those outcomes.

## What Changes

- Count idle World time across switches, including a start off field.
- Clear stacks and skip off-field grants without A3. Preserve A3 growth.
- Document the timing assumption and possible game bug.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `combat-execution` will preserve Shinku's idle interval and periodic phase across switches.

## Impact

Rust combat execution for native and WASM simulations, focused mechanics tests and Shinku's mechanics card. Existing scripts can see different stack counts and follow-up damage after switching.
