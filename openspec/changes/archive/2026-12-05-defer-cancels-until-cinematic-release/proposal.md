# Proposal

## Why

An authored input can currently cancel an animation before its cinematic pause releases and resume combat time early.

## What Changes

- Gate player inputs on both their native cancel or recovery deadline and the active finite cinematic release.
- Schedule a directly following source input at its eligible cancel deadline when the producer has a finite cinematic. Recheck admission when the input executes.

## Capabilities

### Modified Capabilities

- `combat-execution` protects finite cinematic pauses from player input and schedules source cancellation at the combined deadline.
- `characters/akane` specifies the combined release and jump timing for Sonic Boom Stage 2.

## Impact

The shared Rust engine and live source runner enforce the same timing in native CLI and Studio.
