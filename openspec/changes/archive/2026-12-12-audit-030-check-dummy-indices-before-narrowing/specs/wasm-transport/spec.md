# Spec Delta

## MODIFIED Requirements

### Requirement: Shared engine agreement

Native, WASM and Worker consumers SHALL preserve equivalent inputs, engine results, typed diagnostics and deterministic causal order. Dummy references SHALL resolve against the declared target count using the full authored index regardless of host integer width.

#### Scenario: Shared source inspection
- **GIVEN** native and WASM inspect the same source with the same content
- **WHEN** their typed responses are compared
- **THEN** ordered party stats, resources and source diagnostic ranges agree

#### Scenario: An out-of-range index would wrap to the first dummy
- **GIVEN** one declared dummy and an incoming source or dummy observation target equal to 4294967296
- **WHEN** the same source is compiled on native and WASM
- **THEN** both reject the reference as an unknown target with the same diagnostic range and no executable artifact
- **AND** evaluating an expression with the same value or using the canonical identifier t4294967296 also yields an unknown target

#### Scenario: A valid zero index
- **GIVEN** one declared dummy
- **WHEN** an incoming source or dummy observation target uses numeric zero or t0
- **THEN** both hosts bind the event to the first dummy
