# Independent calibration and arithmetic checks

## Purpose

Compare raw formula results with independent references using [caller-defined tolerances](reference.md).

## Requirements

### Requirement: Declared tolerance

Tabular checks SHALL compare raw damage before rounding with explicit references and tolerances. Only exact and within-tolerance cases SHALL pass.

#### Scenario: Documented discrepancy exceeds tolerance
- **GIVEN** a case exceeds its tolerance and includes a discrepancy note
- **WHEN** its report is generated
- **THEN** it is classified as a documented discrepancy, does not increment passed cases and produces incomplete CLI exit 2

### Requirement: Zero-reference semantics

A zero reference SHALL match only zero computed damage.

#### Scenario: Nonzero damage against zero
- **GIVEN** a case has reference damage zero
- **WHEN** the computed raw damage is nonzero
- **THEN** the case rejects the undefined percentage comparison

### Requirement: Evidence scope

Passing arithmetic checks SHALL retain applicability and model quality and SHALL NOT establish complete kit, team DPS or native game correctness.

#### Scenario: Synthetic oracle passes
- **GIVEN** a synthetic direct-damage oracle matches exactly
- **WHEN** the verification report is exported
- **THEN** the arithmetic passes while the report retains its stated incomplete game-model scope
