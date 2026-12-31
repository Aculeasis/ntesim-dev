## ADDED Requirements

### Requirement: Authored packet damage bonuses

The shared build compiler SHALL accept nonnegative exact `attack_dmg%`, `skill_dmg%`, `burst_dmg%` and `summon_dmg%` additions in `add stats`. Repeated keys SHALL sum. Applicable packet bonuses SHALL add to the ordinary damage-bonus zone without changing unrelated packets.

#### Scenario: Skill summon bonuses compose
- **GIVEN** an owner has 20% general, 30% matching-element, 40% Skill and 15% Summon bonuses
- **WHEN** a packet classified as both Skill and Summon deals ordinary damage
- **THEN** its damage-bonus multiplier is 2.05
- **AND** a nonsummon Basic Attack receives neither the Skill nor Summon additions

#### Scenario: Classification survives delayed delivery
- **WHEN** a summon created by an Ultimate delivers a Basic Attack packet after field exit
- **THEN** Attack and Summon additions apply but Burst additions do not

### Requirement: Authored resistance penetration overrides

The shared build compiler SHALL accept exact nonnegative `resist_pen%` and `anima_pen%`, `chaos_pen%`, `cosmos_pen%`, `incantation_pen%`, `lakshana_pen%`, `psyche_pen%`, `mental_pen%` additions. A channel override SHALL replace the common authored value for that channel. Missing overrides SHALL inherit the common value, including for Mental. Existing independent effects SHALL remain additive.

#### Scenario: Explicit zero differs from omission
- **GIVEN** authored common penetration is 25%, Chaos penetration is 40% and Mental penetration is explicitly zero
- **WHEN** the build is inspected, serialized, edited or executed through native or WASM
- **THEN** authored penetration is 40% for Chaos, zero for Mental and 25% for the other channels
- **AND** clearing the Mental override restores its inheritance of 25%

#### Scenario: Repeated contributions preserve exact units
- **WHEN** repeated additions contribute `chaos_pen%=1/10` and `chaos_pen%=1/20`
- **THEN** the authored Chaos override is exactly 3/20 independently of the common authored value
