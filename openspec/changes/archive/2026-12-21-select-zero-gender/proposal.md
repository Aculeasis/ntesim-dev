# Proposal

## Why

Zero's two avatars have different Normal chains and QTE packets. Scripts currently reproduce only the male avatar, so female rotations can differ in damage, resources and input timing.

## What Changes

- Allow an optional `gender=male` or `gender=female` field on Zero. Omission keeps the current male behavior.
- Select the corresponding native contacts and timing throughout combat while keeping a single party identity.
- Preserve the selection through inspection, build editing and replay. Offer the choice in Studio for Zero only.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `runtime-content` governs the authored choice and combat behavior.
- `script-inspection` preserves explicit and omitted choices through edits.
- `studio-application` exposes the selection in the build dialog.

## Impact

Rust build and simulation types, data, CLI and WASM, Studio contracts and controls, DSL help and Zero mechanics evidence.
