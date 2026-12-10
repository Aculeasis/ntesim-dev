## Why

Open-ended code and documentation reviews discover their implementation scope as they run. Requiring a tracked change upfront makes the agent either speculate about findings or stop before it can clean up confirmed problems.

## What Changes

- Allow requested audits, documentation consolidation and behavior-preserving maintenance to proceed directly across component boundaries.
- Apply the tracked workflow to distinct material changes discovered during maintenance, while allowing independent cleanup to continue.
- Allow direct edits to accepted specs and references to fix confirmed inaccuracies and align local corrections with the owning requirement.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `development-workflow` covers direct maintenance and the boundary with selected tracked work.

## Impact

Repository guidance and accepted workflow requirements change. Simulator, CLI and Studio behavior are outside the scope of this change.
