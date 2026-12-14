# Umbrella — Rainman

The frozen Global `DT_ForkItemData` row `fork_yuren` is Purple, Group FIVE,
with no character exclusivity.

## Simulator behavior

`weapons.yuren_v1` adds the passive ratio in the compiled HP-percent zone.
At a self shield grant, a living wearer strictly above half of live effective
Max HP adds the refinement ratio to the outgoing ShieldEfficiency sum.
The granted capacity keeps its value through later HP changes and switching.
Grant-time sampling is a simulator assumption, and grants to other actors
by a Rainman wearer are unsupported.

## Open questions

The exports leave the cue handler, the shield buff's application timing, and native shield consumers unresolved.

## Refinement scaling

> Increases HP by `{0}`. Strengthens shields by `{1}` while the wearer's HP is above 50%.

`DT_ForkUpgradeStarDataTable` lists the two `CT_ForkBuff` curves as shield,
then HP. The text displays HP first. Rust binds both by curve name.

| Rank | buff_bowenchanggui_shield | buff_bowenchanggui_HP |
| --- | --- | --- |
| T1 | 10.00% | 10.00% |
| T2 | 12.00% | 12.00% |
| T3 | 14.00% | 14.00% |
| T4 | 16.00% | 16.00% |
| T5 | 18.00% | 18.00% |

## Base stats and scaling

`DT_ForkUpgradeData` binds `upgrade_pack_Fork_rank4_3` to level ATK modifiers.
Lv 1 starts at 25 base ATK. `DT_ForkBreakthroughData` binds
`Breakthrough_pack_fork_yuren` to the stage modifiers in `DT_ForkModifyData`.
The table shows each stage at its level cap.

| Stage | Level cap | Level ATK | Stage ATK | Total base ATK | DEF |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 88 | 0 | 88 | 21.00% |
| 1 | 30 | 121 | 18 | 139 | 26.25% |
| 2 | 40 | 154 | 36 | 190 | 31.50% |
| 3 | 50 | 187 | 54 | 241 | 36.75% |
| 4 | 60 | 220 | 72 | 292 | 42.00% |
| 5 | 70 | 253 | 90 | 343 | 47.25% |
| 6 | 80 | 286 | 109 | 395 | 52.50% |

A character with 600 base ATK and a maxed Umbrella has 995 combined base ATK.

## Client evidence

In the PC_140 / logic 566459 assets, `Buff_Fork_Bowen_1_1` through `1_5`
add `HPMaxUp` via `Cau_Fork_Bowen_1` and emit `GameplayCue.Common.Fork.Bowen`.
Finishing a rank buff removes `Buff_Fork_Bowen_2_1`, which adds
`ShieldEfficiency` via `Cau_Fork_Bowen_2` and allows one stack per source.
Each calculation selects its `CT_ForkBuff` curve value using the rank buff
present on the owner. Both effects inherit infinite duration from their
respective fork buff base classes.

## Checks and calculations

The [continuing script](../../../../examples/rainman-shield-cycles.nte)
uses A0 Adler with Umbrella and Iroi. The Rust test checks compiled HP as
`round(baseHP × (1 + p))` for the refinement ratio `p`, and compiled DEF as
`round(baseDEF × 1.525)`. It then controls the starting HP at 501 out of 1000.
Adler's Skill grants a 1960-capacity shield at live DEF 1200 before shield
bonuses. T1 through T5 raise capacity to 2156, 2195, 2234, 2274, and 2313.
Incoming damage leaves Adler at HP 500 for the second grant and HP 499 for
the third. Both grants have capacity 1960. Iroi heals Adler to full before
the fourth grant, restoring the refinement benefit.

With another 20% ShieldEfficiency, the T1 grant above half HP is
`1960 × (1 + 0.20 + 0.10) = 2548`. At or below half HP it is 2352.
Focused checks also cover the exact threshold for odd Max HP, a defeated
wearer, a live Max HP buff, and an existing shield that retains its capacity
after the wearer's HP and live buffs change.
