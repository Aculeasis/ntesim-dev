## ADDED Requirements

### Requirement: Sequential contacts in source actions

Live scripts and replay SHALL resolve each modeled sequential contact at its [owner timing](../../../../../../docs/mechanics/shared/action-timing.md), evaluating hit effects against the state reached at delivery. Simultaneous emissions and recipients SHALL retain their shared deadline and deterministic order.

#### Scenario: An Ultimate cuts a Skill between hits
- **GIVEN** Shinku has enough Defiant Spirit to use her Ultimate
- **WHEN** she uses it 200 ms into an ordinary Skill
- **THEN** only the first Skill hit and its effects settle
- **AND** replay preserves the same result

#### Scenario: A Skill continues after a redirect
- **WHEN** Shinku switches out immediately after committing her ordinary Skill against two surviving targets
- **THEN** both receive the three contacts at matching deadlines across targets
- **AND** each contact grants at most one share of personal energy
