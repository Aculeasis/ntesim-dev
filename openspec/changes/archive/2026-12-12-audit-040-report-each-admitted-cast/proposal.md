# Proposal

## Why

A switch can admit two abilities for the same actor. Grouping by command alone changes QTE and Other means and loses the QTE marker in playback.

## What Changes

- Use each invocation’s own metadata in full observations, compact trials and replay.
- Keep control counts separate and align the player input types with the existing Jump receipt.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `studio-application` will require one correct category per admitted cast across Counts and playback.

## Impact

Rust observations and Studio playback change for shared commands. Settled damage and the transport format stay intact. No prerequisite change.
