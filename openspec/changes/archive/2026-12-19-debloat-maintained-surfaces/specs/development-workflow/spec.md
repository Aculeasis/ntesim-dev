## MODIFIED Requirements

### Requirement: Checkpoint validates maintained gameplay scripts

Checkpoint SHALL run native `validate-script` after building the CLI for added or edited gameplay scripts under `examples/` and `presets/`, without simulation or DPS refresh.

#### Scenario: Invalid edit
- **WHEN** a changed script fails
- **THEN** report its path and diagnostics and fail checkpoint

#### Scenario: Full selection
- **WHEN** the gameplay compiler changes or `--full` runs
- **THEN** validate all present commit-eligible gameplay scripts without legacy synthetic-fixture exclusions
