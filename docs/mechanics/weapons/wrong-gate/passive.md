# The Wrong Gate

`weapon:fork_Door` is an S-rank Liquid Arc (native group Two). The `DT_ForkItemData`
row names Iroi (1075) for its exclusive weapon skin. The combat passive applies
to compatible Liquid wearers.

## Simulator behavior

`weapons.the_wrong_gate_healing_v1` applies the passive ATK ratio to combined
base ATK. Positive rounded gross healing by a living equipped wearer on a
living recipient triggers after settlement, including full-HP overheal and
off-field callbacks. The wearer receives a typed Anima bonus in the additive
damage zone. Every other living configured team member receives the additive
general damage bonus. Each trigger resets the shared window for 20 world
seconds. Switching preserves it, and the window excludes its deadline.

Iroi's connected Skill and one-time Burst heals use live source ATK, including
The Wrong Gate's ATK bonus. Both healing recipients can refresh the same
window during one team heal. [Iroi's healing model](../../characters/iroi/action-damage.md)

[Akane's A1](../../characters/akane/action-damage.md) self-heal on Synced
Resonance also triggers the window. Her own Lakshana hits receive no Anima
bonus. An ally's otherwise unmodified 1,000 damage becomes 1,150 at T1 or
1,300 at T5.

## Open questions

Gross-heal eligibility, callback timing, latest-source replacement across
wearers and persistence after source defeat remain model assumptions. The
cue removes Other from the newly triggering wearer. Whether Self persists
on a previous wearer and how repeat treatments within 0.2 seconds dispatch
remain unresolved.

## Refinement scaling

Reverie Gate increases the wearer's ATK. Healing grants the wearer Anima DMG
and other team members general DMG for 20 seconds. Repeat triggers refresh the
duration. Same-name effects share one stack.

Each `DT_ForkUpgradeStarDataTable` rank points to its `Buff_Fork_Door_LvN` asset.
The calculators `Cau_Fork_Door`, `Cau_Fork_Door_Self` and `Cau_Fork_Door_Other`
select the corresponding rank in `CT_ForkBuff`.

| Rank | ATK (`buff_Door_Atk`) | Wearer Anima DMG (`buff_Door_Up`) | Other allies' DMG (`buff_Door_OtherUp`) | Duration (`buff_Door_CD`) |
| --- | ---: | ---: | ---: | ---: |
| T1 | 16% | 30% | 15% | 20 s |
| T2 | 20% | 37.5% | 18.75% | 20 s |
| T3 | 24% | 45% | 22.5% | 20 s |
| T4 | 28% | 52.5% | 26.25% | 20 s |
| T5 | 32% | 60% | 30% | 20 s |

## Base stats and scaling

The level modifier from `DT_ForkUpgradeData` pack `upgrade_pack_Fork_rank5_1`
adds base ATK. `DT_ForkBreakthroughData` pack `Breakthrough_pack_fork_Door`
selects the cap and stage modifier. `DT_ForkModifyData` supplies both amounts.

| Stage | Level cap | Level ATK at cap | Stage ATK | Total base ATK at cap | ATK secondary |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 128 | 0 | 128 | 12% |
| 1 | 30 | 176 | 26 | 202 | 15% |
| 2 | 40 | 224 | 51 | 275 | 18% |
| 3 | 50 | 272 | 77 | 349 | 21% |
| 4 | 60 | 320 | 102 | 422 | 24% |
| 5 | 70 | 368 | 128 | 496 | 27% |
| 6 | 80 | 416 | 154 | 570 | 30% |

At level 1, stage 0, the Arc contributes 37 base ATK and 12% ATK. At level 80,
stage 6, it contributes 570 base ATK and 30% ATK. A wearer with 600 character
base ATK therefore has 1,170 combined base ATK. At T1, the secondary and
passive add 46 percentage points to the wearer's ATK% pool.

## Client evidence

The client `Buff_Fork_Door_LvN` assets bind an additive `AtkUp` modifier and a
wearer-side treatment event. `Buff_Fork_Door_Effect_Self` and
`Buff_Fork_Door_Effect_Other` each use one stack per target and the same
20-second curve. Their additive attributes are `DamageUpNatureBase` and
`DamageUpGeneralBase`, respectively. The treatment event adds a separate
0.2-second gameplay cue effect, and periodic display logic has its own effect.
The combat duration comes from the Self and Other effects.

The wearer's treatment event triggers `GameplayCue.Common.Fork.Door.Effect`. On authority,
`GC_Buff_Fork_Door` removes Other from the wearer, then loops over
`GetEquippedPlayers`. Its identity check at offset 602 selects Other for a
different player (809) and Self for the wearer (1201). The Other calculator
reads the instigator's tier. This agrees with the Chinese “other characters”
and clarifies “all allies” in English. `Con_Fork_Door` gates the separate
periodic display effect. Akane's `Buff_Akane057_Level1_Con` applies
`Buff_Akane057_Level1_Treat`, whose `CustomReplyHealthExecution` uses
`Calculation_Akane_Treat` and base ATK.

## Checks and calculations

Across two healing windows, Iroi and Mint start with 1,000 combined base ATK and 1,000 ATK before
the passive. The first Skill heal lands at 498,799 µs, before the Gun hit at
1,698,827 µs. At T1 the Gun packet deals
`1.5 × (1000 + 1000 × 0.16) × 1.30 = 2262`. Mint's first Basic packet
deals `0.104 × (1000 + 200) × 1.15 = 143.52`, then returns to 104 after
the Iroi flat ATK and Reverie Gate windows expire.
[Continuing example](../../../../examples/wrong-gate-healing-cycles.nte),
[Rust fixture](../../../../crates/content/src/simulation/tests/wrong_gate_cycles.rs)
