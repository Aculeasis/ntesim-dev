## ADDED Requirements

### Requirement: Independent Replay panel visibility

Studio SHALL provide separate upper-right collapse controls for the party and targets, Rotation, Combat state and Combat event log. Expanded panels SHALL retain their content layout. Studio SHALL remember each choice locally across runs and reloads when browser storage is available.

#### Scenario: Focus on one part of playback
- **WHEN** a user activates the minus on any expanded panel
- **THEN** only a narrow labeled strip with a plus remains for that panel and its contents stop rendering
- **AND** other panels and the floating player remain usable, even when every panel is collapsed

#### Scenario: Restore a panel
- **WHEN** a user activates the plus after moving the playback cursor
- **THEN** that panel opens at the current cursor without changing the sample or playback position

#### Scenario: Storage is unavailable
- **WHEN** Studio cannot access the saved choices
- **THEN** panels start expanded and their controls still work in the current view
