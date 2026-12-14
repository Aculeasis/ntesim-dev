# Source-bound research batches

## Purpose

Compile a [build request](reference.md) once for a research batch and retain its original identity.

## Requirements

### Requirement: Compile once without a pilot

A source-bound batch SHALL compile its build request once and execute only the requested trials, retaining binding receipts and original request identities.

#### Scenario: Equivalent compiled scenarios
- **GIVEN** two different build request byte strings compile to the same scenario
- **WHEN** their batches are produced
- **THEN** compiled scenario identities can match while original build request identities remain distinct

### Requirement: Preserve research quality

Source-bound research batches SHALL retain incomplete model quality and withhold statistics for failed or truncated experiments.

#### Scenario: Complete research experiment
- **GIVEN** all requested research trials finish
- **WHEN** the result is exported
- **THEN** the report sets `complete=true` while retaining `status=INCOMPLETE`, `game_dps_computed=false` and `acceptance_ready=false`
