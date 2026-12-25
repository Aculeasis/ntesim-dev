## ADDED Requirements

### Requirement: Burst Overclock counts allied summons individually

[Exe's Burst Overclock](../../../../../../docs/mechanics/characters/exe/action-damage.md) SHALL grant one stack per eligible allied summon hit with positive HP loss, up to two per summon and four per battle. Refreshing a live summon SHALL preserve its spent allowance. Creating a new summon SHALL give it a fresh allowance even when its ability is replayed.

#### Scenario: An ally returns to Regression
- **GIVEN** Iroi and Exe start with Iroi active and her Gun lamb grants Exe two stacks
- **WHEN** Ivory Dream temporarily restores Exe and the returning lamb deals damage twice after Dream ends
- **THEN** Exe reaches four stacks under the model that restoration removes the original lamb
- **AND** reversing the declarations preserves stack times and damage for both actors

#### Scenario: Hootie stays on the field
- **GIVEN** Hootie has already contributed two stacks
- **WHEN** Haniel refreshes its duration and it deals more Ensemble damage
- **THEN** it grants no additional stacks

#### Scenario: Hotori replays a Skill after expiry
- **GIVEN** an expired Hootie supplied the only two stacks
- **WHEN** Hotori replays Haniel's Skill and the new Hootie lands two damaging Ensemble hits
- **THEN** Exe reaches four stacks
