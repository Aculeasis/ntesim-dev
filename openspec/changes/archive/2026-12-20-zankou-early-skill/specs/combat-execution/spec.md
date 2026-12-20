## MODIFIED Requirements

### Requirement: Contact and continuation timing for earned actions

A qualifying original Support hit on the locked target SHALL use [Diabolos](../../../../../../docs/mechanics/sets/diabolos/passive.md) participation damage for that contact. An independent Black Tome activation SHALL preserve [Daffodil's earned sequence](../../../../../../docs/mechanics/characters/daffodil/action-damage.md). A [Zankou hold](../../../../../../docs/mechanics/characters/zankou/action-damage.md) SHALL use the opener's eligible branch window. Source and replay SHALL agree on the resulting hits and costs.

#### Scenario: First qualifying Chaos contact
- **WHEN** a Diabolos wearer's Support connects to initiate Scorch or Nova
- **THEN** its triggering Chaos hit uses powered ignore and normal post-contact rules determine persistent effects

#### Scenario: Overlapping activation and departure
- **WHEN** a ready book overlaps charged Support and the player switches after Phantom Step starts
- **THEN** the automatic step spends one charge and its remaining hits can land off field
- **AND** an admitted Skill replacing Support before the transition instead prevents that Step

#### Scenario: Held branch before an exact Skill
- **WHEN** a qualifying hold reaches its branch gate before a scheduled Skill
- **THEN** the second stage begins at the branch gate and the Skill checks that stage's own permission

#### Scenario: Ordinary entry before branch commitment
- **WHEN** a fresh held Reality Normal is followed by a ready Skill at 483333 µs
- **THEN** the two opening contacts land and ordinary entry replaces the pending branch

#### Scenario: Enhanced entry before the heavy strike
- **WHEN** a fresh held Reality Normal is followed by a ready Skill at 833333 µs
- **THEN** the three light branch contacts land and enhanced entry interrupts the heavy strike

#### Scenario: Automatic entry preserves the heavy strike
- **WHEN** a ready Skill automatically follows a held Reality Normal
- **THEN** the heavy strike lands before enhanced entry replaces the held attack
