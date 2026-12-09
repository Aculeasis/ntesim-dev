# Compact observation transport

## MODIFIED Requirements

### Requirement: Normalized compact report parity

Native CLI, WASM endpoints, and Worker transport SHALL produce identical compact normalized reports, structured trace events, and delta timeline frames with zero schema drift or backward-compatibility shims.

#### Scenario: Paired native and WASM parity comparison
- **WHEN** identical scenario inputs execute on both native CLI and WASM Workers under parity checks
- **THEN** decoded catalogs, delta timelines, grouped energy fanouts, and structured trace events match with zero epsilon differences

#### Scenario: Resolving a detailed observation
- **GIVEN** multiple hits refer to one packet identity and replay reaches the final boundary
- **WHEN** a CLI or Studio consumer reads the report
- **THEN** it resolves hit ability and effect from the catalog and reconstructs the final timeline state from the reported observations
- **AND** reported actor, target and buff state remains available without repeated hit identifiers or repeated final target and buff snapshots

## ADDED Requirements

### Requirement: Single sample per compact chunk observation

A compact chunk response SHALL carry one sample per completed seed, in the same order as its aggregation observations.

#### Scenario: Publishing and aggregating a completed prefix
- **WHEN** Studio accepts and aggregates a compact chunk
- **THEN** its displayed samples and aggregation use the same per-seed values, including both clock bases and the exact seed
- **AND** a failure still provides the detailed report for the failed seed and preserves the completed prefix
