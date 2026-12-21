## Why

Rose Pact currently uses one Normal level for every packet. A lower periodic rate alongside a full natural settlement calls for a model that can select those levels separately.

## What Changes

- Model new Pacts from another actor's Pistil with level 1 periodic damage, including Jiuyuan's usual A2 modifier.
- Preserve Jiuyuan's own planting, existing Pacts, follow-ups and settlement levels.

## Capabilities

### Modified Capabilities

- `combat-execution` selects the periodic coefficient by the owner of the planting Pistil.

## Impact

Rust combat results can change for parties using Blossom and Jiuyuan. The same rule applies in the CLI and Studio. Script syntax and report fields stay unchanged.
