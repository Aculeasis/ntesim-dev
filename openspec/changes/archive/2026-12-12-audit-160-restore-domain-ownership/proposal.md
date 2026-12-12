# Proposal

## Why

An owner change can require simultaneous edits to shared execution, central registration, the owner itself and a consumer. This encourages the next change to add another special case in a central file.

## What Changes

- Rebuild dependency boundaries around who owns each decision across all crates, Studio and tools. Move misplaced rules and their callers together.
- Give kit and equipment implementations local homes, leave composition explicit and narrow the state exposed to each participant.
- Prove ordinary extensions stay local and guard the repaired boundaries through existing tests and guidance.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. This refactor preserves the accepted requirements.

## Impact

Internal dependency direction, owner modules, adapters, composition and architecture checks. Preserve product and integration contracts. No prerequisite.
