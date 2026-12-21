## ADDED Requirements

### Requirement: Zero gender control
The build dialog SHALL expose a labeled, keyboard-accessible Male or Female choice only for Zero and save it through [source editing](../script-inspection/spec.md).

#### Scenario: Choose and reopen
- **WHEN** a player opens Zero without an authored gender
- **THEN** the control shows Male
- **WHEN** the player selects Female, applies the change and reopens Zero
- **THEN** the control shows Female
