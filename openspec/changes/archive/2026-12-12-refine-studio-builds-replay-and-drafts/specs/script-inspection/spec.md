## ADDED Requirements

### Requirement: Character weapon choices

The engine SHALL supply Studio with weapon ranks and eligibility for one slot from typed definitions and the script's validated action requirements without executing the rotation.

#### Scenario: An actor uses a weapon action
- **WHEN** a character has an authored arc input, including a conditional input
- **THEN** the choices contain only matching group weapons supporting that input and indicate that the weapon cannot be removed
- **AND** other characters do not inherit that restriction from the actor

#### Scenario: No weapon input
- **WHEN** a character has no arc input
- **THEN** the choices allow unequipping and include all weapons of the matching group with their S, A or B ranks
