# Spec Delta

## ADDED Requirements

### Requirement: Native control option equivalence

Native script execution SHALL honor the same stop, cancellation and continuation values in both `--option value` and `--option=value` forms, including the same validation failures and exit status.

#### Scenario: An explicit input boundary or cancellation signal
- **WHEN** a caller supplies a stop count or an existing cancellation file using either form
- **THEN** both runs stop at the same input boundary with equivalent retained work, checkpoint and exit status

#### Scenario: Resume path is unavailable
- **WHEN** a caller supplies an unreadable checkpoint path with either form of the resume option
- **THEN** the command reports the input error with exit code 1 without executing a fresh simulation
