# Proposal

## Why

Ordinary rotations can spend extra time in recovery even when the next authored input could already start. Akane's tap Skill followed by a funded Ultimate currently takes 1,498,994 µs to reach Ultimate admission, although the simulator already has a 908,030 µs gate for that transition.

## What Changes

- **BREAKING** Make adjacent rotation inputs, including repeated Normals, use the earliest supported transition for the actual outgoing action and next input. Model ideal input deterministically with no player delay.
- **BREAKING** Retire the public `window=skill` value and migrate maintained scripts, consumers and documentation outside Team list. Keep the other explicit window values for intentional timing control. The preserved Chiz Charge Team list script will produce the migration diagnostic on execution.
- Review all 25 registered character kits sequentially. Bind evidenced transitions, explain model assumptions and document specific missing data in the owning mechanics references.
- Update the agent guide and authoring references so future kit changes follow the same timing and evidence rules.

## Capabilities

### New Capabilities

### Modified Capabilities

- `script-execution` gains automatic transition timing and a revised public window contract.

## Impact

The change affects Rust source execution, owner timing and cancellation, script validation, compiled inputs, replay timing and Studio consumers. Existing rotations may deal different damage or hit a cooldown or other admission check sooner. Team list rotation updates are deferred to the user. The existing combat execution rules for cinematic release, causal ordering and rejection continue to govern admission.
