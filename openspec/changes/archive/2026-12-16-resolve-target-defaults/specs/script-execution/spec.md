## ADDED Requirements

### Requirement: Dummy target declaration defaults

Each [target](../../../../../../docs/NTE_DSL.md#targets) SHALL declare DEF or level. An omitted DEF SHALL use `600 + 6 × level`. An omitted level SHALL remain 80 when DEF is explicit. Control immunity SHALL default to the boss flag, which defaults to false. A Break profile SHALL require an initial gauge and duration and default its positive maximum to the exact initial gauge. Explicit values SHALL take precedence.

#### Scenario: Full gauge on a boss
- **WHEN** a script declares `target hp=100 lvl=70 resist%=0 boss=true break_gauge=2/3 broken_duration=3s;`
- **THEN** the target has 1020 DEF, control immunity and a full gauge of 2/3

#### Scenario: Explicit overrides
- **WHEN** a level 80 boss declares `def=0 control_immune=false break_gauge=15 max_break_gauge=30 broken_duration=3s`
- **THEN** the boss has zero DEF, accepts control and starts with half its gauge

#### Scenario: Missing defense inputs
- **WHEN** a script declares `target hp=100 resist%=0;`
- **THEN** configuration fails with a diagnostic requiring `def` or `lvl`

#### Scenario: Zero starting gauge
- **WHEN** a script declares a zero initial gauge and a positive duration without a maximum
- **THEN** configuration fails because the resulting capacity is zero
