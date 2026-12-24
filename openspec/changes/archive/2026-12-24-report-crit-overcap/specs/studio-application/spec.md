## MODIFIED Requirements

### Requirement: Rotation warning strip

Studio SHALL expose strict admission in settings and show draft differences, rotation warnings and [CRIT information](../script-execution/spec.md#requirement-relaxed-critical-chance) in one strip below progress. Summarize one notification or show the total count for several. Show warnings first, grouped by cause with character, affected iterations, time lost, skipped actions and bounded line samples tied to the executed source. Use yellow with warnings and green for information alone.

#### Scenario: Excess CRIT Rate
- **WHEN** a character exceeds the cap
- **THEN** one green entry shows hit counts and share, damage share and minimum, mean and maximum excess

#### Scenario: Edit after a run with warnings
- **WHEN** a draft diverges from a completed run with rotation warnings
- **THEN** the progress remains visible across views and expanding the strip shows the original run's warnings

#### Scenario: Clean run
- **WHEN** the current script completes without notifications
- **THEN** the strip is absent

#### Scenario: Mixed results
- **WHEN** one warning category and two characters above the cap occur together
- **THEN** one yellow disclosure shows three notifications
