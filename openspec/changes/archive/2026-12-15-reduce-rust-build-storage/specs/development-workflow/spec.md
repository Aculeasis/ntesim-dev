## ADDED Requirements

### Requirement: Rust development build storage

Checkpoint SHALL run pending Rust packages together while retaining valid per-package successes. Automatic cleanup SHALL be rate limited, require a recorded build configuration change and affect only workspace development artifacts before a planned native build.

#### Scenario: Pending packages
- **WHEN** several packages require testing and another has a valid success
- **THEN** test the pending packages in one invocation and reuse the valid success

#### Scenario: Failed group
- **WHEN** the grouped command fails
- **THEN** fail checkpoint without recording a new success for any member of that group

#### Scenario: Configuration change
- **WHEN** a native build is planned and a changed build configuration is due for cleanup
- **THEN** clean workspace development artifacts before compilation and preserve release builds, browser outputs and research inputs

#### Scenario: No recorded change
- **WHEN** the previous build configuration is unknown or unchanged
- **THEN** leave the existing artifacts in place
