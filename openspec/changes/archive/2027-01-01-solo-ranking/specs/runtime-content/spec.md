## MODIFIED Requirements

### Requirement: Console planning for script authors

The [planner](../../../../../../docs/RUNBOOK.md#console-planning) SHALL deterministically fill the board with all four cartridge shapes by default or two on request, maximizing matching modules then Type II modules. Show placement, specialization and exact additions apart from set effects. Reject invalid inputs or layouts. Leave scripts and simulation unchanged. [Recipes](../../../../../../presets/studio/teams.md#console-substats) SHALL count three useful lines per S cartridge and two per module with no cap.

#### Scenario: Type III specialization with two required Type IV modules
- **WHEN** an author plans Haniel with Shadow Creed
- **THEN** the layout contains both required Type IV shapes and two Type III modules
- **AND** specialization contributes 20% ATK
- **AND** the support recipe gives 17 useful lines across the cartridge and seven modules

#### Scenario: Type II specialization and explicit additions
- **WHEN** an author plans Nanally with Lost Radiance
- **THEN** the five Type II modules contribute 30% critical rate alongside 420 flat ATK and 5600 HP
- **AND** the crit recipe gives 19 useful lines across the cartridge and eight modules, adding 30% critical rate, 60% critical damage and 10% general damage

#### Scenario: Plan a partial set
- **WHEN** requesting a two-piece console layout
- **THEN** fit two distinct required shapes and maximize matching modules on the filled board without combining sets
