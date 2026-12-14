## ADDED Requirements

### Requirement: Replay inspection and readable character stats

Studio SHALL keep Combat playback controls, rotation lanes and event stepping intact and provide readable state and event inspection below playback in the Studio theme. Studio SHALL omit technical sample preparation, CSV, raw state, build contribution and exact build panels from this workflow.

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
