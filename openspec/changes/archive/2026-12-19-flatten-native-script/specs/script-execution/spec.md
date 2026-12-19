## ADDED Requirements

### Requirement: Concrete native rotation export

Native `flatten-script` SHALL produce a standalone [DSL script](../../../../../../docs/NTE_DSL.md) for the selected seed, defaulting to the authored seed. Output SHALL contain exact configuration values, concrete player inputs and parameters, waits, delays and manual state writes without variables, branches or loops. Counts such as `attack:N` are permitted. Automatic combat effects SHALL remain engine-generated.

#### Scenario: Expand a live rotation
- **GIVEN** a script uses constants, nested loops, live conditions, counted actions, computed holds and resource writes
- **WHEN** it is flattened with an explicit seed
- **THEN** the output declares that seed and one iteration and contains only the reached concrete rotation
- **AND** builds, targets, starting activation and scenario events remain sufficient to run it independently

#### Scenario: Preserve input timing
- **GIVEN** observations or live choices delay an input beyond its earliest transition, with implicit switching and nonzero input delays
- **WHEN** the execution is flattened
- **THEN** the output reproduces the actual inputs and absolute microsecond timestamps, including holds, aim, supported windows and switch presses
- **AND** waits, cinematics, Time Stop and the final settlement boundary retain their combat behavior

### Requirement: Verify a flattened rotation before publication

Flattening SHALL recompile and execute its final output with the same seed, engine, content and limits before creating a new destination file. Verification SHALL compare concrete combat commands and parameters, causal combat receipts, RNG outcomes, final state and termination rather than only DPS. Source coordinates, source identity and input-time classification need not match. Existing files SHALL NOT be overwritten.

#### Scenario: Verified success
- **WHEN** the generated script reproduces the original successful run
- **THEN** the command creates the `.nte` file and reports verified success
- **AND** verification and formatting add no recording to ordinary compact simulation

#### Scenario: Reproduce a rejected input
- **GIVEN** the original run has a recorded failed input admission
- **WHEN** its flattened rotation reproduces the prefix and the same rejection at the same combat time
- **THEN** the command can create a verified failure reproducer without reporting the simulation as successful

#### Scenario: Unrepresentable source failure or verification mismatch
- **WHEN** a source-only failure cannot be represented without its removed control flow, or the generated run differs
- **THEN** the command reports an explicit failure and does not create a purportedly verified output

#### Scenario: Existing destination
- **WHEN** the output path already exists
- **THEN** flattening refuses to replace its contents
