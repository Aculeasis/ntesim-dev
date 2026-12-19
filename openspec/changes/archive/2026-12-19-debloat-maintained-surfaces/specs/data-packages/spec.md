## REMOVED Requirements

### Requirement: Consistent dataset reports

**Reason**: The composition inventory and its custom-variant CSV reporting are retired.
**Migration**: Retained recommendation and source comparison reports keep input-derived counts and actual outcomes.

## ADDED Requirements

### Requirement: Retained dataset consistency

Reports and manifests for the same operation SHALL derive dataset and execution counts from validated inputs and actual results. Custom datasets SHALL retain their own counts and incomplete or unsupported outcomes.

#### Scenario: Retained recommendation dataset
- **GIVEN** a valid recommendation dataset
- **WHEN** recommended gear is reported
- **THEN** its rows and counts derive from that dataset without a published composition inventory

#### Scenario: Mixed execution outcomes
- **GIVEN** a comparison evaluates a dataset with both completed and failed or unsupported variants
- **WHEN** the comparison report is generated
- **THEN** it preserves those outcomes and the required incomplete status without substituting an all-success sample
