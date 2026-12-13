## ADDED Requirements

### Requirement: Automatic aim for live combat commands

When a live combat command omits its target, the simulator SHALL select the first living dummy in declaration order at admission, after any input delay. Support readiness SHALL use the same selection at query time. Explicit aim and already locked contacts SHALL retain their designated target subject to the owner's targeting rules. Replay SHALL preserve each selection.

#### Scenario: An earlier target dies during a sequence

- **GIVEN** three anonymous dummies and a repeated action with no target parameter
- **WHEN** the first two dummies are defeated before the next press
- **THEN** the next press aims at the third dummy
- **AND** an earlier locked contact on a defeated dummy misses at its own scheduled time

#### Scenario: A switch follows a defeat

- **GIVEN** the first dummy is defeated and the second qualifies for a switch reaction
- **WHEN** the script checks Support readiness and switches without an explicit target in the same state
- **THEN** both operations evaluate the second dummy and the replay preserves the switch aim

#### Scenario: Explicit aim stays bound

- **WHEN** a command explicitly targets a defeated dummy while another survives
- **THEN** automatic aim does not replace the authored selection
- **AND** eligible area recipients still follow the owner's rules
