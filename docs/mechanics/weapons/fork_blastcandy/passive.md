# Fluff of Fearlessness — passive

- Native identity: `weapon:fork_BlastCandy`.
- Responsibility: this card owns the item's combat passive behavior in the frozen Global package.
- Weapon Quality: `EItemQuality::ITEM_QUALITY_ORANGE`; Group: `ECharacterGroupType::CHARACTER_GROUP_TYPE_ONE`.

Global version 1.4 offered Fluff of Fearlessness in Arc-light Trove II, a
reward from Circle Bounty's Elite Hunter Supplies. [Official version 1.4 patch notes](https://nte.perfectworld.com/en/article/news/gamenews/20260929/264409.html)

## Base stats and scaling

The equipped Arc adds its level's `Fork_rank52_1_lv*` ATK and the selected
terminal `fork_BlastCandy_rank5_stage*` ATK to character base ATK. The terminal
breakthrough also adds `CritBase` to CRIT Rate. The bindings come from
`DT_ForkItemData`, `DT_ForkUpgradeData`, `DT_ForkBreakthroughData` and
`DT_ForkModifyData`. Level 1 at stage 0 grants 33 ATK and 8.80% CRIT Rate.

| Breakthrough | Level cap | Level ATK at cap | Breakthrough ATK | Total Arc ATK at cap | CritBase |
|---|---:|---:|---:|---:|---:|
| 0 | 20 | 116 | 0 | 116 | 8.80% |
| 1 | 30 | 160 | 21 | 181 | 11.00% |
| 2 | 40 | 203 | 43 | 246 | 13.20% |
| 3 | 50 | 247 | 66 | 313 | 15.40% |
| 4 | 60 | 290 | 89 | 379 | 17.60% |
| 5 | 70 | 334 | 112 | 446 | 19.80% |
| 6 | 80 | 377 | 135 | 512 | 22.00% |

## Refinement scaling

**Passive Name**: Popping Candy

> Increases ATK by <lv>{0}</> for <lv>{1}</>s after the wearer casts an Ultimate. Effect does not stack.

Parameters across refinement ranks T1 to T5 from `DT_ForkUpgradeStarDataTable` and `CT_ForkBuff`:

| Rank | `buff_BlastCandy_AtkUp` | `buff_BlastCandy_CD` (seconds) |
|---|---:|---:|
| T1 | 25% | 10 |
| T2 | 30% | 10 |
| T3 | 35% | 10 |
| T4 | 40% | 10 |
| T5 | 45% | 10 |

## Activation and trigger mechanics

The PC 1.4 client exports bind each refinement to an equipped
`Buff_Fork_BlastCandy_Lv1` through `Buff_Fork_BlastCandy_Lv5` listener. These
listeners inherit an infinite duration from `Buff_Fork_Base`. They add
`Buff_Fork_BlastCandy_Effect` to the wearer on `BUFF_EVENT_Q_SKILL_BEGIN` and
remove it on `BUFF_EVENT_FINISH`. The timed effect uses
`CT_ForkBuff:buff_BlastCandy_CD`, aggregates by source with a one-stack cap,
and adds `AtkUp`. Its decoded `Cau_Fork_BlastCandy` magnitude function checks
the wearer's tier buff and returns the matching `buff_BlastCandy_AtkUp` value.

The `weapons.blast_candy_v1` model grants the wearer the 10-second additive
ATK percentage on successful Ultimate admission, before delivered hits.
Recasting refreshes the same instance and switching preserves its world-time
deadline. Expiry precedes equal-time hits. The bonus adds the refinement
percentage of combined base ATK to live ATK. Native callback ordering, refresh
and dispatch of `BUFF_EVENT_FINISH` remain unverified.

The [continuing source](../../../../examples/blast-candy-burst-cycles.nte)
uses legal A0 Zero/Adler builds. Two paid Bursts spend 200 total energy, with
ordinary chains funding the second and explicit waits respecting Zero's
automatic Support recovery. Rust compares every native packet against the
same continuing source with only this proc removed. With 1,000 base ATK and
2,000 compiled ATK, live ATK is 2,250 / 2,300 / 2,350 / 2,400 / 2,450 at
T1 through T5 inside each window. Damage outside the windows agrees exactly.
Resources and packet clocks agree with the control. Native, WASM and Worker
checks compare complete reports, aggregation and replay at all refinements.
Existing Rust cases cover refresh, exact expiry, self recipients, rejected
casts and native source units.

## Independent calculation

A wearer with 600 character base ATK and the level 80, stage 6 Arc has 1,112
combined base ATK and gains 22 percentage points of CRIT Rate from the Arc.
T1 adds `1112 × 0.25 = 278` ATK during the window.
