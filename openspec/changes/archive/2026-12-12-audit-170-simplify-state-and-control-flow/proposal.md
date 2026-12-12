# Proposal

## Why

Large files and functions combine unrelated responsibilities while some state transitions are scattered across whole directories. Changing one path requires reconstructing what happens to other workflows on success, failure and interruption.

## What Changes

- Review files, functions and directories in every maintained subsystem. Break up mixed responsibilities, simplify nested decisions and bring fragmented logic back together around the operation it serves.
- Give each transition and lifetime an explicit owner in the engine, orchestration, workers and Studio.
- Simplify branching and split mixed responsibilities around preparation, commitment, delivery and finalization. Retire competing writers of the same state.
- Trace all supported paths and verify the resulting transitions under success, interruption and failure.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. This refactor preserves the accepted requirements.

## Impact

All maintained application, engine, test and tooling code. Keep existing clocks, ordering, failure and cancellation semantics. No prerequisite.
