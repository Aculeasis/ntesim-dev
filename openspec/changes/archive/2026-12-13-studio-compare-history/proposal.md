# Proposal

## Why

Studio's Results panel reruns scripts on a separate seed list. Comparing successive edits should reuse the actual completed trials and retain earlier versions without retaining every replay.

## What Changes

- Replace the Results comparison form with a Compare tab and baseline action.
- Retain bounded compressed local comparison history, with run selectors, automatic following and script differences.
- Match complete runs by engine, native scenario assumptions and seeds. Present paired deltas, character contributions and source changes.

## Capabilities

### New Capabilities

### Modified Capabilities

- `studio-application` gains persistent comparison of completed Studio runs.

## Impact

Rust research and WASM expose the comparison context. Studio uses the existing codec Worker, IndexedDB and report metrics. Exact native experiments and portable reports remain independent.
