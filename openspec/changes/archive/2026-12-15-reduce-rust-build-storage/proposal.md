# Proposal

## Why

Different Cargo package selections produce multiple copies of large development artifacts. Changes to profiles and dependencies leave old variants behind.

## What Changes

- Reduce debug information while retaining source locations and incremental compilation.
- Batch pending checkpoint tests and retain package-level reuse.
- Periodically retire obsolete workspace builds after configuration changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `development-workflow` covers grouped tests and automatic development artifact cleanup.

## Impact

Local Cargo profiles and checkpoint execution change. Simulator behavior, release builds and distribution formats stay unchanged.
