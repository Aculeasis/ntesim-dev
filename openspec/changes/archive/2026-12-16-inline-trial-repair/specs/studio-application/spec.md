## ADDED Requirements

### Requirement: Inline trial recovery

Studio SHALL show a failed trial's [native diagnostic](../../../../../specs/combat-execution/reference.md#reports-failures-and-horizon) beside its source line when the draft matches the execution. Preserve access to the original failure report and distinguish a single-seed check from a batch run.

#### Scenario: Duplicate swap
- **WHEN** a trial rejects the second of two consecutive identical standalone swaps to the already active character
- **THEN** show the failing command, reason, time and excluded seed in the editor and offer to remove the duplicate and retry that seed
- **AND** apply the correction only on request, leaving other commands intact

#### Scenario: Retry a seed
- **WHEN** a player checks a corrected draft against the failed seed
- **THEN** show the outcome of that seed alone and leave the original batch statistics and report unchanged

#### Scenario: Changed or unlocated source
- **WHEN** the current draft differs from the failing source or the failure has no source location
- **THEN** keep the failure accessible without marking an unrelated line or applying an automatic repair

#### Scenario: Inspect a misspelled action
- **WHEN** a player opens a compile diagnostic for an action with two letters transposed
- **THEN** offer the corrected spelling if exactly one such change compiles, and keep Run disabled until the script compiles

#### Scenario: Worker interruption
- **WHEN** a Worker fails without returning a trial and the draft is unchanged
- **THEN** show the error with a retry action, omit progress and start a fresh run only on request
