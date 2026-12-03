## ADDED Requirements

### Requirement: Devilish Gift

The source DSL SHALL allow selecting one of five modeled Devilish Gift techniques through character parameters or a precombat assignment. The selection SHALL remain fixed during the rotation. The ordinary Skill SHALL use the selected technique on the shared Skill cooldown and keep its existing owner after a swap. An earned Sleep In use SHALL execute Morning Tomato. Headless Rider's second strike SHALL require a Normal input within its modeled spin window.

#### Scenario: Swap during Tomato Devil

- **GIVEN** Lacrimosa has selected Tomato Devil
- **WHEN** she activates Skill, then swaps at its early swap window
- **THEN** the incoming ally may act while the remaining missiles are pending
- **AND** Lacrimosa owns the missile damage, energy and Esper Cycle while the dummy receives their Break

#### Scenario: Choose the technique before combat

- **GIVEN** Lacrimosa has a technique in her character parameters
- **WHEN** the script overrides it before the rotation
- **THEN** the rotation uses the assigned technique
- **AND** a later assignment is rejected
