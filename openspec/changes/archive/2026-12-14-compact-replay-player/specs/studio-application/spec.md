## ADDED Requirements

### Requirement: Replay player placement
Studio SHALL present compact inline playback controls by default and offer a toggle immediately after Load sample for a single floating player in the bottom right of Replay. The preference SHALL persist locally when browser storage is available and leave scripts and simulation results unchanged.

#### Scenario: Inspect events while playing
- **WHEN** a user switches to floating playback and scrolls the event log
- **THEN** the controls remain within the viewport and the inline controls disappear
- **AND** play, pause, restart, event stepping, seeking, speed, both clocks, time selection and sample loading remain available
- **AND** leaving Replay hides the player

#### Scenario: Return to inline playback
- **WHEN** the user disables floating playback
- **THEN** the controls return above the replay with the same cursor, speed, time basis and sample
- **AND** the wide layout has one row of controls above a full-width seek bar
