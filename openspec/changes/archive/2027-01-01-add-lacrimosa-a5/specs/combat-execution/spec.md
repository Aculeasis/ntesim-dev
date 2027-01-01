## ADDED Requirements

### Requirement: Source-owned structural HP reduction and Nightmare recovery
Combat SHALL settle [Lacrimosa's A5](../../../../../../docs/mechanics/characters/lacrimosa/nightmare-damage-and-duration.md) on her ordinary and enhanced Nightmare ticks. Structural HP changes SHALL remain separate from hit damage, healing and hit triggers in combat and replay. Removing one source SHALL preserve other reductions.

#### Scenario: A surviving target loses maximum HP
- **GIVEN** a target at 50000 of 100000 HP and a Nightmare tick dealing 1000 damage with A5 selected
- **WHEN** the tick settles
- **THEN** the target has 48020 of 98000 HP and the damage report counts 1000 damage
- **AND** restoring the cap on combat exit grants no current HP

#### Scenario: Shared healing window
- **GIVEN** Lacrimosa deals 1000 and 101 Nightmare damage across two targets in one three-second World window
- **WHEN** the window closes while she is off field
- **THEN** her base self-heal is 17 HP and the next window starts empty

#### Scenario: Independent MaxHP sources
- **WHEN** a Fadia extraction ends while a Nightmare reduction is active
- **THEN** only the extraction is reversed and the Nightmare reduction still limits the target
