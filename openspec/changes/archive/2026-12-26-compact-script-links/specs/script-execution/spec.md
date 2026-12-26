# Spec Delta

## MODIFIED Requirements

### Requirement: Live branch evaluation

Script conditions and read-only queries SHALL evaluate against each trial's current state without consulting future random draws. Evaluating [`==` or `!=`](../../../../../../docs/NTE_DSL.md#variables-and-operators) with a text operand SHALL produce a diagnostic at the operator. Short-circuited operands remain unevaluated.

#### Scenario: Resource changes before branch
- **GIVEN** an earlier action changes an owner resource
- **WHEN** a later condition queries that resource
- **THEN** the condition uses the updated live value

#### Scenario: Quoted values in a comparison
- **WHEN** evaluation reaches equality or inequality with quoted text on either side
- **THEN** report the unsupported comparison without taking a branch
- **AND** keep quoted action selections available in their designated fields
