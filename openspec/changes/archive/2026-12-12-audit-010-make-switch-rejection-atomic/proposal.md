# Proposal

## Why

An Iroi switch can revive a regressed ally before an invalid entry parry rejects the switch. Sheep Support can also trigger a parry without an entry.

## What Changes

- Validate the actual switch outcome before publishing revival, resource changes or a parry.
- Keep settled history and valid revival, support and charged entry behavior.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `execution-safety` will require atomic switch rejection even when admission depends on a prospective revival.

## Impact

Rust admission, detailed failure reports and compact trials change for two invalid switches. The report schema stays intact. No prerequisite change.
