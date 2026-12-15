# Your Happiness is Priceless — Nacupeda

`weapon:fork_Nakupeda` · `EItemQuality::ITEM_QUALITY_ORANGE` · `ECharacterGroupType::CHARACTER_GROUP_TYPE_ONE`

## Simulator behavior

The simulator uses tooltip order for its outcome IDs and draws uniformly from a seeded stream per wearer under `weapons.nakupeda_v1`. It starts the 30-second cooldown on successful Ultimate admission and captures each affected member's live Max HP. It heals the living member with the lowest exact HP fraction (first team slot on a tie), shields the wearer for 15 seconds, or heals every living member. Healing scales from each recipient's captured Max HP, applies outgoing and incoming healing modifiers, caps at missing HP and never revives. The shield scales from the wearer's captured Max HP and applies summed granter shield bonuses before rounding. Owner defeat after the draw cancels settlement and preserves the audited selection and cooldown.

## Open questions

Native draw probabilities and indexing, defeated-member filtering, ties and the Max HP source inside the native healing calculation remain unresolved. The simulator compares HP fractions exactly. The client converts the array to floats before finding the minimum, which can collapse close fractions.

## Refinement scaling

> Increases HP by `{0}`. Grants one of the following random effects when the wearer casts an Ultimate: 1. Recovers `{1}` of Max HP for the team member with the lowest HP percentage. 2. Grants a Shield equal to `{2}` of the wearer's Max HP for `{3}`s. 3. Recovers `{4}` HP for all team members. Triggers once every `{5}`s.

The frozen `DT_ForkUpgradeStarDataTable` and `CT_ForkBuff` bind these values at each refinement.

| Rank | buff_Nakipeda_Hp | buff_Nakipeda_effect1 | buff_Nakipeda_effect2 | buff_Nakipeda_effect2CD | buff_Nakipeda_effect3 | buff_Nakipeda_CD |
| --- | --- | --- | --- | --- | --- | --- |
| T1 | 24.00% | 20.00% | 20.00% | 15.00 | 10.00% | 30.00 |
| T2 | 28.00% | 25.00% | 25.00% | 15.00 | 12.50% | 30.00 |
| T3 | 32.00% | 30.00% | 30.00% | 15.00 | 15.00% | 30.00 |
| T4 | 36.00% | 35.00% | 35.00% | 15.00 | 17.50% | 30.00 |
| T5 | 40.00% | 40.00% | 40.00% | 15.00 | 20.00% | 30.00 |

## Base stats and scaling

The `upgrade_pack_Fork_rank52_1` track starts at 33 base ATK at Lv 1. `Breakthrough_pack_fork_Nakupeda` supplies the stage cap and modifiers.

| Stage | Level cap | Level ATK at cap | Breakthrough ATK | DEF |
| --- | ---: | ---: | ---: | ---: |
| 0 | 20 | 116 | +0 | +15.40% |
| 1 | 30 | 160 | +21 | +19.25% |
| 2 | 40 | 203 | +43 | +23.10% |
| 3 | 50 | 247 | +66 | +26.95% |
| 4 | 60 | 290 | +89 | +30.80% |
| 5 | 70 | 334 | +112 | +34.65% |
| 6 | 80 | 377 | +135 | +38.50% |

At Lv 80, stage 6 contributes **512 base ATK** and **38.50% DEF**. A character with 600 base ATK has 1,112 combined base ATK. The passive's HP ratio contributes in the additive Max HP percent zone.

## Client evidence

`Buff_Fork_Nakupeda_Lv1` through `Lv5` add `HPMaxUp` through `Cau_Fork_Nakupeda_Main`. The calculation reads `buff_Nakipeda_Hp` at the rank selected by the wearer's active passive. Each rank buff applies the random effect and cooldown on the wearer's `BUFF_EVENT_Q_SKILL_BEGIN`. `Con_Fork_Nakupeda` requires an authoritative source with a valid ability system and no `Buff_Fork_Nakupeda_CD`. The cooldown uses `buff_Nakipeda_CD`, and the shield uses `buff_Nakipeda_effect2CD`. The rank buff removes the shield when the passive finishes.

The random effect list orders team healing first, shield second and single-target healing third. The two 0.5 s durations belong to the `UseHealAll` and `UseHeal` cue carriers. Their `OnWhileActiveEvent` handlers apply healing without an explicit delay.

- `GC_Buff_Fork_Nakupeda1` iterates `GetEquippedPlayers` and applies `Buff_Fork_Nakupeda_Effect_HealAll`.
- `GC_Buff_Fork_Nakupeda2` multiplies the wearer's `GetHPMax` by `buff_Nakipeda_effect2` before `InitializeShieldHealth`.
- `GC_Buff_Fork_Nakupeda3` divides each equipped member's current HP by Max HP and uses the index from `MinOfFloatArray` to apply `Buff_Fork_Nakupeda_Effect_Heal`.

Both heal effects use `MaxHPRecoverHPExecution` and capture the source's `SkillCoefficientMult` with `bSnapshot`. Their rank calculations read `buff_Nakipeda_effect3` for the team and `buff_Nakipeda_effect1` for one member.

## Checks and calculations

In the [two-Ultimate rotation](../../../../examples/nakupeda-support-cycles.nte), A0 Haniel starts at 50% HP and Mint at 10%. After switching, chain energy funds `wait_for_energy(120)`. The casts spend 240 Energy across the 30 s cooldown. Commitment, Burst contact and Ace recovery are separate.

With seed 42, T1 first heals Mint for `12,120 × 1/5 = 2,424`, then shields Haniel for `round(16,983 × 1/5) = 3,397`. The shield persists across switches and expires exactly 15 s later. Across tiers, Haniel's Max HP ranges from 16,983 to 19,174. [Seeds 0–11](../../../../crates/content/src/simulation/tests/nakupeda_cycles.rs) cover all three outcomes on this schedule. Only heals change HP.

[Admission and settlement](../../../../crates/content/src/simulation/tests/nakupeda.rs) use independent wearer streams. Failed casts pay nothing. A cast at the cooldown deadline qualifies.
