# Proposal

## Why

Character and character-element DPS pies occupy separate cards for the same distribution. Combining them frees space for comparing damage output against each character's field-time investment.

## What Changes

- Combine the two distributions in one card with an accessible selector defaulting to characters.
- Replace the element card with character damage per field second, following the shared Relative / Absolute basis.
- Explain the aggregate ratio and show zero-field-time actors as unavailable rather than infinite or zero.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `studio-application`: Selectable DPS distributions and a field-time-normalized character comparison.

## Impact

Studio result presentation and existing UI checks only. Reuse native actor damage and field-time aggregates; no Rust, native, WASM, Worker, transport or export-schema changes.
