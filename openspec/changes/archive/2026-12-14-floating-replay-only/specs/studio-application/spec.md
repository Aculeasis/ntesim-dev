## REMOVED Requirements

### Requirement: Replay player placement
**Reason**: Replay now has one player and no selectable placement.
**Migration**: Use the floating controls directly. Previously saved placement values have no effect.

## ADDED Requirements

### Requirement: Floating replay player
Studio SHALL present exactly one compact player fixed to the bottom right of Replay, with no inline player or placement setting.

#### Scenario: Inspect events while playing
- **WHEN** a user opens Replay and scrolls the event log
- **THEN** the controls remain within the viewport and the last event can scroll above them
- **AND** play, pause, restart, event stepping, seeking, speed, both clocks, time selection and sample loading remain available
- **AND** leaving Replay hides the player

#### Scenario: Return to Replay
- **WHEN** the user returns to Replay for the same run
- **THEN** the floating player retains the cursor, speed, time basis and sample
