## ADDED Requirements

### Requirement: Rose Pact periodic damage by planting source

When an original or copied Pistil owned by another character plants [Jiuyuan's Rose Pact](../../../../../../docs/mechanics/characters/jiuyuan/action-damage.md#rose-pact), the model SHALL use level 1 for its periodic coefficient with Jiuyuan's applicable modifiers. Jiuyuan's own plantings and all settlements SHALL use her effective Normal level. A live Seed or Bud SHALL retain its original periodic coefficient on reapplication.

#### Scenario: An ally owns the planting Pistil
- **GIVEN** Jiuyuan has Normal 9, A2 and her second Blossom passive
- **WHEN** another character's Pistil plants a Pact while Jiuyuan is active
- **THEN** its periodic coefficient is 30% of Jiuyuan's ATK and its natural settlement coefficient is 185.1%

#### Scenario: Jiuyuan owns the planting Pistil
- **GIVEN** Jiuyuan has Normal 9, A2 and her second Blossom passive
- **WHEN** her Pistil plants a Pact while she is off field
- **THEN** the periodic coefficient is 55.6% of her ATK

#### Scenario: A Skill hits an existing Pact
- **WHEN** Jiuyuan's Skill hits a target with a live Pact planted by an ally's Pistil
- **THEN** the Pact keeps its level 1 periodic coefficient and its original deadline
