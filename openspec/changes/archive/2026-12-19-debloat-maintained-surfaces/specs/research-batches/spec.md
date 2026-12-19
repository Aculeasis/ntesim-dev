## REMOVED Requirements

### Requirement: Explicit timing perturbation
**Reason**: The separate structured game timing-multiplier batch service is retired.
**Migration**: Author supported timing and conditions explicitly in gameplay source.

### Requirement: Bounded retained results
**Reason**: Structured timing-batch retention reports are retired.
**Migration**: Source batches retain their own event, receipt and completion limits.

## MODIFIED Requirements

### Requirement: Research uses authored inputs rather than manual previews

The native CLI SHALL retain authored source execution, batches, comparisons and search as described in the [CLI guide](../../../../../../docs/RUNBOOK.md). It SHALL reject retired manual previews, synthetic research, structured research batches, tabular verification and composition enumeration without compatibility aliases.

#### Scenario: Retired preview command
- **WHEN** a caller invokes a retired manual-preview command
- **THEN** the CLI rejects the unknown command before execution and omits it from help
- **AND** it does not silently substitute an authored build or claim an optimized result

#### Scenario: Retired legacy research command
- **WHEN** a caller invokes `run-synthetic`, `run-rotation-synthetic`, `batch-rotation-synthetic`, `compare-rotation-synthetic`, `search-rotation-synthetic`, `check-cycles-synthetic`, `batch-game`, `batch-game-built`, `verify-tabular` or `compositions`
- **THEN** the CLI rejects the unknown command before execution and omits it from help

#### Scenario: Authored research remains available
- **WHEN** a caller runs an authored source batch, paired comparison or checkpointed search
- **THEN** the existing seed, budget, exact arithmetic, failure and completion contracts remain in force

#### Scenario: Retained dataset operations
- **WHEN** a caller queries recommended gear or the current build catalog
- **THEN** those operations remain available without historical manual character builds or the retired published-variant CSV
