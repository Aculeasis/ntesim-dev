# Cosmos Daze, Wild Reverie — passive

- Native identity: `weapon:fork_bopu`.
- Responsibility: this card owns the item's combat passive behavior in the frozen Global package.
- Weapon Quality: `EItemQuality::ITEM_QUALITY_PURPLE`; Group: `ECharacterGroupType::CHARACTER_GROUP_TYPE_FOUR`.

## Base stats and scaling

The localized `DT_ForkItemData` row binds `upgrade_pack_Fork_rank4_1` and
`Breakthrough_pack_fork_bopu`. The PC_140 / logic 566459 tables link these packs
to the `Fork_rank4_1` level rows and `fork_bopu_rank4` breakthrough rows in
`DT_ForkModifyData`. Lv 1 starts at 31 base ATK and 10% ATK. The table shows
each breakthrough stage at its level cap.

| Stage | Cap | Level ATK | Stage ATK | Total base ATK | ATK% |
|---:|---:|---:|---:|---:|---:|
| 0 | 20 | 108 | 0 | 108 | 10.00% |
| 1 | 30 | 149 | 21 | 170 | 12.50% |
| 2 | 40 | 189 | 41 | 230 | 15.00% |
| 3 | 50 | 230 | 62 | 292 | 17.50% |
| 4 | 60 | 270 | 82 | 352 | 20.00% |
| 5 | 70 | 311 | 103 | 414 | 22.50% |
| 6 | 80 | 351 | 124 | 475 | 25.00% |

## Refinement scaling

**Passive Name**: "Bopp"

> Increases wearer's damage dealt by <lv>{1}</> for <lv>{0}s</> after casting Support Skill. Triggers at most once every <lv>{2}s</>.

Parameters across refinement ranks T1 to T5 from `DT_ForkUpgradeStarDataTable` and `CT_ForkBuff`:

| Rank | buff_haokewu_CD | buff_haokewu_Up | buff_haokewu_CD2 |
|---|---|---|---|
| T1 | 10.00 | 18.00% | 20.00 |
| T2 | 10.00 | 21.00% | 20.00 |
| T3 | 10.00 | 24.00% | 20.00 |
| T4 | 10.00 | 27.00% | 20.00 |
| T5 | 10.00 | 30.00% | 20.00 |

## Activation and trigger mechanics

`DT_ForkUpgradeStarDataTable` selects `Buff_Fork_Haokewu_<tier>_1`. All five
roots apply the shared `_1_3` damage effect and `_1_2` cooldown effect to the
wearer on `BUFF_EVENT_QTE_BEGIN`. `Con_Fork_Haokewu_1` requires the source's
ability-system component to be valid and free of `_1_2`. Both effects have a
one-stack limit, aggregate by source and never refresh. `_1_3` adds
`DamageUpGeneralBase` and uses `Cau_Fork_Haokewu_1` to read `buff_haokewu_Up`
at the highest active refinement root. `_1_3` and `_1_2` take their durations
from `buff_haokewu_CD` and `buff_haokewu_CD2` respectively. The root's finish
event removes `_1_3`. The expansion export also contains `_2_3` through
`_5_3`, but the five refinement roots reference the shared `_1_3`.

`weapons.bopu_v1` grants one self-only general damage bonus on admitted Support
QTE casts, for 10s with an independent 20s ICD. The five native refinement
ratios are 18/21/24/27/30%. The buff adds in the ordinary damage-bonus zone,
applies before the admitted Support impact, does not stack, and remains tied
to the wearer while off field. Switching does not reset its clock or ICD.
Support is the sole trigger. An admitted cast against an immune target still
reserves the ICD and grants the buff. A rejected admission grants nothing.
Native same-time hit and expiry ordering, effect clocks through switches and
frozen Global acquisition remain unverified in live gameplay.

The [shared continuing script](../../../../examples/bopu-support-cycles.nte)
uses legal A0 Sakiri equipment and three reaction-qualified Supports at 0, 15 and 30 seconds.
The independent 20-second weapon cooldown permits grants at 0 and 30 seconds. Rust fixes compiled ATK to 1000 and removes other
bonuses: level-1 QTE hits deal 2360/2420/2480/2540/2600 during the equipped
window at T1..T5, and 2000 at the unbuffed 15-second entry. Each uncapped
Incantation packet hits both authored dummies. Three packets grant Sakiri
32 energy with carry 7/10, and each teammate 19 with carry 31/50, independently of
two-target fanout. The prerequisite Support model is owned by
[`sakiri.support_packets_v1`](../../characters/sakiri/action-damage.md#automatic-support-bounded-executable-model).
Native/WASM/actual Worker compare all refinements, unequal purchased talents
and R3 through full reports, aggregation and replay. Existing native cases
cover exact 10s expiry/20s ICD, off-field self recipients, failed admission
and group and unit checks.

## Formula check

An 80/80 wearer with 600 character base ATK and no other bonuses has
`(600 + 475) × 1.25 = 1343.75` ATK. While Bopp is active, T1 scales the damage
of a 100% ATK packet to `1343.75 × 1.18 = 1585.625` before crit, defense,
resistance and final rounding.
