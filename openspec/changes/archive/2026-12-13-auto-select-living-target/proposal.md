## Why

After the first dummy dies, live rotations still aim at it by default. This loses single-target hits and prevents eligible switches from triggering Support while other dummies remain alive.

## What Changes

- Choose the first living dummy in declaration order when a combat command omits its target.
- Use the same selection for Support readiness and retain each command's resolved aim for replay.
- Preserve explicit targets, locked hits and owner-specific area and autonomous rules.

## Capabilities

### New Capabilities

### Modified Capabilities

- `script-execution` adds automatic aim selection for live combat inputs.

## Impact

Rust admission and readiness serve CLI and Studio. The existing replay target map carries the result. Update the DSL reference and Rust tests.
