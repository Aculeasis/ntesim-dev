# Proposal

## Why

The kit and weapon verification commands return success after running zero checks. A caller cannot distinguish that result from a passing suite by exit code.

## What Changes

- Distinguish discovery from execution for the existing verifier commands.
- Explain how to select the maintained Rust checks without launching unrelated work.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `development-workflow` will require a failed execution status for an empty verifier selection.

## Impact

The Python verifier dispatcher and its CLI tests change. Existing Rust owner checks remain authoritative. No prerequisite change.
