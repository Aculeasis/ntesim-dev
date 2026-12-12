# Proposal

## Why

A stopped Studio run delivered seeds 42 and 45 while 43 was outstanding. Resume correctly refused to reconstruct that sequence.

## What Changes

- Commit parallel results in requested seed order while keeping computation concurrent.
- Report the earliest failed seed and retain only completed predecessors, independent of delivery order.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `studio-application` will require a contiguous, reproducible prefix at every published update.

## Impact

Studio Worker scheduling, delivered samples, failure selection and resume change. Rust remains the verification authority. No prerequisite change.
