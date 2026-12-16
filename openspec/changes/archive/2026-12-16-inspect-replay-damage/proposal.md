# Proposal

## Why

Replay can show the result of a hit but cannot explain which multipliers applied. Players need to check each hit of a cast against the executed script without losing their place in the log.

## What Changes

- Add a collapsible Calculation section to the selected damage event with hit navigation, a cast total, exact engine factors formatted for display, and bonus details.
- Keep source navigation, copying and event selection together. Avoid overlays and automatic expansion during playback.
- Collect calculations on demand for the loaded sample, keeping ordinary runs, exports and compact batches lean.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `combat-execution` records the effective inputs used by the damage evaluator on request.
- `wasm-transport` returns the inspected seed's ordered evidence separately from trial reports.
- `studio-application` exposes inline damage inspection and exact hit selection in Replay.

## Impact

Rust source runs, WASM dispatch, Studio Worker and Replay UI. Existing combat mechanics, report schemas, CLI commands and trial outputs stay unchanged.
