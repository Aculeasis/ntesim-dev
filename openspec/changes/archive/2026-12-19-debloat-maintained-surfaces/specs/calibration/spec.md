## REMOVED Requirements

### Requirement: Declared tolerance
**Reason**: Public tabular verification and custom-case reporting are retired.
**Migration**: Maintain independent expected numbers and explicit float allowances in the owning Rust tests.

### Requirement: Zero-reference semantics
**Reason**: The caller-defined tabular percentage comparison API is retired.
**Migration**: Assert zero and nonzero arithmetic directly in owner tests.

## MODIFIED Requirements

### Requirement: Evidence scope

Independent arithmetic checks SHALL preserve independently authored expected numbers and their applicability in the owning Rust tests. Passing formula checks SHALL NOT establish complete kit, team DPS or native game correctness.

#### Scenario: Synthetic oracle passes
- **GIVEN** a synthetic direct-damage oracle matches exactly
- **WHEN** the owning Rust test evaluates it
- **THEN** it verifies only the stated arithmetic without exporting a public verification report or claiming game correctness
