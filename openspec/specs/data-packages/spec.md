# Data package interfaces

## Purpose

Validate [typed content and research datasets](reference.md) and report the inputs each operation used.

## Requirements

### Requirement: Package integrity

Consumers SHALL validate the identity, schema and integrity of every required input. Source compilation and ordinary simulation SHALL use embedded typed content without requiring raw exports.

#### Scenario: Mismatched package identity
- **GIVEN** a request names an identity that does not match its package
- **WHEN** the source-bound request is loaded
- **THEN** validation rejects it rather than substituting another package

#### Scenario: Checkout without acquisition files
- **GIVEN** a checkout contains the required typed content but no acquisition cache
- **WHEN** simulation execution or source compilation is performed
- **THEN** both operations can use the embedded content

#### Scenario: Missing current input
- **GIVEN** a required dataset is absent or invalid
- **WHEN** the operation loads its inputs
- **THEN** it reports the input error instead of substituting an empty dataset, reduced sample or invented inventory

### Requirement: Explicit supplemental values

Supplemental implementation parameters SHALL retain their applicability, units and provenance without inventing absent source details.

#### Scenario: Absent versus zero
- **GIVEN** one source omits a parameter and another explicitly records zero
- **WHEN** the parameters are projected
- **THEN** their distinction remains available to the consuming validation and model

### Requirement: Consistent dataset reports

Reports and manifests for the same operation SHALL derive dataset and execution counts from validated inputs and actual results. Custom datasets SHALL retain their own counts and incomplete or unsupported outcomes.

#### Scenario: Custom variant inventory
- **GIVEN** a valid custom dataset contains one variant and one archetype
- **WHEN** the composition inventory and its CSV are generated for that dataset
- **THEN** the inventory reports one variant and one archetype and its CSV contains the same ordered compositions

#### Scenario: Mixed execution outcomes
- **GIVEN** a comparison evaluates a dataset with both completed and failed or unsupported variants
- **WHEN** the comparison report is generated
- **THEN** it preserves those outcomes and the required incomplete status without substituting an all-success sample
