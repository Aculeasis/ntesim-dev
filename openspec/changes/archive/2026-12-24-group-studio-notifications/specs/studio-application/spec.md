## MODIFIED Requirements

### Requirement: Rotation warning strip

Studio SHALL expose strict admission in settings and show draft differences, rotation warnings and [CRIT information](../../../../../specs/script-execution/spec.md#requirement-relaxed-critical-chance) in one strip below progress. Count categories, summarizing a lone category. Group rows by type and character. List warnings first with affected iterations, time lost, skipped actions and bounded line samples tied to the executed source. Use yellow for warnings and green for information.

#### Scenario: Excess CRIT Rate
- **WHEN** several characters exceed the cap
- **THEN** one green heading covers all of them, each with its own hit counts and share, damage share and minimum, mean and maximum excess

#### Scenario: Edit after a run with warnings
- **WHEN** a draft diverges from a completed run with rotation warnings
- **THEN** the progress remains visible across views and expanding the strip shows the original run's warnings

#### Scenario: Clean run
- **WHEN** the current script completes without notifications
- **THEN** the strip is absent

#### Scenario: Mixed results
- **WHEN** one warning category and two characters above the cap occur together
- **THEN** one yellow disclosure shows two notifications
