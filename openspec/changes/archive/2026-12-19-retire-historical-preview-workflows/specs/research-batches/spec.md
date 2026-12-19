## ADDED Requirements

### Requirement: Research uses authored inputs rather than manual previews

The native CLI SHALL retain authored source execution, batches, comparisons and search as described in the [CLI guide](../../../../../../docs/RUNBOOK.md). It SHALL NOT expose the retired manual-preview commands `published-variants`, `built-variants`, `profile-audit`, `search-builds`, `acceptance-spec`, `pilot`, `acceptance-run` or `validate-finalist`. Structured scenario batches and synthetic research remain supported.

#### Scenario: Retired preview command
- **WHEN** a caller invokes a retired manual-preview command
- **THEN** the CLI rejects the unknown command before execution and omits it from help
- **AND** it does not silently substitute an authored build or claim an optimized result

#### Scenario: Authored research remains available
- **WHEN** a caller runs an authored source batch, paired comparison or checkpointed search
- **THEN** the existing seed, budget, exact arithmetic, failure and completion contracts remain in force

#### Scenario: Retained dataset operations
- **WHEN** a caller enumerates compositions, queries recommended gear or verifies tabular cases
- **THEN** those operations remain available without requiring historical manual character builds
