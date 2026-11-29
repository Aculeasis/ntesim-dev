# Development Workflow Spec Delta

## ADDED Requirements

### Requirement: Rust architecture validation follows source edits

Checkpoint SHALL run the existing architecture guard when Rust source or its build configuration changes. A successful full Python suite SHALL cover this guard when that suite is already selected.

#### Scenario: Rust-only architecture regression
- **GIVEN** a change modifies Rust alone and introduces a direct dependency from shared hit calculation on a character kit
- **WHEN** the ordinary checkpoint selects and runs its checks
- **THEN** the architecture guard detects the dependency and checkpoint cannot issue a successful receipt

#### Scenario: Architecture check also covered by the full Python suite
- **GIVEN** a change selects both Rust validation and the full Python suite
- **WHEN** checkpoint selects its checks
- **THEN** the architecture guard runs through the full Python suite without a duplicate focused invocation
