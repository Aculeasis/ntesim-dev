## MODIFIED Requirements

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
