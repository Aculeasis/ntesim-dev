# Proposal

## Why

Adjacent buttons can cancel a last hit by a few milliseconds. Players also need a way to interrupt deliberately at an exact offset from a press, even inside Elyms' Skill pause.

## What Changes

- **BREAKING** Remove authored windows and rotation timing modes, including Studio's selector. Keep native eligibility checks and ordinary waits.
- Protect pending direct hits and cast effects when selecting ordinary offensive transitions. Keep early switches, Jump and Dodge behavior.
- Add an exact `after` parameter for deliberate presses, including immediate same-owner Ultimate cancellation.

## Capabilities

### New Capabilities

### Modified Capabilities

- `script-execution` controls automatic and exact press timing and export.
- `combat-execution` controls cancellation, admission and pause replacement.
- `studio-application` controls source settings.

## Impact

Rust script validation, runtime, CLI, replay, WASM and Studio contracts, presets, tests and English user guidance change together.
