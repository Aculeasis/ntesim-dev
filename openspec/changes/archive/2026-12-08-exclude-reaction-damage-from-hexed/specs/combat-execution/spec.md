# Combat Execution Delta

## MODIFIED Requirements

### Requirement: Element and resistance for Blossom and Scorch

Blossom pistils SHALL deal the captured owner's element and use that element's resistance channel. Chaos Scorch SHALL apply the damage owner's live Diabolos Chaos RES ignore through the shared resistance zone.

#### Scenario: Blossom hits a Hexed dummy

- **GIVEN** a dummy with distinct Cosmos and Anima resistances is affected by Hexed
- **WHEN** a Cosmos-owned or Anima-owned Blossom pistil damages the dummy
- **THEN** the hit uses the captured element and its resistance
- **AND** neither pistil creates a Hexed follow-up

#### Scenario: A Diabolos wearer owns Chaos Scorch

- **GIVEN** a level-80 Chaos owner at zero Cycle Intensity has powered Diabolos and the dummy has DEF 1080 and 20% Chaos RES
- **WHEN** one ordinary Scorch stack ticks
- **THEN** 24 percentage points of Chaos RES ignore produce `18225/13` noncritical damage

## ADDED Requirements

### Requirement: Hexed follow-up eligibility

While Hexed is active, only applied Anima or Incantation HP damage from outside the reaction damage category SHALL be eligible to create a Hexed follow-up on a surviving target.

#### Scenario: An ordinary hit lands on a Hexed dummy

- **GIVEN** a surviving Hexed dummy and a damage actor with zero Cycle Intensity and the base Hexed coefficient
- **WHEN** an ordinary Anima or Incantation hit removes 1000 HP
- **THEN** the hit creates one Hexed follow-up for 200 damage
