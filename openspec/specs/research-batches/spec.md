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

### Requirement: Research uses authored inputs rather than manual previews

The native CLI SHALL retain authored source execution, batches, comparisons and search as described in the [CLI guide](../../../docs/RUNBOOK.md). It SHALL NOT expose the retired manual-preview commands `published-variants`, `built-variants`, `profile-audit`, `search-builds`, `acceptance-spec`, `pilot`, `acceptance-run` or `validate-finalist`. Structured scenario batches and synthetic research remain supported.

#### Scenario: Retired preview command
- **WHEN** a caller invokes a retired manual-preview command
- **THEN** the CLI rejects the unknown command before execution and omits it from help
- **AND** it does not silently substitute an authored build or claim an optimized result

#### Scenario: Authored research remains available
- **WHEN** a caller runs an authored source batch, paired comparison or checkpointed search
- **THEN** the existing seed, budget, exact arithmetic, failure and completion contracts remain in force

#### Scenario: Retained dataset operations
- **WHEN** a caller enumerates compositions, queries recommended gear or verifies tabular cases
- **THEN** those operations remain available without requiring historical manual character builds
