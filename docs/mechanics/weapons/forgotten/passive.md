# The Forgotten — passive

- Native identity: `weapon:fork_wuhuakuang`.
- Responsibility: this card owns the item's combat passive behavior in the frozen Global package.
- Weapon Quality: `EItemQuality::ITEM_QUALITY_PURPLE`; Group: `ECharacterGroupType::CHARACTER_GROUP_TYPE_ONE`.

## Base stats and scaling

`DT_ForkItemData` binds `upgrade_pack_Fork_rank4_1` and
`Breakthrough_pack_fork_wuhuakuang`. `DT_ForkUpgradeData` and
`DT_ForkBreakthroughData` select additive `DT_ForkModifyData` rows for each
level and stage. At Lv 1, the weapon has 31 Base ATK and 10% Max HP.

| Breakthrough | Level cap | Level ATK at cap | Breakthrough ATK | Total Base ATK at cap | Max HP |
|---|---:|---:|---:|---:|---:|
| 0 | 20 | 108 | 0 | 108 | 10% |
| 1 | 30 | 149 | 21 | 170 | 12.5% |
| 2 | 40 | 189 | 41 | 230 | 15% |
| 3 | 50 | 230 | 62 | 292 | 17.5% |
| 4 | 60 | 270 | 82 | 352 | 20% |
| 5 | 70 | 311 | 103 | 414 | 22.5% |
| 6 | 80 | 351 | 124 | 475 | 25% |

## Refinement scaling

**Passive Name**: Picture Frame

> Increases ATK by <lv>{0}</> when the wearer’s HP is above 50%; increases DEF by <lv>{1}</> when HP is below 50%.

Parameters across refinement ranks T1 to T5 from `DT_ForkUpgradeStarDataTable` and `CT_ForkBuff`:

| Rank | buff_kudangao_Atk | buff_kudangao_Def |
|---|---|---|
| T1 | 20.00% | 20.00% |
| T2 | 24.00% | 24.00% |
| T3 | 28.00% | 28.00% |
| T4 | 32.00% | 32.00% |
| T5 | 36.00% | 36.00% |

## Activation and trigger mechanics

The Global PC 1.4.0 manifest in `bundle-v1/exports.zip` links all five
`Buff_Fork_Dangao{tier}` parent buffs. Each emits its tier's
`GameplayCue.Common.Fork.Kudangao.{tier}` cue and removes both of its child
effects on finish. `Buff_Fork_Dangao_1_{tier}` adds `AtkUp` and
`Buff_Fork_Dangao_2_{tier}` adds `DefUp`. Both children have infinite duration
and a one-stack limit per source. Their `Cau_Fork_Dangao_1` and
`Cau_Fork_Dangao_2` calculators use the wearer's active child class to select
the corresponding `CT_ForkBuff` tier value. The exports leave the cue's HP
condition and update cadence unresolved. The parent has a duration-curve
reference to `buff_haokewu_CD2` with its duration policy omitted, so that
reference alone does not establish a timed proc.

`weapons.forgotten_hp_threshold_v1` models the tooltip's strict thresholds
using the wearer's current HP and effective Max HP at the affected stat read.
Above half adds the equipped tier's ATK% to base ATK and below half adds DEF%
to base DEF. Exact equality grants neither, including when a live Max HP
change places the wearer at half. The same stat read applies to delayed and
off-field packets, ATK-based healing, and opt-in `before_defense` incoming
damage. Externally mitigated incoming events use their authored amount. From
1600 compiled DEF and 1000 base DEF, T1 below half raises DEF to 1800, so
1000 incoming damage from an Lv 80 dummy becomes `1000*1080/(1080+1800)` = 375.

The [continuing script](../../../../examples/forgotten-hp-cycles.nte) uses
legal A0 Haniel/The Forgotten and Iroi builds, six native Normal attacks
(including the two automatic entries),
three authored incoming events and two ordinary native Skill heals. HP,
energy, buffs and cooldowns continue between the two healing cycles.
Independent Rust numbers normalize MaxHP1000 and start HP501: incoming1
reaches equality500, the next1 reaches499, a native heal fills1000, then501
damage returns499 before the second heal restores1000 again. All five
refinements retain the same strict gate.

With compiled/base ATK1000 and native Normal1 ratio.419, initial T1..T5
hits are **502.8/519.56/536.32/553.08/569.84**, versus419 at equality/below.
Iroi's Skill also supplies flat200 team ATK from her base1000 for20s; the
later high-HP T1 hit is `.419*(1000+200+200)` = **586.6**, not
`.419*(1000+200)*1.20` =603.36. The low-HP hit within that team window is
502.8, independent of refinement. The second Skill replaces its old grant;
it does not stack another200. Its live-ATK heal is `.943*1200` =1131.6 before
rounding/clamping, enough to fill this controlled MaxHP.

Native source execution and replay compare all ranks through full reports.
Browser transport parity is checked at the affected integration boundary. Existing independent Rust checks retain DEF-layer
numbers, missing base-DEF provenance rejection, odd/large HP thresholds,
delayed off-field sampling and strict hypothesis acceptance. An incoming DEF
regression exercises the transition from exactly half HP to below half between
two authored contacts. The threshold read and owner action/heal policies
remain disclosed simulator models.

## Complete implementation handoff

- **Formula Zone Placements**:
  - Base ATK contributes to character `base_atk` in the additive stat zone: `base_atk = character_base_atk + weapon_base_atk` (475.0).
  - Secondary stat `HPMaxUp` adds into its corresponding percentage stat zone.
  - The active threshold contributes ATK% or DEF% to its base-stat layer, never a general damage multiplier.
- **Independent Verification Case**:
  - Declared Lv 80 Character with Base ATK 600 equipped with Lv 80 The Forgotten (Base ATK 475.0):
    - Base ATK = 600 + 475.0 = 1075.0.
    - Secondary Stat `HPMaxUp` contributes +25.00% to the baseline stat pool.
    - Passive effect contributions scale with refinement rank T1 through T5 without double-counting base terms.
