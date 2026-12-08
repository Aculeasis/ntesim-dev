# Your Happiness is Priceless — Nacupeda

- Native identity: `weapon:fork_Nakupeda`.
- Responsibility: this card owns the item's combat passive behavior in the frozen Global package.
- Weapon Quality: `EItemQuality::ITEM_QUALITY_ORANGE`; Group: `ECharacterGroupType::CHARACTER_GROUP_TYPE_ONE`.

## Base stats and scaling

The `upgrade_pack_Fork_rank52_1` track starts at 33 base ATK at Lv 1. `Breakthrough_pack_fork_Nakupeda` supplies the stage cap and modifiers.

| Stage | Level cap | Level ATK at cap | Breakthrough ATK | DEF |
|---|---:|---:|---:|---:|
| 0 | 20 | 116 | +0 | +15.40% |
| 1 | 30 | 160 | +21 | +19.25% |
| 2 | 40 | 203 | +43 | +23.10% |
| 3 | 50 | 247 | +66 | +26.95% |
| 4 | 60 | 290 | +89 | +30.80% |
| 5 | 70 | 334 | +112 | +34.65% |
| 6 | 80 | 377 | +135 | +38.50% |

At Lv 80, stage 6 contributes **512 base ATK** and **38.50% DEF**. A character with 600 base ATK has 1,112 combined base ATK. The passive's HP ratio contributes in the additive Max HP percent zone.

## Refinement scaling

**Passive Name**: Nacupeda

> Increases HP by <lv>{0}</>. Grants one of the following random effects when the wearer casts an Ultimate: 1. Recovers <lv>{1}</> of Max HP for the team member with the lowest HP percentage. 2. Grants a Shield equal to <lv>{2}</> of the wearer's Max HP for <lv>{3}</>s. 3. Recovers <lv>{4}</> HP for all team members. Triggers once every <lv>{5}</>s.

The frozen `DT_ForkUpgradeStarDataTable` and `CT_ForkBuff` bind these values at each refinement.

| Rank | buff_Nakipeda_Hp | buff_Nakipeda_effect1 | buff_Nakipeda_effect2 | buff_Nakipeda_effect2CD | buff_Nakipeda_effect3 | buff_Nakipeda_CD |
|---|---|---|---|---|---|---|
| T1 | 24.00% | 20.00% | 20.00% | 15.00 | 10.00% | 30.00 |
| T2 | 28.00% | 25.00% | 25.00% | 15.00 | 12.50% | 30.00 |
| T3 | 32.00% | 30.00% | 30.00% | 15.00 | 15.00% | 30.00 |
| T4 | 36.00% | 35.00% | 35.00% | 15.00 | 17.50% | 30.00 |
| T5 | 40.00% | 40.00% | 40.00% | 15.00 | 20.00% | 30.00 |

## Activation and trigger mechanics

`Buff_Fork_Nakupeda_Lv1` through `Lv5` add `HPMaxUp` through `Cau_Fork_Nakupeda_Main`. The calculation reads `buff_Nakipeda_Hp` at the rank selected by the wearer's active passive. Each rank buff applies the random effect and cooldown on the wearer's `BUFF_EVENT_Q_SKILL_BEGIN`. `Con_Fork_Nakupeda` requires an authoritative source with a valid ability system and no `Buff_Fork_Nakupeda_CD`. The cooldown uses `buff_Nakipeda_CD`, and the shield uses `buff_Nakipeda_effect2CD`. The rank buff removes the shield when the passive finishes.

`RandomAddGEComponent` lists team healing, shield and single-target healing. The simulator uses tooltip order for its outcome IDs and draws uniformly from a seeded stream per wearer under `weapons.nakupeda_v1`. Native probabilities and selection indexing are unverified. The healing assets expose cues and 0.5-second effect durations. Native heal calculation, timing and retargeting remain unresolved.

The simulator starts the 30-second cooldown on successful Ultimate admission and captures each affected member's live Max HP. It heals the living member with the lowest exact HP fraction (first team slot on a tie), shields the wearer for 15 seconds, or heals every living member. Healing scales from each recipient's captured Max HP, applies outgoing and incoming healing modifiers, caps at missing HP and never revives. The shield scales from the wearer's captured Max HP and applies summed granter shield bonuses before rounding. Owner defeat after the draw cancels settlement and preserves the audited selection and cooldown.

### Executable checks

`crates/content/src/simulation/tests/nakupeda.rs` covers the frozen T1–T5 projection (HP 24..40%, heal/shield 20..40%, team heal 10..20%, 15s shield, 30s ICD, name-bound curves and unit drift), all three seeded outcomes on an ordinary Ultimate with exact RNG audit, ICD admission at the exact deadline, per-wearer independent streams, owner-defeat cancellation after the audited draw, failed admissions paying nothing, live Max HP for shields/healing, healing-zone separation with overheal caps and no revival, shield switch persistence/overkill conservation, static-plus-live shield-granter bonuses summed before rounding, and shield expiry at the exact deadline.

Continuing native cycles (`examples/nakupeda-support-cycles.nte`, `nakupeda_cycles.rs`): an A0 Haniel wearer at 50% HP and a 10%-HP Mint peer run two native Ultimates across the 30-second ICD, funded by continuing chain energy through a `wait_for_energy(120)` gate after the field switch. Seed42 rolls the lowest-HP heal (peer +2424 = 12120*1/5 at T1) then the wearer shield (16983*1/5 = 3397, expiring15s later before the horizon) from one continuing draw stream; every tier keeps the exact refinement ratios against the tier-scaled wearer Max HP (16983..19174), spends exactly240 energy across both casts without pool resets, and replays identically through native source execution. Burst commitment, its delayed native packet and Ace recovery remain separate. Browser transport parity is checked at the affected integration boundary. Seeds0–11 roll all three outcomes in the same continuing schedule against the independent team-vital oracle (peer/wearer heals summed per outcome; the shield roll changes no HP).
