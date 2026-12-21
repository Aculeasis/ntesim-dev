## ADDED Requirements

### Requirement: Playable Team list rotations

Selectable Team list examples SHALL follow the [rotation guidelines](../../../../../../presets/studio/teams.md#writing-team-list-rotations) while retaining the shared comparison profile. These authoring rules apply only to curated examples.

#### Scenario: Repeat a team sequence
- **WHEN** a player follows a curated rotation
- **THEN** the swap order and local decisions can be reproduced from practiced sequences and visible cues
- **AND** the rotation avoids simulation clock scheduling, hidden off-field cooldown or energy checks and repeated micro-waits for precise timing

#### Scenario: Wait for a visible cue
- **WHEN** an active character needs a visible cooldown or stack threshold
- **THEN** the rotation may wait for that cue, including when a Normal would interrupt buildup
