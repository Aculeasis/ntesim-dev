## ADDED Requirements

### Requirement: Retired research operations are unavailable

WASM direct transport and invoke SHALL reject `simulate_rotation`, `run_batch`, `verify_tabular` and `enumerate_compositions` as unsupported. JavaScript adapters SHALL omit their convenience methods and Worker SHALL reject their former commands. Retained source trials, structured game/program execution and exact transport SHALL remain available.

#### Scenario: A legacy dynamic operation
- **WHEN** a caller sends a retired action through direct binary/JSON transport, byte transport or invoke
- **THEN** it receives an unsupported-action error rather than an alias, placeholder result or successful empty report

#### Scenario: A legacy Worker command
- **WHEN** a caller sends `SIMULATE_ROTATION`, `RUN_BATCH`, `VERIFY_TABULAR` or `ENUMERATE_COMPOSITIONS`
- **THEN** Worker responds with an unsupported-request error

#### Scenario: Retained source and game transport
- **WHEN** native and WASM execute equivalent authored source or retained structured game inputs
- **THEN** complete reports preserve exact arithmetic, integer precision and causal ordering under the shared engine contract
