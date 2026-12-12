## MODIFIED Requirements

### Requirement: Character weapon choices

The engine SHALL supply Studio with weapon ranks and eligibility for one slot from typed character and weapon definitions independently of the rotation.

#### Scenario: An actor uses a weapon action
- **WHEN** a character has an authored arc input, including a conditional input
- **THEN** the choices contain all weapons in the character's group, including those without arc support, and allow unequipping

#### Scenario: No weapon input
- **WHEN** a character has no arc input
- **THEN** the choices allow unequipping and include all weapons of the matching group with their S, A or B ranks
