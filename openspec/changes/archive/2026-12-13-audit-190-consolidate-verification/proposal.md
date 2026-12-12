# Proposal

## Why

Repeated setup, brittle source checks and agreement between two consumers of the same implementation can make coverage expensive while hiding regressions.

## What Changes

- Organize checks around the failure each detects across the entire repository. Keep independent calculations and distinct integration risks.
- Consolidate repeated suites, fixtures and runners, replace brittle implementation assertions and restore missing independent checks in existing owners.
- Verify that routine edits reach the checks that protect them and that contributors can locate the right place to extend coverage.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. This refactor preserves the accepted requirements.

## Impact

Rust tests, research verification, CLI and WASM checks, Studio and browser suites, Python checks, checkpoint and developer guidance. Preserve supported commands, selection contracts and evidence. No prerequisite.
