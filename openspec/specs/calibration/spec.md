# Independent calibration and arithmetic checks

## Purpose

Compare raw formula results with independent references in [owning Rust tests](reference.md).

## Requirements

### Requirement: Evidence scope

Independent arithmetic checks SHALL preserve independently authored expected numbers and their applicability in the owning Rust tests. Passing formula checks SHALL NOT establish complete kit, team DPS or native game correctness.

#### Scenario: Synthetic oracle passes
- **GIVEN** a synthetic direct-damage oracle matches exactly
- **WHEN** the owning Rust test evaluates it
- **THEN** it verifies only the stated arithmetic without exporting a public verification report or claiming game correctness
