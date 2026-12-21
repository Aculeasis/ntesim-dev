## ADDED Requirements

### Requirement: Compact native rotation summary

The [native CLI](../../../../../../docs/RUNBOOK.md#concrete-rotation-scripts) SHALL offer a compact text view of the verified single-seed rotation with optional standalone script export. Ordinary export and its JSON report SHALL remain unchanged.

#### Scenario: Read a rotation by character visit
- **WHEN** a player requests a compact summary with explicit and implicit switches
- **THEN** it shows the seed and ordered visits, including switches without follow-up inputs
- **AND** repeated buttons and short sequences can be grouped while preserving parameters, waits, delays and manual writes

#### Scenario: Compare rounds
- **WHEN** a switch recurs at the same source location or a player selects a character for round starts
- **THEN** show any earlier inputs as the opening and number rounds from the recurring switch or each switch to the selected character
- **AND** without a recurring switch or selection show one chronological rotation

#### Scenario: Keep failure status
- **WHEN** a verified run reproduces an input rejection
- **THEN** the compact output identifies failure and the CLI retains exit code 2
- **AND** a verification error produces no summary or new script
