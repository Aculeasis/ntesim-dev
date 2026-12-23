## ADDED Requirements

### Requirement: Console planning for script authors

The [native planner](../../../../../../docs/RUNBOOK.md#console-planning) SHALL find a deterministic full layout on the selected character's console with all four cartridge shapes, maximizing matching modules and then Type II fillers. It SHALL show the placement, specialization and exact authored additions separately from automatic set effects. Reject unknown inputs and impossible layouts. Planning leaves scripts and simulation unchanged.

#### Scenario: Type III specialization with two required Type IV modules
- **WHEN** an author plans Haniel with Shadow Creed
- **THEN** the layout contains both required Type IV shapes and two Type III modules
- **AND** specialization contributes 20% ATK

#### Scenario: Type II specialization and explicit additions
- **WHEN** an author plans Nanally with Lost Radiance
- **THEN** the five Type II modules contribute 30% critical rate alongside 420 flat ATK and 5600 HP
- **AND** optional [comparison lines](../../../../../../presets/studio/teams.md#console-substats) follow the actual module counts
