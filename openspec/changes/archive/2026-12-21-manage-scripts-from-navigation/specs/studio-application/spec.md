## MODIFIED Requirements

### Requirement: Recoverable scripts

Studio SHALL autosave local scripts by name and support opening, renaming and duplicating them. Team selection, imports and saving shared scripts SHALL preserve earlier local work.

#### Scenario: Experiment with a different build
- **GIVEN** a modified local draft
- **WHEN** the user loads a team, imports a script or report, saves a shared script or edits a duplicate
- **THEN** the previous source remains available from My scripts after reload when storage succeeds
- **AND** storage failure remains visible without blocking editing or execution

#### Scenario: Browse many teams
- **WHEN** a player views or runs bundled teams without modifying them
- **THEN** My scripts does not accumulate a named entry per team
- **AND** editing or explicitly saving a preview creates a recoverable local script without replacing earlier work

#### Scenario: Manage scripts from navigation
- **WHEN** a player opens My scripts beside Team list
- **THEN** a compact list opens by the button, identifies the current saved script and opens a script in one selection
- **AND** each row offers rename and duplicate actions and eligible scripts allow confirmed deletion

#### Scenario: Clear local scripts
- **WHEN** the player requests Delete all
- **THEN** Studio SHALL ask for confirmation including the number of local scripts and leave them intact on cancellation
- **AND** confirmation clears all saved scripts including the active local script and keeps the library empty after a successful save and reload
- **AND** Studio preserves a team preview or temporary shared draft and otherwise opens a bundled team preview, keeping settings and results intact
