## ADDED Requirements

### Requirement: Blossom projectile flight

Each original and copied [Blossom](../../../../../../docs/mechanics/shared/cycles-and-break.md#blossom) pistil SHALL travel for 500000 microseconds of Bud activity time after launch. Damage and hit effects SHALL use the preserved source and resolve at impact. Bud cleanup SHALL cancel only future launches.

#### Scenario: The final copy shot outlives its bud
- **WHEN** a copy fires its last pistil and expires at the same instant
- **THEN** the last pistil still hits eligible targets 0.5 activity seconds later

#### Scenario: Charge eligibility changes in flight
- **WHEN** a pistil launches before a target gains Remora and lands while Remora is active
- **THEN** the active recipient at impact can trigger Charge subject to the existing cooldowns and suppressions

## MODIFIED Requirements

### Requirement: Reaction-qualified Support Skill entry

Qualified explicit and implicit switches SHALL attempt Support once with no independent cooldown. Standard entry SHALL spend outgoing Cycle once. The first original Support hit on the locked target SHALL trigger the [reaction](../../../../../../docs/mechanics/shared/cycles-and-break.md#switch-ownership-blossom-and-hexed) and its observers once if the target survives. Substitute Support SHALL follow the same contact rule. Readiness SHALL check the same guards without changing state.

#### Scenario: Consecutive qualified entries
- **GIVEN** the party can fund two qualifying reaction switches into the same character less than 15 seconds apart and all switch and action locks permit them
- **WHEN** both switches are admitted
- **THEN** each pays the outgoing Cycle cost once and admits one incoming Support Skill
- **AND** elapsed time since the first Support Skill adds no cooldown gate to the second

#### Scenario: Multiple packets and recipients
- **WHEN** a paid Support hits its locked target repeatedly and also hits a second dummy
- **THEN** the first connection on the locked target starts one reaction and its duration

#### Scenario: No Support contact
- **WHEN** a switch pays for a Support that never connects to the locked target
- **THEN** no switch reaction, participation buff or reaction count is produced
- **AND** an ordinary attack or playback cannot trigger it later

#### Scenario: Unqualified entry or same-character switch
- **GIVEN** a switch cannot trigger a qualifying reaction, or a command selects the actor already on field
- **WHEN** the command is processed
- **THEN** it produces no Support Skill, Support cast effects or reaction cost

#### Scenario: Read Support availability
- **GIVEN** a pending choice of incoming actor and the settled state used for switch qualification
- **WHEN** the script inspects Support readiness
- **THEN** readiness reflects the same qualification and incoming action guards used for the corresponding switch
- **AND** inspection changes no Cycle, target state, pending effects or RNG

### Requirement: Reaction payment overrides

A qualified [free entry](../../../../../../docs/mechanics/characters/lacrimosa/action-damage.md#free-support-entry) SHALL take priority over ordinary Cycle payment. It SHALL consume its permission once and preserve normal reaction, overlap and Support rules. Its cooldown SHALL govern only the free entry.

#### Scenario: Both payment paths qualify
- **GIVEN** the incoming actor has a live free entry and the outgoing actor has full Cycle
- **WHEN** a qualifying switch is admitted and its Support connects
- **THEN** the reaction and Support each occur once, the outgoing pool stays full and any eligible Discord resolves

#### Scenario: Permission has expired or is on cooldown
- **WHEN** the same switch occurs without a live permission
- **THEN** a funded standard reaction spends the normal cost
- **AND** insufficient Cycle permits only ordinary entry without the reaction or Support
