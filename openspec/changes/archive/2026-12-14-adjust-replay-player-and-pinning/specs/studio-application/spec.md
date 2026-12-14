## MODIFIED Requirements

### Requirement: Replay inspection and readable character stats

Studio SHALL keep Combat playback controls, rotation lanes and event stepping intact and provide readable state and event inspection below playback in the Studio theme. Studio SHALL omit technical sample preparation, CSV, raw state, build contribution and exact build panels from this workflow.

Combat state SHALL follow the active character by default and let the user pin one character or target until they release it or select another row.

#### Scenario: Pin and release a row
- **WHEN** the user activates a character or target row
- **THEN** a border identifies the pinned row and its details follow the current frame through character switches
- **AND** activating the same row removes the border and immediately resumes following the active character

#### Scenario: Inspect a combat frame
- **WHEN** the user inspects an event or seeks through combat
- **THEN** the party and targets show the corresponding recorded frame, including initial Cycle when its ledger is inactive, distinct personal resources and active shields alongside HP
- **AND** selecting a row reveals applicable stats, active effects and recorded timers without a nested state scrollbar or raw rational text
- **AND** unavailable observations do not imply zero balances or readiness

#### Scenario: Inspect a log entry
- **WHEN** the user selects a log event
- **THEN** playback pauses at that entry, its readable details persist and can be copied
- **AND** a linked source location opens the original executed script, independent of draft edits
- **AND** search and actor and event filters remain available

#### Scenario: Inspect a build
- **WHEN** the user opens a character or edits a build in Simulator
- **THEN** formatted stats, changes and unmodeled warnings remain visible without contribution tables, raw exact tooltips or serialized initial state

### Requirement: Floating replay player
Studio SHALL present exactly one compact player fixed to a bottom corner of Replay. It SHALL start on the right by default and remember the chosen side when browser storage is available.

#### Scenario: Move the player
- **WHEN** the user activates the side button immediately before Load
- **THEN** the player switches between the left and right edges without interrupting playback or changing the sample
- **AND** the button still works when storage is unavailable

#### Scenario: Inspect events while playing
- **WHEN** a user opens Replay and scrolls the event log
- **THEN** the controls remain within the viewport and the last event can scroll above them
- **AND** play, pause, restart, event stepping, seeking, speed, both clocks, time selection and sample loading remain available
- **AND** leaving Replay hides the player

#### Scenario: Return to Replay
- **WHEN** the user returns to Replay for the same run
- **THEN** the floating player retains the cursor, speed, time basis and sample
