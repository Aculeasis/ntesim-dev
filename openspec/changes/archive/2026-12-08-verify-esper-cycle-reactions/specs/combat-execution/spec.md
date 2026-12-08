## ADDED Requirements

### Requirement: Damage owner of an Esper Cycle switch

For switch-admitted Blossom, Scorch and Nova, the simulator SHALL compare the participants' reaction base at their configured level multiplied by `1 + CI/600` using each actor's live Cycle Intensity at admission. The higher result SHALL determine the damage owner, with exact ties going to the incoming actor. The reaction SHALL capture the selected actor's own stats and retain both switch participants for provenance and participation effects.

#### Scenario: Level changes the winner

- **GIVEN** a level-80 outgoing actor with 162 Cycle Intensity and a level-70 incoming actor with 360 Cycle Intensity can trigger Blossom
- **WHEN** the switch is admitted
- **THEN** the outgoing actor owns the Blossom with an unmitigated score of 11,430 versus 11,200 for the incoming actor

#### Scenario: The switch entrants tie

- **GIVEN** both participants have exactly the same pre-mitigation reaction score
- **WHEN** their qualified Blossom, Scorch or Nova switch is admitted
- **THEN** the incoming actor owns the reaction and the outgoing actor pays the applicable Cycle cost

### Requirement: Element and resistance for Blossom and Scorch

Blossom pistils SHALL deal the captured owner's element and use that element's resistance channel. Chaos Scorch SHALL apply the damage owner's live Diabolos Chaos RES ignore through the shared resistance zone.

#### Scenario: Blossom hits a Hexed dummy

- **GIVEN** a dummy with distinct Cosmos and Anima resistances is affected by Hexed
- **WHEN** a Cosmos-owned or Anima-owned Blossom pistil damages the dummy
- **THEN** the hit uses the captured element and its resistance
- **AND** only the Anima pistil is eligible for a Hexed follow-up

#### Scenario: A Diabolos wearer owns Chaos Scorch

- **GIVEN** a level-80 Chaos owner at zero Cycle Intensity has powered Diabolos and the dummy has DEF 1080 and 20% Chaos RES
- **WHEN** one ordinary Scorch stack ticks
- **THEN** 24 percentage points of Chaos RES ignore produce `18225/13` noncritical damage

### Requirement: Blade Draw eligibility on Discord

Discord SHALL apply Daffodil's Blade Draw cap reduction only when a living deployed Daffodil has unlocked the passive at breakthrough two.

#### Scenario: An eligible Discord with Blade Draw still locked

- **GIVEN** a living deployed Daffodil below breakthrough two and a dummy with an explicit Break profile
- **WHEN** a qualifying Scorch and Nova overlap triggers Discord
- **THEN** the ordinary gauge deduction settles using the target profile and the target's Break capacity stays the same

### Requirement: Unavailable Hexed inputs

The simulator SHALL surface a failed Hexed status or live Cycle Intensity query as an execution error when that query is reached.

#### Scenario: The damage actor has an invalid live stat result

- **GIVEN** eligible HP damage to a Hexed target
- **WHEN** the runtime cannot resolve the damage actor's live stats for the follow-up
- **THEN** execution surfaces the query error without substituting a zero Cycle Intensity bonus

### Requirement: Attendance Bonus on allied reactions

A living Mint with awakening three selected SHALL receive 15% ATK for 15 World seconds when her team triggers Blossom or Hexed. Each qualifying reaction SHALL refresh her existing bonus.

#### Scenario: Mint watches from off field

- **GIVEN** Mint has selected awakening three and two teammates can trigger Blossom or Hexed
- **WHEN** those teammates trigger an eligible reaction without Mint participating
- **THEN** Mint gains Attendance Bonus
