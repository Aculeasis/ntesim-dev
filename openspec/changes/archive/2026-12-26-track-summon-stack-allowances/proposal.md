# Proposal

## Why

Swapping the declaration order of Exe and Iroi changes Burst Overclock stacks and damage even when the same lamb attacks at the same times. The simulator needs a consistent rule for identifying the summon that earned each stack.

## What Changes

- Count eligible hits against the lifetime of each allied summon, including a lamb returning after Ivory Dream.
- Preserve the allowance on refresh and verify how replayed casts affect each summon.
- Document the client evidence and the remaining uncertainty about source identity.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `combat-execution` defines how summon refresh and replacement affect Burst Overclock.

## Impact

Rust combat content, its regression tests and mechanics documentation change. Scripts and report formats stay the same.
