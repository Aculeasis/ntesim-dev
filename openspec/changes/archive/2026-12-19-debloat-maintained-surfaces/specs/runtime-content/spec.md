## MODIFIED Requirements

### Requirement: Released content identity

The data catalog, simulation, research tools and Studio SHALL agree on the released roster, canonical IDs, script names, compatible equipment, progression and supported actions. Localized display names, portraits and energy labels SHALL resolve to the same content as native execution.

#### Scenario: Enumerate teams
- **WHEN** Studio Team list and authored source resolve released party members
- **THEN** they use the same canonical registry without requiring an unordered composition inventory or published-variant CSV

#### Scenario: Inspect and execute a build
- **GIVEN** a character with a compatible weapon and a supported action
- **WHEN** Studio and native execution resolve the same script
- **THEN** both select the same actor, action and equipment coordinates
- **AND** the reported source of each energy grant resolves to its catalog label
