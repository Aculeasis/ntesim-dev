# Spec Delta

## MODIFIED Requirements

### Requirement: Portable report restoration

JSON, Zstandard level-9 compressed reports and report-bearing PNGs SHALL carry the same complete executed report bundle. Import report SHALL restore its source, request, aggregates, samples, playback report and failure/cancellation context without simulation, precision loss or duplicate sample execution payloads. Draft edits SHALL NOT change exported execution identity. Import SHALL verify each sample seed in sequence and match any failed trial to the run and its status.

#### Scenario: Restore each exported format
- **GIVEN** a completed run with exact values outside JavaScript's safe-integer range
- **WHEN** its JSON, compressed report or PNG with report is exported and imported
- **THEN** the same executed source, native observations, exact digits, aggregates, samples and playback data are restored
- **AND** no simulation is automatically started

#### Scenario: Export after a draft edit
- **GIVEN** results exist and the editor draft has subsequently changed
- **WHEN** any report format is exported
- **THEN** the saved report contains the executed source and request belonging to those results

#### Scenario: Preserve an unsuccessful or partial run
- **GIVEN** a stopped or failed run has delivered completed-trial results
- **WHEN** its report is exported and imported in any of the three formats
- **THEN** completed/requested counts, failure details, cancellation context and partial/evidence status retain their recorded meanings
- **AND** the import does not promote the run to a successful complete comparison

#### Scenario: An inconsistent bundle is opened
- **GIVEN** a report contains a duplicate or out-of-sequence sample, a foreign failed trial or a successful result presented with failed-trial evidence
- **WHEN** the user imports the report
- **THEN** Studio rejects the bundle before replacing the current source or result and without running a simulation

#### Scenario: A valid failure follows delivered samples
- **WHEN** a partial bundle records the executed source and a matching failed seed after a delivered prefix
- **THEN** the prefix remains available separately from the failed execution and the failure cannot be resumed as a stopped success
