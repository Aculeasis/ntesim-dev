## Why

Zankou's held attack commits too early to reproduce ordinary entry and prevents an observed enhanced entry before the heavy strike. Both failures affect exact combat replays.

## What Changes

- Separate Reality Normal1 hold commitment from the Normal2 combo window.
- Allow enhanced E after the light held contacts. Preserve automatic contact protection and the ordinary opener's own input lock.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `combat-execution` covers the variant and retained hits when E interrupts a held opener or branch.

## Impact

Zankou's Rust timing profile, shared CLI and WASM execution, mechanics guidance and source replay tests. Script syntax and transport stay unchanged.
