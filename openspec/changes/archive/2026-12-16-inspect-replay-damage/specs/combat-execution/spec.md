## ADDED Requirements

### Requirement: Inspect effective hit factors

An explicit inspection of a completed source run SHALL preserve [settled hit order](../../../../../specs/combat-execution/reference.md#reports-failures-and-horizon), exact damage, rounding, targeting and RNG. It SHALL expose the effective inputs used for direct damage, including the actual scaling base, coefficient, applicable bonuses, mitigation and critical outcome.

#### Scenario: Conditional modifiers apply
- **WHEN** a packet changes its coefficient or replaces the scaling base
- **THEN** inspection returns the effective factors and only the applicable bonus contributions for that hit

#### Scenario: Other settlement paths
- **WHEN** a hit bypasses direct evaluation
- **THEN** retain its result and position without attributing the standard formula to it
