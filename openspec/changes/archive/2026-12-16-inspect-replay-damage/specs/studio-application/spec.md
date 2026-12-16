## ADDED Requirements

### Requirement: Inline Replay calculation

The Combat event log SHALL offer a collapsed Calculation control for a selected hit alongside source navigation and copying. The inline section SHALL show verified [damage factors](../combat-execution/spec.md#requirement-inspect-effective-hit-factors), expandable bonus contributions, the rounded result and the sum of rounded hits in the selected cast.

#### Scenario: Select another hit of a cast
- **WHEN** a player selects a hit in the strip, including one sharing its timestamp with another
- **THEN** pause on its exact log entry, retain the expanded calculation and show the corresponding target, script and damage
- **AND** keep navigation within the active log filters and distinguish repeated casts and unrelated sources

#### Scenario: Move away from a hit
- **WHEN** playback advances or a non-damage event is selected
- **THEN** keep ordinary event inspection available without opening a calculation or displaying stale factors

#### Scenario: Unavailable or stale evidence
- **WHEN** the current seed cannot be verified or the selected hit uses a different calculation
- **THEN** retain the recorded hit result and make unavailable detail explicit
