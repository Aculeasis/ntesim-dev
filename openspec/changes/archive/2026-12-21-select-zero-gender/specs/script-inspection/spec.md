## ADDED Requirements

### Requirement: Preserve Zero gender in source edits
The [script API](../../../../../specs/script-inspection/reference.md) SHALL distinguish omission from either explicit Zero gender during inspection and atomic build editing.

#### Scenario: Edit another investment
- **WHEN** a player changes a talent while keeping Zero's gender unchanged
- **THEN** inspection of the rewritten source retains the original gender field or its absence

#### Scenario: Switch avatar
- **WHEN** an edit selects female for a default Zero
- **THEN** the returned source declares female and inspection reports it on the same party slot
