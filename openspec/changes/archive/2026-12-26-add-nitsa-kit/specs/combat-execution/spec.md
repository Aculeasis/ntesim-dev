## ADDED Requirements

### Requirement: Nitsa's replacement inputs and converted stacks

Nitsa SHALL spend 100 Scattered Thoughts to replace Sow Fear with Hyperempathy and earn up to three Condensed Emotion through Dread Manifest. Checkmate and Fractured Psyche SHALL spend the same store. Unraveled Alter Ego SHALL use the live Reforged Self and Renewed Resolve counts at cast for their respective Psyche and Mental enhancements and consume them at completion.

#### Scenario: Convert on field
- **GIVEN** Nitsa has 100 Scattered Thoughts and no Ultimate enhancements
- **WHEN** she uses Skill to enter Hyperempathy, completes three Dread Manifest attacks and holds Normal
- **THEN** Checkmate benefits from all three buff thresholds during its own attacks
- **AND** she finishes with three Renewed Resolve and no Condensed Emotion or Reforged Self

#### Scenario: Convert after departure
- **GIVEN** Nitsa leaves with two Condensed Emotion
- **WHEN** an ally casts a qualifying multi-hit Redirect Skill and later uses a Normal
- **THEN** Fractured Psyche consumes one stack for the cast, grants one Reforged Self and leaves one Condensed Emotion available on return
- **AND** the unused Dread Manifest sequence cannot resume without rebuilding Scattered Thoughts

### Requirement: Nitsa's Psyche reactions

With her first breakthrough passive unlocked, Nitsa SHALL reward a Support-triggered Psyche cycle once per 18 seconds and participate in Nova settlement independently of the Support cooldown. Only the largest eligible capped settlement SHALL occur and its reapplication SHALL NOT chain.

#### Scenario: Ally triggers a Psyche cycle
- **GIVEN** Nitsa is off field with her passive ready
- **WHEN** an ally triggers a Psyche cycle by Support and a second qualifying Support connects ten seconds later
- **THEN** only the first grants Nitsa and the active ally the Psyche and Mental bonuses and two Mental Skill hits each

#### Scenario: Competing Nova enhancements
- **GIVEN** a Nova ends with 10000 eligible damage and both Nitsa and Blackbird eligible below their caps
- **WHEN** the two enhancements compete
- **THEN** only Blackbird’s 20% settlement deals 2000 additional Mental damage
- **AND** the renewed Nova cannot produce a further reapplication

#### Scenario: Nitsa settles Nova alone
- **GIVEN** Nitsa has unlocked her first passive and no other Nova enhancement is present
- **WHEN** Nova ends with 10000 eligible damage below her cap
- **THEN** Nitsa deals 1200 additional Mental damage once, unaffected by further damage modifiers
