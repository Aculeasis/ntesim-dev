## ADDED Requirements

### Requirement: Compact run history
Studio SHALL offer a separate Compare tab with two searchable history selectors. It SHALL retain completed eligible local runs in bounded compressed browser storage, including executed scripts, paired measurements and contribution summaries without full replay details. A baseline can be pinned from Results or Compare. A manual selection of B SHALL suspend following the latest completed run.

#### Scenario: Iterate on an existing baseline
- **WHEN** another complete run finishes after a baseline was pinned
- **THEN** A remains pinned and an automatically following B shows the new run
- **AND** selecting an older run or swapping sides leaves the editor and Replay unchanged

#### Scenario: Review earlier work
- **WHEN** Studio reloads with persistent storage available
- **THEN** the user can reopen saved comparisons, inspect executed script differences and remove stored history

#### Scenario: History cannot be saved
- **WHEN** browser storage is unavailable
- **THEN** Studio reports the limitation and allows comparison within the session

### Requirement: Paired Studio measurements
Studio SHALL compare only complete, modeled runs with defined relative DPS, matching engine and scenario context and identical seed sequences. It SHALL present B minus A with signed changes, per-seed distributions, ties, character metrics and filterable full and compact source rows without repeating simulation.

#### Scenario: Comparable runs
- **WHEN** A and B have identical conditions and seeds and different builds or rotations
- **THEN** the report shows both measurements, their difference, percentages where defined, and signed contributions by character and source
- **AND** Victory comparisons show actual relative durations

#### Scenario: Invalid comparison
- **WHEN** either run is incomplete, unsupported, corrupt or incompatible
- **THEN** Studio does not report a successful comparison for the pair
