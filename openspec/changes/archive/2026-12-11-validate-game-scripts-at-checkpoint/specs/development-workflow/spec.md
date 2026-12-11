## ADDED Requirements

### Requirement: Checkpoint validates maintained gameplay scripts

Checkpoint SHALL validate added and edited gameplay scripts under `examples/` and `presets/` with the current native source validator. Full checkpoints and changes to the gameplay DSL compiler SHALL validate all present, commit-eligible gameplay scripts in those directories. This validation SHALL report the failing file and its diagnostics, reject a failed validation and require no simulation or Team list refresh.

#### Scenario: Edit a rotation
- **WHEN** a checkpoint covers a changed preset and another unchanged preset
- **THEN** the changed script is validated after the native build and the unchanged script is outside the focused selection
- **AND** a source diagnostic prevents a successful checkpoint

#### Scenario: Validate the maintained script set
- **WHEN** a full checkpoint runs or the gameplay DSL compiler changes
- **THEN** the validator checks the maintained gameplay scripts including newly added ones
- **AND** deleted files, ignored files and synthetic rotation language fixtures are excluded
