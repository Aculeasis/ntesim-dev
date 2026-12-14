# Budgeted research experiments

## Purpose

Evaluate [timing experiments](reference.md) and live script batches with explicit seeds, budgets and completion criteria.

## Requirements

### Requirement: Explicit timing perturbation

Research timing experiments SHALL apply only their declared recovery and hit-delay scaling and SHALL NOT silently repair a resulting illegal rotation.

#### Scenario: Timing collision
- **GIVEN** a declared timing multiplier makes a later input illegal
- **WHEN** that trial executes
- **THEN** the actual failure is retained rather than inserting a wait

### Requirement: Bounded retained results

Research batches SHALL enforce event and receipt budgets. Timing statistics SHALL require every requested trial to complete, pass invariants, conserve energy and fit the retention budget.

#### Scenario: Retention budget reached
- **GIVEN** the next completed receipt exceeds the declared retention budget
- **WHEN** the batch reaches that trial
- **THEN** the retained prefix and budget diagnostic remain visible while aggregate statistics are withheld

### Requirement: Exact live source batch completion

A live source script batch SHALL report completion only when every requested seed is eligible and both exact means are available. An unrepresentable mean SHALL leave eligible runs and independently available exact values intact, identify the unavailable aggregate and produce an incomplete native result with exit code 2.

#### Scenario: An exact relative DPS mean exceeds the representation
- **GIVEN** all requested runs are eligible and their mean damage fits but the mean of their exact relative rates does not
- **WHEN** the batch finishes
- **THEN** the damage mean and all run receipts remain available, the DPS mean is absent and the batch reports incomplete arithmetic
- **AND** no approximate value substitutes for the missing mean

#### Scenario: A paired comparison lacks an operand
- **WHEN** a source comparison needs a mean that an arm could not represent
- **THEN** the comparison is incomplete and distinguishes the missing arm mean from overflow while subtracting available means
- **AND** representable independent deltas and both arm reports remain available
