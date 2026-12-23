## MODIFIED Requirements

### Requirement: Atomic invalid configuration

Inspection SHALL return a null party on syntax, binding or configuration failure rather than presenting a partial roster as valid.

#### Scenario: Invalid second party member
- **GIVEN** a script declares a valid first actor and an invalid second actor
- **WHEN** inspection validates the configuration
- **THEN** the party is null and a typed source diagnostic identifies the failure

#### Scenario: Missing QTE in a party declaration
- **GIVEN** one party member omits `talent` or ends its level list after Ultimate
- **WHEN** inspection validates the configuration
- **THEN** the party is null and the source diagnostic identifies the missing field or incomplete list at that character declaration

### Requirement: Atomic character build editing

Studio source editing SHALL validate a requested character build change without running the rotation, preserving unrelated declarations, comments and unchanged authored stat totals with their original expressions. When a purchase changes, Studio SHALL write the shortest applicable [talent form](../../../../../../docs/NTE_DSL.md). Invalid edits SHALL return diagnostics without a replacement script.

#### Scenario: Edit a character with optional gear
- **GIVEN** a script with multiple characters and an unbounded rotation
- **WHEN** a character's investments or equipment change
- **THEN** inspection reflects the selected character's exact new build and preserves other actors and the rotation

#### Scenario: Reject invalid investments
- **WHEN** new purchased levels violate progression or an equipment choice is invalid
- **THEN** the edit fails atomically with a diagnostic

#### Scenario: Edit summed additions
- **WHEN** a selected character's exact additive totals or set of keys changes
- **THEN** the script has one `add stats` declaration for that character containing all supplied totals including explicit zero
- **AND** clearing the last key removes that character's additions

#### Scenario: Change only Support Skill
- **GIVEN** a character with `talent=6`
- **WHEN** the player raises Support Skill to 7
- **THEN** the editor writes `talent=6,6,6,7`
- **AND** restoring Support Skill to 6 writes `talent=6`
