## ADDED Requirements

### Requirement: Source-scoped authored penetration

Direct damage, elemental reaction damage, standard Mental Nova and Break contributions SHALL apply the damage owner's authored penetration for the resolved resistance channel in addition to eligible existing effects. Original target values SHALL remain unchanged. True damage and fixed settlements that bypass resistance SHALL remain unaffected.

#### Scenario: Personal penetration does not alter other owners
- **GIVEN** two owners attack a target with 20% common resistance and only the first has 25% authored common penetration
- **WHEN** their otherwise identical packets settle
- **THEN** the first uses -5% effective resistance with a multiplier of `22/21` and the second uses 20% with a multiplier of `4/5`
- **AND** target inspection still reports 20% original resistance

#### Scenario: Mental Nova uses the Mental override
- **GIVEN** a standard Nova owner has 25% common penetration, an explicit zero Mental override and the target has 20% Mental resistance
- **WHEN** Nova settles
- **THEN** its resistance multiplier remains 0.8
- **AND** omitting that override changes the multiplier to `22/21`
