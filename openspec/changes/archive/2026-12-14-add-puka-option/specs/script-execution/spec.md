# Spec Delta

## ADDED Requirements

### Requirement: Puka Boot Camp level

The compiler SHALL accept an optional integer `puka` from 0 through 20 in `options`. Inspection and execution SHALL apply the selected level's cumulative static bonuses once per party member, independently of authored stats. Omission and explicit zero SHALL grant no bonuses.

#### Scenario: Party with training
- **WHEN** a script selects `puka=1`
- **THEN** each party member gains 2 flat ATK and 0.1 percentage points of critical rate
- **AND** base ATK and editable character additions remain unchanged

#### Scenario: Invalid level
- **WHEN** a script supplies a fractional level or a value outside the supported range
- **THEN** compilation reports a configuration error
