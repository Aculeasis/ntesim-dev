## Why

Skia's simulator omits Cycle from reached packets and conflates the Skill's Gnaw strike with ordinary Fang Thrust. The mechanics reference also mixes incompatible resource tables and research notes.

## What Changes

- Bind verified packet resources and correct the damage and lifetime rules on the reached Skill and Gnaw path.
- Document the supported behavior and the remaining native dispatch gaps in one mechanics reference.

## Capabilities

### Modified Capabilities

- `characters/skia` covers Skill, Fang Thrust, Gnaw and associated resources.

## Impact

Shared Rust packet data and Skia combat logic used by native and WASM, focused regression coverage, and the Skia mechanics reference.
