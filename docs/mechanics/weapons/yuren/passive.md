# Umbrella — Rainman

The frozen Global `DT_ForkItemData` row `fork_yuren` is Purple, Group FIVE,
with no character exclusivity.

## Simulator behavior

`weapons.yuren_v1` adds the passive ratio in the compiled HP-percent zone.
At a self shield grant, a living wearer at or above half of live effective
Max HP adds the refinement ratio to the outgoing ShieldEfficiency sum.
The granted capacity keeps its value through later HP changes and switching.
Grant-time sampling is a simulator assumption, and grants to other actors
by a Rainman wearer are unsupported.

## Open questions

The cue binds HP and Max HP changes. Initial evaluation before either
changes and the native timing of shield consumption remain unresolved.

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

The wearer's rank sets the Max HP and Shield Efficiency bonuses. Both last indefinitely. Removing the rank buff also removes the shield bonus, capped at one per source.

HP or Max HP changes trigger a check. With positive Max HP, the bonus applies at HP / Max HP ≥ 0.5 and otherwise ends. This inclusive
comparison takes precedence over the English “above” and Chinese “高于”
in `buff_fork_yuren_effect`.

## Checks and calculations

The [continuing script](../../../../examples/rainman-shield-cycles.nte)
uses A0 Adler with Umbrella and Iroi. Compute compiled HP as
`round(baseHP × (1 + p))` for the refinement ratio `p`, and compiled DEF as
`round(baseDEF × 1.525)`. For an isolated threshold calculation, set
starting HP to 501 out of 1000.
Adler's Skill grants a 1960-capacity shield at live DEF 1200 before shield
bonuses. T1 through T5 raise capacity to 2156, 2195, 2234, 2274, and 2313.
At 500 of 1000 HP the same capacities apply. At 499 HP the grant has
capacity 1960. To reach these boundaries in sequence, deal one more than
the strengthened capacity after each of the first two grants.

With another 20% ShieldEfficiency, the T1 grant above half HP is
`1960 × (1 + 0.20 + 0.10) = 2548`. At half HP it remains 2548.
Below half HP it is 2352.
