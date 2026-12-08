# Blushing Mirage — passive

- Native identity: `weapon:fork_LunarPhase`.
- Responsibility: this card owns the item's combat passive behavior in the frozen Global package.
- Weapon Quality: `EItemQuality::ITEM_QUALITY_ORANGE`; Group: `ECharacterGroupType::CHARACTER_GROUP_TYPE_FIVE`.

Blushing Mirage debuted in the limited Resolve Special Arc Research Program on
July 8, 2026 and returned in Global version 1.5.
[Official version 1.2 patch notes](https://nte.perfectworld.com/en/article/news/gamenews/20260706/263029.html),
[official version 1.5 patch notes](https://nte.perfectworld.com/en/article/news/gamenews/20261109/264948.html)

## Base stats and scaling

The Arc adds its level's `Fork_rank5_1_lv*` ATK and the selected terminal
`fork_LunarPhase_rank5_stage*` ATK to the wearer's base ATK. The breakthrough
also adds `CritBase` to CRIT Rate. The bindings come from `DT_ForkItemData`,
`DT_ForkUpgradeData`, `DT_ForkBreakthroughData` and `DT_ForkModifyData`.
Level 1 at stage 0 grants 37 ATK and 9.60% CRIT Rate. The localized item row
describes Shinku's exclusive effect as a weapon skin.

| Breakthrough | Level cap | Level ATK at cap | Breakthrough ATK | Total Arc ATK at cap | CRIT Rate |
|---|---:|---:|---:|---:|---:|
| 0 | 20 | 128 | 0 | 128 | 9.60% |
| 1 | 30 | 176 | 26 | 202 | 12.00% |
| 2 | 40 | 224 | 51 | 275 | 14.40% |
| 3 | 50 | 272 | 77 | 349 | 16.80% |
| 4 | 60 | 320 | 102 | 422 | 19.20% |
| 5 | 70 | 368 | 128 | 496 | 21.60% |
| 6 | 80 | 416 | 154 | 570 | 24.00% |

## Refinement scaling

**Moonphase Shift**

> Increases ATK by <lv>{0}</>.  After casting Ultimate, increases the wearer's Cosmos DMG dealt by <lv>{1}</> and allows the wearer to ignore <lv>{2}</> of enemy DEF for <lv>{3}</>s. Resets the duration when triggered again.

The T1–T5 parameters come from `DT_ForkUpgradeStarDataTable` and `CT_ForkBuff`.

| Rank | `buff_LunarPhase_Atk` | `buff_LunarPhase_Up` | `buff_LunarPhase_DefIgnore` | `buff_LunarPhase_CD` (seconds) |
|---|---|---|---|---|
| T1 | 20.00% | 32.00% | 12.00% | 20.00 |
| T2 | 23.00% | 36.80% | 13.80% | 20.00 |
| T3 | 26.00% | 41.60% | 15.60% | 20.00 |
| T4 | 29.00% | 46.40% | 17.40% | 20.00 |
| T5 | 32.00% | 51.20% | 19.20% | 20.00 |

## Activation and trigger mechanics

The PC 1.4 client binds each refinement to a wearer-only
`Buff_Fork_LunarPhase_Lv1` through `Buff_Fork_LunarPhase_Lv5` listener. These
listeners inherit infinite duration and add `AtkUp`. They add
`Buff_Fork_LunarPhase_Effect` to the wearer on `BUFF_EVENT_Q_SKILL_BEGIN` and
remove it on `BUFF_EVENT_FINISH`. The child effect has a one-stack cap per
recipient, lasts 20 seconds via `CT_ForkBuff:buff_LunarPhase_CD`, and adds
`DamageUpCosmosBase` and `DefIgnore`. The three `Cau_Fork_LunarPhase*`
magnitude functions select their corresponding curves by checking the
wearer's refinement listener. The child leaves its refresh policy implicit.
The tooltip specifies a duration reset on retrigger.

The `weapons.lunarphase_v1` model adds the ATK percentage of combined base
ATK to the wearer's live ATK. Successful Ultimate admission starts or
refreshes the one-stack window before same-time hits, including Shinku's
admitted Rage follow-ups. The Cosmos bonus joins the ordinary damage zone
for Cosmos packets. DEF ignore is independent of the wearer's damage
element. Switching preserves the window, which expires on the World clock
before equal-time hits. Native callback order, clock behavior, listener
cleanup and Rage follow-up event dispatch remain unverified.

The [continuing legal Shinku script](../../../../examples/blushing-mirage-cosmos-cycles.nte)
funds two initial Bursts from zero, spends 120 Defiant Spirit and lets both
weapon windows expire. Rust checks all five refinements packet by packet,
including Shinku's separate Surging Crimson and Wrathscale modifiers and
Mint's unaffected damage. With 1,000 base ATK, 1,500 compiled ATK, 25%
general damage bonus, 1,080 target DEF and zero resistance, T1 adds 200 ATK.
The first level-one Normal packet deals 193.375 noncritical damage. The first
Burst packet deals exactly 149073/376, from
`0.185 × 1700 × (1 + 0.25 + 0.30 + 0.50 + 0.32) / (2 - 0.12)`.
CLI compilation, native/WASM and actual Worker compare complete reports,
aggregation and replay at T1–T5. Boundary tests cover refresh, exact expiry,
non-Cosmos packets and failed admission.

A wearer with 600 character base ATK and the level 80, stage 6 Arc has
1,170 combined base ATK and gains 24 percentage points of CRIT Rate from the
Arc. Moonphase Shift at T1 adds `1170 × 0.20 = 234` ATK.
