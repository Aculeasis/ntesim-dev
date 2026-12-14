# Finite cycle evaluation

## Purpose

Check [finite cycle conditions](reference.md) at labeled observations of one continuing simulation.

## Requirements

### Requirement: Declared finite conditions

Cycle evaluation SHALL check the declared observation count, exact phase intervals within tolerance and resource floors and relations. Passing SHALL require successful execution with no pending events and no violations.

#### Scenario: Missing cycle boundary
- **GIVEN** three observations are required but only two matching labels are delivered
- **WHEN** cycle conditions are evaluated
- **THEN** the observation-count violation is retained and the check does not pass

### Requirement: Continuous cycle state

Cycle checks SHALL retain continuing resources, cooldowns, targets, pending effects and RNG rather than repairing or resetting between observations.

#### Scenario: Resource drops at a boundary
- **GIVEN** a resource rule requires non-decreasing values
- **WHEN** a later observed boundary has a smaller value
- **THEN** the resource relation fails without topping up the resource
