## ADDED Requirements

### Requirement: Separate shared and personal stat additions

Inspection SHALL include [party additions](../script-execution/spec.md#requirement-permanent-party-stat-additions) in every member's exact static stats and initial resources without adding them to editable personal totals. Character build editing SHALL preserve party declarations and their comments and expressions without copying them into personal additions.

#### Scenario: Inspect then edit personal stats
- **GIVEN** a party row grants `cr%=0.04` and one character personally declares `cr%=0.30`
- **WHEN** inspection returns that character and the player changes a personal investment
- **THEN** editable additions retain only the personal 0.30
- **AND** the party row remains unchanged and its 0.04 is applied exactly once after the edit

#### Scenario: Remove personal additions
- **WHEN** the player clears a character's last personal stat key while party additions exist
- **THEN** only that character's stat declarations are removed
- **AND** all party members retain the shared bonuses
