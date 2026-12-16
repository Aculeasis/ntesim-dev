# Spec Delta

## ADDED Requirements

### Requirement: Explicit swaps require a different character

A live [swap](../../../../../../docs/NTE_DSL.md#aim-and-switching) to the character already on field at admission SHALL fail the run at that press. The failure SHALL identify the source location, action, combat time and cause. Replay SHALL reproduce the rejection.

#### Scenario: A loop repeats a successful switch
- **GIVEN** Akane enters on the first input and the loop repeats `akane swap` with a 200 ms swap delay and no other elapsed time
- **WHEN** the second input reaches admission at 200,000 µs
- **THEN** the run fails at that occurrence because Akane is already on field
- **AND** no further iteration or switch effect occurs

#### Scenario: The starting character is selected
- **WHEN** the first input selects the starting character with an explicit swap at 0 µs
- **THEN** the run fails at 0 µs

#### Scenario: A guard skips the redundant switch
- **GIVEN** Akane is active
- **WHEN** the script reaches `if !.akane.onfield { akane swap; }` followed by an eligible attack
- **THEN** the attack proceeds without a switch or swap delay
