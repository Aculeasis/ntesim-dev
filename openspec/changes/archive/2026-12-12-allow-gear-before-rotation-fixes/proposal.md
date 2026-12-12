# Proposal

## Why

Players may want to replace a weapon before rewriting an arc command. Filtering by rotation forces them to edit in the opposite order.

## What Changes

- Offer all weapons in the character's group and allow removal regardless of action inputs.
- Apply valid build edits and let normal rotation diagnostics block execution until repaired.

## Capabilities

### Modified Capabilities

- `script-inspection` supplies weapon ranks independently of action requirements.
- `studio-application` keeps the inspected build editable when rotation validation fails.

## Impact

Remove `requires_arc` from the WASM weapon choices response and update Studio and integration checks together. Runtime action validation remains unchanged.
