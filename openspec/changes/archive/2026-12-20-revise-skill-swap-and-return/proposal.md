# Proposal

## Why

Ordinary Skills wait for unrelated Jump or recovery markers even when a switch is allowed. Continuing Redirect Skills lose cast progress during the incoming character's cinematic, while copied monster forms allow return as soon as the personal switch cooldown expires. These behaviors disagree with observed rotations.

## What Changes

- **BREAKING** Open ordinary Skill switches at commitment subject to explicit restrictions, held input and cinematic release. Keep switch delay independent.
- Advance finite continuing casts through cinematics and active Time Stop.
- **BREAKING** Reject early return to a continuing copied form at the actual press. Preserve the ordinary switch cooldown and allow return before full recovery.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `combat-execution` changes departure, progressing action exceptions and incoming admission for continuing Redirect Skills.

## Impact

Shared native and WASM combat behavior, timing documentation and mechanics tests change. Scripts can finish with different hit times or fail on a previously accepted early return.
