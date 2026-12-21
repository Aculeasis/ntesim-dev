## ADDED Requirements

### Requirement: Rotation warning strip

Studio SHALL expose strict admission in script settings and show draft differences and rotation warnings in a single yellow strip below progress. Only rotation warnings SHALL enable a double-chevron disclosure. Expanded details SHALL group by cause with character, affected iterations, time lost, skipped actions and bounded line samples tied to the executed source.

#### Scenario: Edit after a run with warnings
- **WHEN** a draft diverges from a completed run with rotation warnings
- **THEN** the progress remains visible across views and expanding the strip shows the original run's warnings

#### Scenario: Clean run
- **WHEN** the current script completes without warnings
- **THEN** the strip is absent
