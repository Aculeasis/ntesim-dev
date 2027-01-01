# Runtime content and authored builds

## Purpose

Bind authored builds to [typed Rust constants](../../../docs/ARCHITECTURE.md#content-ownership). Mechanics cards define [characters](../../../docs/mechanics/characters/README.md), [weapons](../../../docs/mechanics/weapons/README.md) and [sets](../../../docs/mechanics/sets/README.md). [Combat execution](../combat-execution/spec.md) governs admission, delivery and settlement.

## Requirements

### Requirement: Consumed typed constants

Runtime constants SHALL retain only fields consumed by simulation with independent numeric or causal checks. Preserve exact units, missing versus explicit zero, refinement and skill coordinates, recipients and clocks. Keep raw acquisitions outside tracked runtime catalogs. Use JSON for transport and export.

#### Scenario: Unused acquisition field
- **GIVEN** a source export contains an unused field alongside a required coefficient
- **WHEN** content is bound for runtime use
- **THEN** only the consumed coefficient is retained in typed runtime content

### Requirement: Authored console stats

Console stats SHALL enter through authored `add stats` declarations, while declared two-piece and four-piece set effects apply automatically without duplicating static bonuses.

#### Scenario: Declared set and additive stats
- **GIVEN** a script declares a qualifying set count and explicit console stats
- **WHEN** its build is compiled
- **THEN** the set effect and authored additions are each included once without automatic console specialization or geometry

### Requirement: Authored flat intensity contributions

Authored `ci` and `bi` additions SHALL contribute exact flat Cycle Intensity and Break Intensity points respectively. Repeated contributions SHALL sum without replacing innate or equipment bonuses, and shared build projections SHALL preserve these values through execution and inspection.

#### Scenario: Preserve independent intensity zones
- **WHEN** a script adds fractional Cycle and Break Intensity in multiple declarations
- **THEN** each intensity equals its baseline plus its exact authored sum
- **AND** neither addition changes ATK or general damage bonus or silently becomes zero
- **AND** native and WASM execution use the same projected intensity values

### Requirement: Released content identity

The data catalog, simulation, research tools and Studio SHALL agree on the released roster, canonical IDs, script names, compatible equipment, progression and supported actions. Localized display names, portraits and energy labels SHALL resolve to the same content as native execution.

#### Scenario: Enumerate teams
- **WHEN** Studio Team list and authored source resolve released party members
- **THEN** they use the same canonical registry without requiring an unordered composition inventory or published-variant CSV

#### Scenario: Inspect and execute a build
- **GIVEN** a character with a compatible weapon and a supported action
- **WHEN** Studio and native execution resolve the same script
- **THEN** both select the same actor, action and equipment coordinates
- **AND** the reported source of each energy grant resolves to its catalog label

### Requirement: Equipment progression and inputs

Weapon projection SHALL use the equipped instance's level, breakthrough and refinement. Each wearer SHALL retain its own authored weapon inputs throughout the run. Execution SHALL diagnose a missing required value when reached and mark the run incomplete.

#### Scenario: Independent weapons of the same type
- **GIVEN** two compatible wearers equip the same weapon with different refinements and fixed inputs
- **WHEN** their combat resources change
- **THEN** each keeps the base and secondary stats at its selected progression and the passive at its own refinement and input value

#### Scenario: Omitted and explicit zero
- **WHEN** a passive requires a fixed quantity for which zero is legal
- **THEN** an authored zero participates in the calculation and an omitted quantity produces the missing-input diagnostic when evaluated

### Requirement: Character selection and progression gates

A supported build SHALL initialize its native effects from party membership, breakthrough, selected awakenings and resonance thresholds. A specific awakening SHALL require the selected node. Count-based unlocks SHALL use the number of selected nodes regardless of selection order.

#### Scenario: A nonconsecutive selection
- **GIVEN** a character with four selected nodes that omit node four
- **WHEN** the build is projected
- **THEN** its three-selection resonance applies and the node-four effect remains locked
- **AND** only talents listed by the resonance receive its level bonus

#### Scenario: Passive before the first owner action
- **GIVEN** an eligible party passive that observes an ally or target
- **WHEN** its trigger occurs while the owner is off field and has issued no input
- **THEN** the passive observes the event without a manual model declaration
- **AND** effects requiring the owner on field remain inactive

### Requirement: Source-based team contributions

A contribution defined as a fraction of source base ATK SHALL use the source's character and weapon base ATK. It SHALL exclude flat console additions, percentage buffs and recipient stats. Each independent contribution SHALL affect only its eligible recipients for its actual lifetime.

#### Scenario: Ordinary and awakened grants overlap
- **GIVEN** a source with 1,000 base ATK grants two independent 30% contributions to other living teammates
- **WHEN** both effects are live
- **THEN** each eligible teammate gains 600 ATK and the source gains none
- **AND** refreshing one contribution adds no duplicate and preserves the other's deadline
- **AND** damage and observations use the effective stat for each recipient

### Requirement: Equipment effect eligibility

Equipment effects SHALL distinguish cast admission from delivered hits, the wearer from other damage owners, and action identity from additional damage tags. Each effect SHALL use its specified counting unit, acquisition gate, cap and refresh policy.

#### Scenario: A tagged hit creates stacks after settlement
- **GIVEN** a weapon such as [Dotted Horizon](../../../docs/mechanics/weapons/dotted-horizon/passive.md) that counts each recipient with positive HP loss and buffs the wearer's summon damage
- **WHEN** one qualifying hit damages two targets and misses a third
- **THEN** the hit uses the previous bonus and grants two stacks subject to the cap
- **AND** subsequent eligible damage retains its original action and source even when it also counts as summon damage
- **AND** creating a summon or delivering an ally's damage grants no wearer stacks

#### Scenario: A counter advances per packet
- **GIVEN** an admitted cast arms a counter that counts qualifying follow-up packets
- **WHEN** one packet hits two targets and a second packet hits at the same timestamp
- **THEN** the counter advances twice and refreshes the effect only after the threshold packet settles
- **AND** a replacement cast starts a new count while a rejected cast leaves the count unchanged

#### Scenario: Separate effect windows
- **GIVEN** two active weapon effects with independent World deadlines
- **WHEN** a qualifying wearer action refreshes only one effect at its stack cap
- **THEN** that effect retains its cap and receives its configured new deadline
- **AND** the other effect ends at its original deadline

#### Scenario: Mental damage activates a wearer bonus
- **GIVEN** a Solid wearer with [e8=Q#](../../../docs/mechanics/weapons/e8-q/passive.md) at refinement 1
- **WHEN** the wearer deals ordinary Psyche damage followed by Mental damage
- **THEN** each hit gains its matching 16% damage bonus once and only the Mental hit activates 48% CRIT DMG after settlement
- **AND** subsequent Mental damage by that wearer refreshes the single 25 World second effect while an ally's damage leaves it unchanged

### Requirement: Zero avatar selection
The [character declaration](../../../docs/NTE_DSL.md) SHALL accept one optional `gender=male` or `gender=female` for Zero only. Both variants SHALL use the same party identity, commands, progression and passives. Each run SHALL retain the selected [Zero action profile](../../../docs/mechanics/characters/zero/action-damage.md) through swaps and replay.

#### Scenario: Omitted gender
- **WHEN** Zero runs a rotation without a gender field
- **THEN** the male packets, resources and input timing match explicit male selection

#### Scenario: Female chain and support
- **WHEN** female Zero performs an uninterrupted grounded five-stage chain followed by a fresh Normal and later enters via QTE
- **THEN** ten contacts precede the fresh Normal contact, including both spawned hits from stage two
- **AND** follow-up gates and QTE damage, gauge and charge use the female profile

#### Scenario: Invalid selection
- **WHEN** a script repeats gender, supplies an unknown value, assigns it to another character or declares both avatars
- **THEN** compilation rejects the build

### Requirement: Console planning for script authors

The [planner](../../../docs/RUNBOOK.md#console-planning) SHALL deterministically fill the board with all four cartridge shapes by default or two on request, maximizing matching modules then Type II modules. Show placement, specialization and exact additions apart from set effects. Reject invalid inputs or layouts. Leave scripts and simulation unchanged. [Recipes](../../../presets/studio/teams.md#console-substats) SHALL count three useful lines per S cartridge and two per module with no cap.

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
