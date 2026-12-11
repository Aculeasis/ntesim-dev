# Proposal

## Why

An edit to a maintained rotation currently selects a native build. A working CLI can build successfully with a syntax error in the edited script.

## What Changes

Validate added and edited gameplay scripts with the built native CLI. Validate the complete maintained gameplay script set on source compiler changes and full checkpoints. Keep synthetic rotation fixtures with their own language checks.

## Capabilities

### Modified Capabilities

- `development-workflow` gains checkpoint validation of maintained gameplay source.

## Impact

The change affects checkpoint selection, its tests and contributor documentation. It uses the existing Rust validator.
