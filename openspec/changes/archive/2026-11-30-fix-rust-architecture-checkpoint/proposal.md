# Proposal

## Why

The shared hit calculation calls a character module directly. The existing architecture test detects that dependency when it runs, and ordinary Rust-only checkpoints currently omit the test.

## What Changes

- Route the existing Sakiri DoT bonus through the team effects boundary while preserving calculation order and values.
- Run the existing Rust architecture test for Rust source changes and count the full Python suite as coverage when it already runs that test.

## Capabilities

### New Capabilities

### Modified Capabilities

- `development-workflow` requires the Rust architecture check at its owning source boundary.

## Impact

The content team effects boundary and checkpoint selection change. Existing Sakiri and Scorch tests verify the preserved mechanics.
