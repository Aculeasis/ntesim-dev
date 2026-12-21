## ADDED Requirements

### Requirement: Zero avatar selection
The [character declaration](../../../../../../docs/NTE_DSL.md) SHALL accept one optional `gender=male` or `gender=female` for Zero only. Both variants SHALL use the same party identity, commands, progression and passives. Each run SHALL retain the selected [Zero action profile](../../../../../../docs/mechanics/characters/zero/action-damage.md) through swaps and replay.

#### Scenario: Omitted gender
- **WHEN** Zero runs a rotation without a gender field
- **THEN** the male packets, resources and input timing match explicit male selection

#### Scenario: Female chain and support
- **WHEN** female Zero performs an uninterrupted grounded five-stage chain followed by a fresh Normal and later enters via QTE
- **THEN** ten contacts precede the fresh Normal contact, including both spawned hits from stage two
- **AND** follow-up gates and QTE damage, gauge and charge use the female profile

#### Scenario: Invalid selection
- **WHEN** a script repeats gender, supplies an unknown value, assigns it to another character or declares both avatars
- **THEN** compilation rejects the build
