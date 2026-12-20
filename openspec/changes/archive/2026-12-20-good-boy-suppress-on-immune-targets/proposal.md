# Proposal

## Why

Measured damage after Sakiri's first Ultimate hit on a control-immune boss agrees with the higher Good Boy team ATK bonus. The current model misses this bonus.

## What Changes

Allow Sakiri's attempted Suppress to upgrade Good Boy after the hit even when immunity prevents control. Preserve the absence of a control status and Impish Trick on that target.

## Capabilities

### Modified Capabilities

- `combat-execution` separates this weapon trigger from a successful control application.

## Impact

Shared Rust combat results change in the CLI and Studio. Script syntax and report formats stay unchanged.
