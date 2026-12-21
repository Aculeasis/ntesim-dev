## ADDED Requirements

### Requirement: Rotation warning aggregation

Native and browser reports SHALL retain warning summaries for the delivered trials, grouping by cause and character with affected trial counts, total wait, skips and up to five distinct source lines per character and cause.

#### Scenario: Two hits in one trial
- **WHEN** two Skill cooldown waits occur in only one of ten completed trials
- **THEN** the combined report counts one affected trial and includes both waits even after resume
