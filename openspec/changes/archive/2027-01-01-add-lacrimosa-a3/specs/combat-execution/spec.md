## ADDED Requirements

### Requirement: Lacrimosa A3 Nightmare detonation
On the last hit of either fifth Normal stage with A3, combat SHALL apply the [modeled Nightmare detonation](../../../../../../docs/mechanics/characters/lacrimosa/nightmare-damage-and-duration.md#a3-detonation) per surviving recipient. Include the finisher stack up to the cap, resolve one full duration of separate ticks immediately and consume those stacks and their pending ticks. Each tick SHALL follow normal Nightmare damage, crit, equipment and A5 rules in combat and replay.

#### Scenario: Ranged finisher after Morning Tomato
- **GIVEN** five Nightmare stacks and A3 without A4
- **WHEN** the ranged finisher connects after Morning Tomato
- **THEN** three six-stack Nightmare ticks resolve at the finisher time
- **AND** a later application starts a fresh tick schedule

#### Scenario: Melee finisher with extended Nightmare
- **GIVEN** A3, A4 and A5 and two targets at the stack cap
- **WHEN** the final melee hit connects and both targets survive
- **THEN** each takes six separate ten-stack ticks with individual MaxHP reductions
- **AND** their damage contributes to the same recovery window without further ticks from those stacks
