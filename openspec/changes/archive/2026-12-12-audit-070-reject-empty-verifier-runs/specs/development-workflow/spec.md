# Spec Delta

## ADDED Requirements

### Requirement: Verifier execution requires a nonempty selection

A verifier execution request SHALL return a nonzero exit status and explain the empty selection if no applicable verifier exists. Listing available checks SHALL remain possible when none match.

#### Scenario: An empty kit or weapon suite
- **GIVEN** no matching verification scripts
- **WHEN** a caller requests execution of the kit or weapon suite using a direct or nested command
- **THEN** the command reports that no checks ran and directs the caller to the maintained owner tests

#### Scenario: Empty discovery
- **WHEN** a caller lists an empty suite
- **THEN** the command reports zero available entries successfully without running any verifier
