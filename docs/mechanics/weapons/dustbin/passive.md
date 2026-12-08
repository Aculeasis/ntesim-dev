# Dangerous Game

`weapon:fork_dustbin` is a Blue, Group Five Arc in the frozen Global item table.
Its passive is Decomposer.

## Base stats and scaling

Level 1 starts at 24 Base ATK and 38 Break Intensity (BI) points. The table shows
each breakthrough at its level cap.

| Breakthrough | Level cap | Level ATK | Breakthrough ATK | Total Base ATK | BI points |
|---:|---:|---:|---:|---:|---:|
| 0 | 20 | 84 | 0 | 84 | 38 |
| 1 | 30 | 116 | 17 | 133 | 48 |
| 2 | 40 | 147 | 35 | 182 | 58 |
| 3 | 50 | 179 | 53 | 232 | 67 |
| 4 | 60 | 210 | 71 | 281 | 77 |
| 5 | 70 | 242 | 89 | 331 | 86 |
| 6 | 80 | 273 | 107 | 380 | 96 |

The Global `DT_ForkItemData` row selects `upgrade_pack_Fork_rank3_1` and
`Breakthrough_pack_fork_dustbin`. The PC 1.4 exports of `DT_ForkUpgradeData`,
`DT_ForkBreakthroughData` and `DT_ForkModifyData` supply the level `AtkBase`
and the breakthrough `AtkBase` and `UnbalIntensityBase` values. At level 80,
the Arc adds 380 Base ATK and 96 BI points to the wearer's build.

## Refinement scaling

> Increases wearer's Break Intensity by <lv>{0}</> for <lv>{1}</>s when reducing Break. Triggers at most once every <lv>{2}</>s.

Each rank in `DT_ForkUpgradeStarDataTable` equips its wearer-local
`Buff_Fork_Dustbin_<rank>_1`. `CT_ForkBuff` supplies the three curves.

| Rank | BI points (`buff_dustbin_Unbal`) | Duration (`buff_dustbin_CD`) | Cooldown (`buff_dustbin_CD2`) |
|---|---:|---:|---:|
| T1 | 60 | 10s | 20s |
| T2 | 66 | 10s | 20s |
| T3 | 72 | 10s | 20s |
| T4 | 78 | 10s | 20s |
| T5 | 84 | 10s | 20s |

## Activation and trigger mechanics

In the PC 1.4 exports, the five carriers listen for the wearer's
`BUFF_EVENT_INCREASE_UNBAL`. Each applies the same two wearer effects if
`Con_Fork_Dustbin_1` finds a valid source ability component without the cooldown
marker `Buff_Fork_Dustbin_1_2`. That marker lasts 20 seconds. The 10-second
`Buff_Fork_Dustbin_1_3` adds `UnbalIntensityBase` through `Cau_Fork_Dustbin_1`,
which reads `buff_dustbin_Unbal` for the highest tier carrier on the owner.
Both effects have a per-source stack limit of one and never refresh. The carrier
finish event explicitly removes the BI effect.

`weapons.dustbin_v1` maps the event to actual positive gauge loss attributed to
the wearer, including partial depletion and delivered off-field packets. The
10-second BI buff and 20-second cooldown use half-open deadlines on the real
settlement clock and persist through switches. Accepted pending reductions retain
their source attribution. The grant occurs after the gauge decreases and before
the new Break generation captures its living contributors' stats, allowing the
benefit on the triggering Break. Native event timing, carrier removal and
revival behavior, and Global release availability remain unverified in live play.

With level 80 Break base 3,603, BI 300, gauge capacity 30, DEF 1,080 and
20% RES, ordinary Break deals 28,824. The additive BI zone
`1 + BI/300 + break_bonus_sum` raises this to 31,706.4 at T1 or 32,859.36 at T5
before HP rounding. Rust checks all five tiers through continuing Breaks at
0, 2, 10, 20, 22 and 40 seconds. Additional tests cover off-field partial loss,
wearer ownership, zero effective loss and unqualified targets. Native, WASM and
Worker parity fixtures exercise the equipped Arc at all five ranks.
