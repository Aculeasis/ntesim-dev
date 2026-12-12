# Proposal

## Why

Six eligible victory runs can yield a missing exact DPS mean while batch-script exits successfully. A paired run then attributes the missing operand to delta overflow.

## What Changes

- Separate seed eligibility from availability of each checked aggregate.
- Retain representable values and identify the first failed arithmetic stage across batch and comparison consumers.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `research-batches` will require incomplete status when a required live source batch mean cannot be represented.

## Impact

Native batch and paired research reports, CLI status and WASM comparisons expose the incomplete arithmetic result. No prerequisite change.
