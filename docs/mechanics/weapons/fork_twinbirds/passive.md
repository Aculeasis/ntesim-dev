# Crime and Punishment

- `weapon:fork_twinbirds` is an S-Class Gas Arc (`ITEM_QUALITY_ORANGE`, `CHARACTER_GROUP_TYPE_FOUR`). `DT_ForkItemData` lists Blackbird (`1042`) in `ExclusiveCharacterIDArray`. The list’s native equip and cosmetic semantics remain unverified.
- The Global Version 1.4 Roostfeather Special ran from September 30 to October 21, 2026. [Official Version 1.4 patch notes](https://nte.perfectworld.com/en/article/news/gamenews/20260929/264409.html)

## Simulator behavior

`weapons.twinbirds_v2` applies wearer Cycle Intensity before the first cast and off field while the wearer lives. Reaction ownership and scaling use the sum of authored points and eligible modifiers. The wearer's delivered Psyche packets receive the additive elemental bonus. Successful Ultimate admission refreshes the shared team and additional wearer CRIT DMG before same-time hits. Both timed bonuses persist through switches and expire on the World clock before an equal-time hit. Blackbird's transformation and finisher both use the Ultimate input role. [Blackbird's two Ultimate activations](https://www.prydwen.gg/neverness-to-everness/characters/blackbird)

## Open questions

Native callback ordering, timer mapping, and carrier-end propagation remain uncertain.

## Refinement scaling

`DT_ForkUpgradeStarDataTable` binds `Buff_Fork_TwinBirds_Lv1` through `Lv5` and the five parameter curves below from `CT_ForkBuff`. Twinflight grants the wearer Cycle Intensity and Psyche DMG. An Ultimate grants team CRIT DMG and an additional wearer bonus for 15 seconds. Recasting resets the window. [Twinflight at all refinements](https://www.neverness.app/arcs/crime-and-punishment)

| Rank | Cycle Intensity points (`MagUp`) | Wearer Psyche DMG (`PsycheUp`) | Team CRIT DMG (`CritUp1`) | Additional wearer CRIT DMG (`CritUp3`) | Duration (`CritUp1_CD`) |
| --- | ---: | ---: | ---: | ---: | ---: |
| T1 | 72 | 20% | 16% | 32% | 15 s |
| T2 | 90 | 25% | 20% | 40% | 15 s |
| T3 | 108 | 30% | 24% | 48% | 15 s |
| T4 | 126 | 35% | 28% | 56% | 15 s |
| T5 | 144 | 40% | 32% | 64% | 15 s |

## Base stats and scaling

`DT_ForkUpgradeData` selects the level's `Fork_rank5_1_lv*` row in `DT_ForkModifyData`. `DT_ForkBreakthroughData` selects the level cap and `fork_twinbirds_rank5_stage*` row, which contributes flat `AtkBase` and additive `CritBase` (CRIT Rate). The Arc starts at 37 base ATK and 9.6% CRIT Rate at level 1, stage 0.

| Stage | Level cap | Level ATK at cap | Stage ATK | Total base ATK at cap | CRIT Rate |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 128 | 0 | 128 | 9.6% |
| 1 | 30 | 176 | 26 | 202 | 12.0% |
| 2 | 40 | 224 | 51 | 275 | 14.4% |
| 3 | 50 | 272 | 77 | 349 | 16.8% |
| 4 | 60 | 320 | 102 | 422 | 19.2% |
| 5 | 70 | 368 | 128 | 496 | 21.6% |
| 6 | 80 | 416 | 154 | 570 | 24.0% |

A wearer with 600 character base ATK reaches 1170 combined base ATK at level 80, stage 6, and gains 24 percentage points of CRIT Rate.

## Client evidence

The Global PC 1.4 tier effects (build `566459`) inherit the infinite Arc carrier and add `MagBase` and `DamageUpPsycheBase`. Each carrier adds two child effects on the wearer's `BUFF_EVENT_Q_SKILL_BEGIN` and requests both removals when the carrier finishes. `Buff_Fork_TwinBirds_Effect_CritUp` has a global component and uses the `CritUp1` magnitude and `CritUp1_CD` duration curves. `Buff_Fork_TwinBirds_Effect_CritUp2` uses `CritUp3` and a literal 15-second duration. Both children add `CritDamageBase` and cap at one stack per target. The tooltip supplies the refresh rule and the team plus additional wearer recipient split.

The expansion export contains separate NightCrow assets and a `CritUp2` curve for conditional Ultimate CRIT DMG. The five bound tier effects reference only the two timed children above. The NightCrow assets have no producer in those tier effects and remain outside the selected model.

## Checks and calculations

The [Rust weapon tests](../../../../crates/content/src/simulation/tests/twinbirds.rs) compile A0 Blackbird equipment at every refinement and create Nova before any cast. At level 80, zero resistance gives `45000*(1+CI/600)` = **50400 / 51750 / 53100 / 54450 / 55800** damage. Nova retains Blackbird as its owner after she switches off field. T1 plus 528 authored points yields 600 CI and 90000 damage. An outgoing participant at 73 outranks a T1 wearer at 72. Equal level-80 participants at 72 CI give Nova to the incoming wearer. A zero starting Cycle pool yields no reaction. Two continuing qualified switches spend the two initial pools with one permanent modifier. [Switch reaction parity](../../../../web/tests/fixtures/switch_reaction_parity.mjs) covers both Nova and Stain with the Arc at all refinements.

The [ordinary continuing script](../../../../examples/twinbirds-critical-cycles.nte)
also funds two Blackbird initial Bursts from zero, preserving 200 spent energy.
All five refinements check eighteen native Burst packets and Normal/Skill
continuation through the live source executor, plus Mint's attacks inside and
after both fifteen-second windows. Blackbird's form pauses off field; an
authored on-field wait reaches ordinary Skill after form expiry.
The wearer receives team plus additional self CRIT DMG; Mint receives only the
team part and no Psyche bonus. Both timed buffs expire, leaving exactly the one
permanent CI modifier. The independent T1 Burst oracle uses base ATK 1000,
compiled ATK 1500, Blackbird's own live team 20% ATK, general damage 25%, zero DEF/RES
and additional base CRIT DMG50%:
`0.467*(1500+1000*0.20)*(1+0.25+0.20)*(1+0.50+0.16+0.32)`
= **2279.2869** before rounding for each of nine packets. The general/Psyche
and team/self critical additions are separate zones. Native source execution,
native replay and independent zone assertions cover T1 through T5. The weapon
tests also cover refresh, exact expiry and rejected admission. The
[source form test](../../../../crates/content/src/simulation/tests/source_forms.rs)
checks that both of Blackbird's Ultimate activations grant Twinflight in two
continuing rotations.
