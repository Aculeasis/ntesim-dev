# Hethereau's Keeper — Justice Executioner

`weapon:fork_PoliceRat` is Hethereau's Keeper. Justice Executioner is the passive title. The frozen item row marks it Orange and Group One (Solid), with an empty exclusive-character list.

## Base stats and scaling

Level 1 starts at 33 base weapon ATK with an 11% ATK secondary stat. `DT_ForkUpgradeData` links `upgrade_pack_Fork_rank52_1` to its level modifiers, and `DT_ForkBreakthroughData` supplies the caps and stage modifiers. The retired tables and raw October 16 client export agree with Rust for all 80 `DT_ForkModifyData` level modifiers and all seven stages.

| Stage | Level cap | Level ATK at cap | Stage ATK | Base weapon ATK at cap | ATK secondary |
|---|---|---|---|---|---|
| 0 | 20 | 116 | +0 | 116 | 11% |
| 1 | 30 | 160 | +21 | 181 | 13.75% |
| 2 | 40 | 203 | +43 | 246 | 16.50% |
| 3 | 50 | 247 | +66 | 313 | 19.25% |
| 4 | 60 | 290 | +89 | 379 | 22% |
| 5 | 70 | 334 | +112 | 446 | 24.75% |
| 6 | 80 | 377 | +135 | 512 | 27.50% |

## Refinement scaling

**Passive Name**: Justice Executioner

> Increases ATK by <lv>{0}</>. Increases damage dealt to Bosses by <lv>{1}</>. Unlocks Arc: Officer Whisker. Arc: Officer Whisker — Summons Officer Whisker to assist in combat. Officer Whisker continuously attacks enemies, dealing <lv>{2}</> of the wearer's ATK as damage per hit. Lasts <lv>30</>s. Cooldown: <lv>{3}</>s.

The retired tables and the raw export agree on the ordered refinement bindings in `DT_ForkUpgradeStarDataTable` and their values in `CT_ForkBuff`.

| Rank | `buff_PoliceRat_AtkUp` | `buff_PoliceRat_Up` | `buff_PoliceRat_SkillDamage` | `buff_Rat_CD` (s) |
|---|---|---|---|---|
| T1 | 15.00% | 15.00% | 100.00% | 60.00 |
| T2 | 17.50% | 17.50% | 125.00% | 60.00 |
| T3 | 20.00% | 20.00% | 150.00% | 60.00 |
| T4 | 22.50% | 22.50% | 175.00% | 60.00 |
| T5 | 25.00% | 25.00% | 200.00% | 60.00 |

The two client exports support the T2 and T4 coefficients of 125% and 175%. NTEGame lists those same values, and Prydwen lists 120% and 180%. [NTEGame](https://www.ntegame.com/arcs/Hethereaus_Keeper_5_fork_PoliceRat/), [Prydwen](https://www.prydwen.gg/neverness-to-everness/arcs)

## Client evidence and modeled behavior

`Buff_Fork_Rat_Skill_Lv1` through `Lv5` add `AtkUp` through `Cau_Fork_Rat` and conditionally add `DamageUpGeneralBase` through `Cau_Fork_Rat_BossUp`. The calculators select the refinement curve keys by the equipped tier buff. `Con_IsBoss` calls native `IsBossCharacter`. `weapons.police_rat_v3` applies the live base-ATK-scaled ATK ratio and uses the dummy's authored `boss=true` flag for the additive damage bonus.

The tier buffs grant `GA_ForkTrigger_Rat` on input ID 18. The ability reads `buff_Rat_CD` and uses `GE_ShareCoolDown_rat`. The summon manager applies the 30s `Buff_Fork_Rat_Skill_ShowTime`. The tier buffs also serialize a 10s `buff_bogetedeliwu_CD` duration magnitude with the duration policy omitted. The tooltip describes unconditional stat bonuses and assigns the summon its own 30s duration. The shared cooldown asset uses a global component. Cooldown propagation between multiple wearers remains unverified.

The manager's Blueprint calls `SummonAI`, and `Fork_mon_34_Yellow_BP` has three montage paths. `DT_SkillDamageData` records the related `GE_mon_034_Dmg_BP_fork` row as `DAMAGE_TYPE_NORMAL` and category `F` with empty scaling arrays. The acquired assets leave the full montage-to-packet link, native cadence and hit count unresolved.

Explicit `haniel arc` by the living, active wearer starts the modeled 30s summon and wearer cooldown. The model emits one Physical ATK hit each second from +1s through +30s, reads live wearer and target stats, and continues off field until wearer defeat. Pending owner hits cancel on defeat. A second admission at exact cooldown readiness keeps continuing resources and records a new generation and its own Arc command parent. The input receipt retains the resolved Arc ability under [ADR-0012](../../../decisions/0012-admitted-arc-input-identity.md).

Each modeled tick keeps the previous living dummy or selects the lowest living index. Every living dummy is in range. The train ends when no living dummy remains. A same-time defeat after selection can cancel delivery, with no second selection on that tick. Native recipient selection, damage element behavior and stat capture remain unverified.

## Complete implementation handoff

- **Formula Zone Placements**:
  - Base ATK contributes to character `base_atk` in the additive stat zone: `base_atk = character_base_atk + weapon_base_atk` (512.0).
  - Secondary stat `AtkUp` adds into its corresponding percentage stat zone.
  - Passive modifiers add into their corresponding formula zones (`AtkUp` in ATK%, `DamageUp` in general/elemental damage bonus `M_bonus`).
- **Independent Verification Case**:
  - A level 80 character with 600 base ATK equips level 80 Hethereau's Keeper with 512 base weapon ATK.
    - Base ATK = 600 + 512.0 = 1112.0.
    - Secondary Stat `AtkUp` contributes +27.50% to the baseline stat pool.
    - Passive effect contributions scale with refinement rank T1 through T5 without double-counting base terms.

The shared [two-cycle script](../../../../examples/officer-whisker-cycles.nte) uses a legal A0 Haniel build, explicit Boss/non-Boss dummy assumptions and an ordinary attack before Arc. Activations at 0.887510/60.887510s produce 60 off-field ticks through 30.887510/90.887510s, attributed to their respective commands 1/6. Rust sets compiled ATK and base ATK to 1000 with zero other bonuses: the unconditional ATK and follow-up coefficient give **1150,1468.75,1800,2143.75,2500** noncrit at T1..T5. Retargeting to the explicit Boss dummy gives **1322.5,1725.78125,2160,2626.09375,3125**; its Psyche immunity does not suppress Physical hits. This checks separate live ATK and additive damage zones without duplicating gear in authored stats.

The off-field team-buff test combines Good Boy's 10% ATK and 6% control upgrade on Haniel's 1,000 base ATK with Sakiri's ordinary Burst bonus of 30% of her 1,094 base ATK. It expects `1150 + 160 + 328.2 = 1638.2` during 5–25s. Other Rust checks cover exact-time wearer defeat, target defeat, cooldown continuity and invalid Arc parent links. The source script and its replay exercise both cycles across all five refinements, including retargeted Boss recipients. The web fixture checks Arc transport parity.
