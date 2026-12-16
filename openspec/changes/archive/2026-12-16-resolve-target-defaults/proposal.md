# Proposal

## Why

Authors repeat the standard defense for a target level and the capacity of a full Break gauge. Boss scenarios also need a predictable control assumption.

## What Changes

- Require either `def` or `lvl` and use the standard defense at the declared level when DEF is absent.
- Default the maximum Break gauge to the initial gauge.
- **BREAKING** Default control immunity to the boss flag. Authors can retain a controllable boss with `control_immune=false`.

## Capabilities

### Modified Capabilities

- `script-execution` resolves target declarations before simulation.

## Impact

The Rust script compiler serves native and browser runs. Update target evidence, English help and Studio examples. The resolved request format stays unchanged.
