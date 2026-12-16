## ADDED Requirements

### Requirement: On-demand damage inspection

The [WASM interface](../../../../../specs/wasm-transport/reference.md) SHALL return exact hit calculations for a requested compiled source and seed separately from ordinary trial observations and saved reports.

#### Scenario: Inspect a completed sample
- **WHEN** a caller requests calculations for the loaded seed
- **THEN** return the identity, timing, total and ordered hit evidence needed to verify it against the delivered sample
- **AND** reject incomplete executions without exposing partial calculations

#### Scenario: Simulate without inspection
- **WHEN** a caller runs trials without requesting calculations
- **THEN** neither the initial detailed sample nor compact batches collect or transfer inspection factors
