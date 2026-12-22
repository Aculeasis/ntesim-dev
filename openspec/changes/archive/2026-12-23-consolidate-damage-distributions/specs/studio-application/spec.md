## ADDED Requirements

### Requirement: Selectable damage distributions

Results SHALL combine character and character-element DPS distributions in one card, initially showing characters. The selector SHALL preserve owner colors and use character elements rather than individual hit elements, following the [native summaries](../../../../../specs/combat-execution/reference.md#reports-failures-and-horizon).

#### Scenario: Select character elements
- **WHEN** the user selects character elements by keyboard or pointer
- **THEN** the same card groups actor DPS by their character elements
- **AND** the selection survives shared time-basis changes and delivered chunks without rerunning simulation

### Requirement: Character damage per field second

Results SHALL show a separate DPS by Field Time pie following the shared Relative / Absolute basis. Each actor's value SHALL divide mean total damage by mean field time in seconds, including off-field damage. Normalize shares by the sum of these rates, not team DPS, and do not imply per-trial rate uncertainty.

#### Scenario: Change field-time basis
- **GIVEN** an actor with mean damage 1,200, mean relative field time 3 seconds and mean absolute field time 4 seconds
- **WHEN** the user switches from Relative to Absolute
- **THEN** that actor's damage per field second changes from 400 to 300 without rerunning simulation or changing the distribution selection

#### Scenario: No field time
- **WHEN** an actor's mean field time is zero in the selected basis
- **THEN** show that actor's rate as unavailable without displaying infinity or a fabricated zero
- **AND** retain defined rates for other actors

#### Scenario: Paused relative run
- **WHEN** relative DPS is unavailable for the seed set
- **THEN** retain the existing unavailable-relative-rates behavior and allow defined Absolute results
