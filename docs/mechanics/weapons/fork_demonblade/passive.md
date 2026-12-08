# Ravenous Blade — passive

`weapon:fork_DemonBlade` is an Orange Arc for Group Four. The frozen
`DT_ForkItemData` row lists Zankou (`1036`) for the weapon skin change.

## Base stats and scaling

`DT_ForkItemData`, `DT_ForkUpgradeData`, `DT_ForkBreakthroughData` and
`DT_ForkModifyData` bind the level and selected breakthrough stage to their
`AtkBase` modifiers. The selected stage also adds `CritBase`. Level 1 at
stage 0 gives 37 base ATK and 9.60% Crit Rate.

| Breakthrough | Level cap | Level ATK at cap | Breakthrough ATK | Total Arc ATK at cap | Crit Rate |
|---|---:|---:|---:|---:|---:|
| 0 | 20 | 128 | 0 | 128 | 9.60% |
| 1 | 30 | 176 | 26 | 202 | 12.00% |
| 2 | 40 | 224 | 51 | 275 | 14.40% |
| 3 | 50 | 272 | 77 | 349 | 16.80% |
| 4 | 60 | 320 | 102 | 422 | 19.20% |
| 5 | 70 | 368 | 128 | 496 | 21.60% |
| 6 | 80 | 416 | 154 | 570 | 24.00% |

## Refinement scaling

**Cursed Blade - Soulbound**

> Increases Crit Rate by <lv>{0}</>. Grants the wearer a <lv>{1}</> Crit DMG bonus for <lv>{2}</>s when they deal Incantation DMG. Stacks up to <lv>7</> times, with no more than 1 stack gained every <lv>0.3</>s. Resets the duration when triggered again.

`DT_ForkUpgradeStarDataTable` selects `Buff_Fork_DemonBlade_Lv1` through
`Buff_Fork_DemonBlade_Lv5` and binds these parameters to `CT_ForkBuff`.

| Rank | `buff_DemonBlade_Crit` | `buff_DemonBlade_CritDamageUp` per stack | `buff_DemonBlade_CD` (seconds) |
|---|---|---|---|
| T1 | 16.00% | 9.00% | 15 |
| T2 | 20.00% | 11.25% | 15 |
| T3 | 24.00% | 13.50% | 15 |
| T4 | 28.00% | 15.75% | 15 |
| T5 | 32.00% | 18.00% | 15 |

## Activation and trigger mechanics

The Global PC combat dossier (`pc140-566459-v2`) indexes the six buff
defaults in `effect_parameters.jsonl`. Each equipped tier applies additive
`CritBase`, registers `GameplayCue.Common.Fork.DemonBlade`, and removes
`Buff_Fork_DemonBlade_CritDmgUp` from the wearer on `BUFF_EVENT_FINISH`.
The timed effect adds `CritDamageBase`, aggregates by target with a seven-stack
cap, and reads its duration from `buff_DemonBlade_CD`. The decoded magnitude
functions `Cau_Fork_DemonBlade` and `Cau_Fork_DemonBlade_CIrtDmg` select their
curve magnitudes using the equipped tier class.

`weapons.demon_blade_v1` grants the wearer the permanent additive Crit Rate
and schedules the stack after each qualifying Incantation hit, including
Support. All packets and targets share one 0.3-second cooldown per wearer.
Same-time sibling packets settle before the proc. An eligible hit refreshes the
whole stack group's 15-second world-time deadline, including at the cap.
Switching preserves stacks and cooldown, and expiry precedes an equal-time
hit. The native cue dispatch, exact refresh and expiry ordering, and the
connection between `BUFF_EVENT_FINISH` and field or defeat transitions remain
unverified. Global release availability remains unverified in the frozen catalog.

## Independent checks

The [continuing Sakiri script](../../../../examples/ravenous-blade-critical-cycles.nte)
uses A0 Sakiri, two eleven-input native chains, and a returning Support after
the first window expires. Rust checks Normal coefficients of
0.403/0.138/0.757/0.016/0.716/0.331/0.035/1.062 and a Support coefficient of
2.0 at 1,000 ATK with a 25% general bonus. The critical multiplier at each rank
is `1.50 + stacks × per-stack Crit DMG`. A compiled 84% Crit Rate plus the
passive reaches guaranteed crits at every rank. The checks cover sibling hits
using pre-proc stacks, the shared cooldown, the cap, off-field retention, a
fresh post-expiry window, and ally packets. Native, WASM and Worker checks
compare reports, aggregation and replay across all five ranks. The Sakiri
chain cadence uses the simulator's authored timing.

A wearer with 600 character base ATK has 1,170 combined base ATK at level 80,
stage 6. The 24% secondary and 16% T1 passive add 40 percentage points of
Crit Rate. Seven T1 stacks add 63 percentage points of Crit DMG, for a 2.13
critical multiplier with a 50% baseline.
