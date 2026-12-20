# Spec Delta

## ADDED Requirements

### Requirement: Shinku idle time across switches

[Menacing Gaze](../../../../../../docs/mechanics/characters/shinku/action-damage.md#combat-state-and-effects) SHALL count idle World time from combat start or Shinku's latest qualifying attack across switches. Without A3, leaving the field SHALL clear activation and stacks. Entry SHALL skip all missed grants and preserve the modeled periodic phase.

#### Scenario: First entry after several ticks
- **GIVEN** A0 Shinku starts off field and remains idle
- **WHEN** she enters after 4.75 World seconds
- **THEN** Menacing Gaze is active with zero stacks
- **AND** she gains one stack at 5 World seconds if she remains on field and idle

#### Scenario: Return during the idle delay
- **WHEN** A0 Shinku leaves and returns 1.5 World seconds after attacking
- **THEN** with no further attacks she activates Menacing Gaze after another 0.5 World seconds and gains her first stack one second later

#### Scenario: Off-field growth with A3
- **WHEN** Shinku with A3 remains idle off field for the first four World seconds
- **THEN** she holds two stacks on entry
