# Budgeted research experiments

## Purpose

Evaluate [authored source batches](reference.md) with explicit seeds, budgets and completion criteria.

## Requirements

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

The native CLI SHALL retain authored source execution, batches, comparisons and search as described in the [CLI guide](../../../docs/RUNBOOK.md). It SHALL reject retired manual previews, synthetic research, structured research batches, tabular verification and composition enumeration without compatibility aliases.

#### Scenario: Retired preview command
- **WHEN** a caller invokes a retired manual-preview command
- **THEN** the CLI rejects the unknown command before execution and omits it from help
- **AND** it does not silently substitute an authored build or claim an optimized result

#### Scenario: Retired legacy research command
- **WHEN** a caller invokes `run-synthetic`, `run-rotation-synthetic`, `batch-rotation-synthetic`, `compare-rotation-synthetic`, `search-rotation-synthetic`, `check-cycles-synthetic`, `batch-game`, `batch-game-built`, `verify-tabular` or `compositions`
- **THEN** the CLI rejects the unknown command before execution and omits it from help

#### Scenario: Authored research remains available
- **WHEN** a caller runs an authored source batch, paired comparison or checkpointed search
- **THEN** the existing seed, budget, exact arithmetic, failure and completion contracts remain in force

#### Scenario: Retained dataset operations
- **WHEN** a caller queries recommended gear or the current build catalog
- **THEN** those operations remain available without historical manual character builds or the retired published-variant CSV
