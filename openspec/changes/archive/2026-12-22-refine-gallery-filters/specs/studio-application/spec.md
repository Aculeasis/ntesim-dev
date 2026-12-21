## MODIFIED Requirements

### Requirement: Character and weapon gallery filters

Studio SHALL offer Filters immediately before Close in the Characters and Weapons search dialogs. Both SHALL filter the [catalog](../../../../../../web/src/generated/catalog.json) by grade and compatible Arc type with its icon. Characters SHALL also filter by element and primary role. Results SHALL match the query and at least one selected value in each active group. Studio SHALL gray out and disable incompatible choices using only the other filter groups, ignoring search text.

#### Scenario: Find a character
- **WHEN** a player selects A, Anima, Damage and Liquid
- **THEN** the gallery offers Mint and preserves her copyable character snippet

#### Scenario: Narrow weapon search
- **WHEN** a player selects S and A with Liquid in Weapons
- **THEN** only matching Liquid Arcs of either grade appear and character-only filters are absent
- **AND** clearing the filters preserves the search text and restores all its matches

#### Scenario: Check compatibility while searching
- **WHEN** a player selects A and Anima and searches for a missing name
- **THEN** Liquid and Damage remain selectable while Gas and Buff are gray and disabled
- **AND** clearing the query leaves availability unchanged
