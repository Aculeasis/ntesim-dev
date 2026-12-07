# Spec Delta

## ADDED Requirements

### Requirement: Contemplative Cat uses its equipped weapon's Fons

Contemplative Cat SHALL use the fixed Fons configured for the equipped weapon throughout the run. The wearer SHALL gain one additive Cosmos damage bonus stack per full 100,000 Fons, capped at ten stacks, with the bonus per stack determined by refinement. A reached passive with omitted Fons SHALL produce a diagnostic and an incomplete result.

#### Scenario: Explicit zero and the cap
- **WHEN** a wearer with `fons=0` or `fons=1000000` reaches the passive
- **THEN** the wearer's Cosmos packets receive zero or ten stacks respectively
- **AND** amounts above 1,000,000 Fons also give ten stacks

#### Scenario: The wearer owns the configured bonus
- **GIVEN** two eligible wearers equip Contemplative Cat with different Fons inputs
- **WHEN** each wearer delivers damage
- **THEN** each receives the Cosmos bonus calculated from their own weapon's Fons
- **AND** neither non-Cosmos damage nor another actor receives that wearer's bonus

#### Scenario: Chiz's resources settle independently
- **WHEN** Chiz's Grains or Grain Loans change during a run with Contemplative Cat equipped
- **THEN** the Fons count used to calculate the weapon's passive remains the authored count

#### Scenario: An omitted value is reached
- **GIVEN** a build equips Contemplative Cat without `fons`
- **WHEN** execution reaches the passive during damage calculation
- **THEN** execution reports the missing weapon input and the result is incomplete
