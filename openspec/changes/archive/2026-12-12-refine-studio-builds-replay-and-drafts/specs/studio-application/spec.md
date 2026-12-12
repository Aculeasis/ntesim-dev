## MODIFIED Requirements

### Requirement: Interactive builds and diagnostic context

Simulator SHALL allow level, awakening nodes, purchased skills, QTE, weapon, refinement and cartridge edits from cards, expose portrait details and link contextual help to the bundled reference.

#### Scenario: Review and change a build
- **WHEN** the user applies a valid build change
- **THEN** the editor and card reflect the same source while executed results retain their original identity

#### Scenario: Fix an invalid script
- **WHEN** a source diagnostic blocks Run
- **THEN** Studio marks the source location, provides nearby feedback and navigation from the run controls, and labels any retained last valid cards as outdated and read-only

#### Scenario: Choose compatible equipment and investments
- **WHEN** a player opens the build editor
- **THEN** levels and caps stop at 80, level arrows move by ten, purchased abilities stop at 10 and refinement stops at 5
- **AND** set choices offer two or four pieces, both equipment menus show icons and only compatible weapons appear under their S, A or B ranks

### Requirement: Focused Replay inspection

Replay SHALL support zoom, interval selection, action labels and filters including hiding normal attacks, and exact inspection of densely packed actions in lanes bounded by default.

#### Scenario: Debug a long rotation
- **WHEN** the user examines an interval, filters actions and selects an event
- **THEN** the playback state reflects that event and the original event sequence remains available for stepping

#### Scenario: Investigate an aggregate timeline bucket
- **WHEN** the user activates a damage timeline location
- **THEN** Replay opens at the corresponding absolute time within a delivered trial, showing seed and event context and respecting the trial endpoint

#### Scenario: Inspect crowded inputs
- **WHEN** a player opens a numbered marker
- **THEN** a nonmodal popover next to the marker identifies each action by its legend symbol and selects the exact event
- **AND** the player can disable grouping to show individual actions on additional rows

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
