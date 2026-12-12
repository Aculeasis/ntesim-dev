## ADDED Requirements

### Requirement: Atomic character build editing

Studio source editing SHALL validate a requested character build change without running the rotation, preserving unrelated declarations, comments and authored stats. Invalid edits SHALL return diagnostics without a replacement script.

#### Scenario: Edit a character with optional gear
- **GIVEN** a script with multiple characters and an unbounded rotation
- **WHEN** a character's investments or equipment change
- **THEN** inspection reflects the selected character's exact new build and preserves other actors and the rotation

#### Scenario: Reject invalid investments
- **WHEN** new purchased levels violate progression or an equipment choice is invalid
- **THEN** the edit fails atomically with a diagnostic
