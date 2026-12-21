# Zero — client evidence

[Combat reference](action-damage.md) · [Evidence and version limits](../../shared/evidence-applicability.md)

The simulator keeps `character:1046` and `GA_Female046_*` as the shared slot
and progression coordinates. The installed `Ability_046_Male` and
`Ability_051_Female` classes bind distinct effect IDs. Female hits retain
`GA_Female051_*` in their native packet metadata. The armed Skill, extra
hit, Ultimate, plunge and Critical Riposte rows match numerically across
avatars in `DT_SkillDamageData`. The two Normal chains and QTE rows differ.
Some old localization entries under `Female_SkillDes` describe different
passives. The relevant localization for the two implemented passive values is
`Female051_SkillDes`. English and Chinese copies provide a public cross-check
of the descriptions. [English](https://www.kaiden.gg/nte/characters/zero/)
[Chinese](https://www.ntestation.com/%E5%BC%82%E8%83%BD%E8%80%85%C2%B7%E9%9B%B6)

## Native packet inventory

The [male](../../../../crates/data/src/native_damage/female046.rs) and [female](../../../../crates/data/src/native_damage/female051.rs) armed rows
retain the consumed coefficients, categories and gauges. The [contact
sequence](action-damage.md#contacts) maps the reached hits to each action.

### Skill Cycle values in the client

The native armed Skill rows `Skill1_Damage` through `Skill4_Damage` give
`HeterochromeAdd` values of 0.973, 0.973, 6.110 and 6.543, totaling 14.599.
The simulation uses the separate admission-time fill instead.

### Unconsumed rows

| Ability ID | Gameplay Effect Class | Cat | Base Ratio (Lv 1/8/9) | ChargeAdd | Hetero | Unbalance | Description / Inferred Role |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `GA_Female046_UltraSkill_Fantasy` | `GE_Player_Female046_UltraSkill1_boss034_fantasy_Damage` | Q | 12.000 / 12.000 / 12.000 | 0.000 | 0.000 | 1.500 | Fantasy Boss special burst execution |
| `GA_Female046_Melee_UnArmed` | `GE_Player_Female046_unarmed_Melee1_Damage` | A | 0.226 / 0.226 / 0.226 | 1.130 | 1.883 | 0.228 | Unarmed stance basic 1 |
| `GA_Female046_Melee_UnArmed` | `GE_Player_Female046_unarmed_Melee2_Damage` | A | 0.272 / 0.272 / 0.272 | 1.362 | 2.270 | 0.274 | Unarmed stance basic 2 |
| `GA_Female046_Melee_UnArmed` | `GE_Player_Female046_unarmed_Melee3_Damage` | A | 0.323 / 0.323 / 0.323 | 1.614 | 2.691 | 0.325 | Unarmed stance basic 3 |
| `GA_Female046_Melee_UnArmed` | `GE_Player_Female046_unarmed_Melee4_Damage` | A | 0.159 / 0.159 / 0.159 | 0.794 | 1.323 | 0.160 | Unarmed stance basic 4 hit 1 |
| `GA_Female046_Melee_UnArmed` | `GE_Player_Female046_unarmed_Melee4_1_Damage` | A | 0.133 / 0.133 / 0.133 | 0.665 | 1.109 | 0.134 | Unarmed stance basic 4 hit 2 |
| `GA_Female046_Melee_UnArmed` | `GE_Player_Female046_unarmed_Melee4_2_Damage` | A | 0.591 / 0.591 / 0.591 | 2.959 | 4.931 | 0.596 | Unarmed stance basic 4 finisher |
| `GA_Female046_Melee_UnArmed` | `GE_Player_Female046_unarmed_Melee5_Damage` | A | 1.174 / 1.174 / 1.174 | 5.876 | 9.794 | 1.183 | Unarmed stance basic 5 |
| `GA_Female046_UltraSkill_UnArmed` | `GE_Player_Female046_unarmed_UltraSkill1_Damage` | Q | 1.000 / 1.000 / 1.000 | 0.000 | 0.000 | 0.500 | Unarmed burst hit 1 |
| `GA_Female046_UltraSkill_UnArmed` | `GE_Player_Female046_unarmed_UltraSkill2_Damage` | Q | 1.000 / 1.000 / 1.000 | 0.000 | 0.000 | 0.500 | Unarmed burst hit 2 |
| `GA_Female046_UltraSkill_UnArmed` | `GE_Player_Female046_unarmed_UltraSkill3_Damage` | Q | 1.000 / 1.000 / 1.000 | 0.000 | 0.000 | 0.500 | Unarmed burst hit 3 |

### Armed Normal and awakening bindings

`DT_Character.1046` names `player_046_male`, `Female_base` and `Female_lv`.
For the armed 046 bindings,
`char_m_skill_melee2_Montage` requests `Melee.2_1` before `Melee.2`.
The armed `SpawnActorMaps` on Melee is empty, and the fifth section requests
`Melee.8` only. The older shared actor subobjects below do not establish
additional Normal contacts.

For 051, `GA_Female051_Melee.MontageToPlays` selects five
`char_f_skill_melee*` sections. The direct event tags and
`SpawnActorMaps` reach Melee1 through Melee9. Stage two sends Melee.3
once at 400,303 µs. Its `DamageActorFemale051Melee3` uses
`PlayerFemale051Melee3` with zero spawn and trigger delays, trigger on
spawn, a 0.12 s period, 0.35 s duration and a two-trigger cap.
`DT_GameplayAbilityTipsData` lists Melee2 plus twice Melee3. At Normal 10,
the female sequence totals 575.3% ATK across ten hits against 674.8%
across nine male hits. The repeated 1,241 opening crits in the female
recording fit 38.4% ATK, where 46% would give 1,486. The possible 1,086
and 501 pair overlaps other damage and cannot establish the actor lifetime.

The armed QTE 8 rows give 143.4% and 199.3% ATK for female against
129.1% and 213.7% for male. The observed 7,432 second hit favors 051 over
the 7,969 male prediction, with less certain attribution than the Normal
opener. Timing uses each avatar's montage events and input markers at
rate one. The footage does not establish a sustained loop or the native
hit pause propagation.

`1046AwakenEffect` binds A1–A6 and resonance 6 descriptions to
`Female051_SkillDes`. English A1 says lower level while Chinese includes
equal levels. The level predicates below support the latter. The resonance 6
row selects `Buff_Female051_LevelExtra`, whose self QTE-begin event adds
`Buff_Female051_LevelExtra1_1`. Its global component and `AtkUp` modifier use
12% for 20 s. A5's separate QTE-begin carrier adds
`Buff_Female051_Level5_1` with a literal 20 s duration and 10% `AtkUp`.
Both effects have a one-stack limit. A qualifying incoming QTE at time zero
on a 1,000 base ATK Zero with all six nodes thus adds 220 ATK to Zero
and 120 ATK to a teammate with the same base.

### Extra-Skill level predicates and A4 consumer

The installed client requests both `GE_Player_Female046_Skill_Kill_Damage_lv1` and `...lv2` from Skill.1, Skill.2, Skill.3 and the Skill.4 cannon actor. Each GE's `/2/Properties/ApplicationRequirements` selects `Con_FemaleSkill_LV1` / `LV2`; the names **Kill** do not imply an HP threshold or require a target death.

Both extra hits require valid attacker and target ability components and the Skill trigger marker. The first requires a higher attacker level, accepting equality only with A1 and without A6. The second requires A6 and accepts equality with A1. Both need A1 for DEF Ignore. At equal levels A1+A6 admits only the second hit. Against lower-level targets both can qualify at A6.

Ordinary Skill grants the marker at every awakening count. Its 1.25 s duration covers the cannon at 1.131924 s. After damage the marker requests deletion, and Skill end removes it. Native callback order could affect how many hits settle. The simulator consumes the marker on the first eligible connected hit and chooses the 300% effect with A6.

`Buff_Female051_Level4#/1/Properties/CustomApplicationModifierInfos` places **Female_DamUp_LV4** on additive **DamageUpGeneralBase**. That calculator (`#/2`, statements 739..1094) reads owner GetAtkBase and computes `min(base ATK * Female051_LV4_1 * Female051_LV4_2, Female051_LV4_3)`, with saved rows **1, 0.001, 0.25**. This establishes the source stat/zone and cap for the reached consumer; no final-ATK multiplier or independent bonus zone is justified. At base ATK 100/250/1000 its successful magnitude is 0.10/0.25/0.25. Modifier eligibility/capture and historical 1009-versus-1046 description variants must remain explicit.

### Unarmed Skill stamina request

The expansion's `GA_Female046_Skill_UnArmed#/5/Properties/EffectContainerMap` maps **Event.Montage.Player.Common.Display** to owner-targeted `Buff_Female046_SkillEnergyCost`. That effect (`#/2/Properties/Executions`) names **StrengthExecution** with a Source/snapshot additive SkillCoefficient custom magnitude from `Calc_Female_Unarmed_EngergyCost`. The warning-free calculator (`#/2`) returns explicit **-35** on a successful OwnerActor player cast; it does not inspect target level, MaxHP or Ultimate Energy. The source is thus a stamina mutation request, not a 35 Ultimate Energy cost or an energy grant implied by the asset name. Native affordability, efficiency, settlement frequency/refund and natural unarmed form admission remain open. No cost is inferred for other unarmed actions.

### Charge healing basis and avatar lookup

Initial `GE_Reaction_GuangLingXiang_1009#/2/Properties/Executions` names **CustomReplyHealthExecution**, supplying Source/snapshot additive SkillCoefficient from `Cau_GuangLingXiang1_Female`. Its warning-free `#/2` helper casts **OwnerActor** to player, validates its player state, and reads `Reaction_GuangLingXiang1_Recover_1051=0.5` at coordinate 0. It first looks up the configured **Female="1051"** party character; if valid it returns **that character's GetAtkBase * 0.5**. Only if that lookup is invalid does it attempt **male="1046"** and use that base ATK. It does not select the maximum party ATK, use the recipient's ATK, or read the copied Female_Pas_2 handles/Adler tag container into the result. A valid chosen base ATK 1000 supplies **500**, even if final ATK is 1500.

The carrier declares HasDuration scalar **1**, period **2**, AggregateByTarget, limit 1 and NeverRefresh. Those values do not prove two-second repeated healing or a single heal without the native immediate-execution/caller context. The selected 1046 reaction row legitimately names the 1009 asset; the variant lookup and delivery/recipient/zero-energy callback policies remain explicit.

### Damage-trigger caller joins

Read the configuration tuples using the [shared field order and scheduler limits](../../shared/action-timing.md#damage-trigger-actor-configuration-recovered-october-18).

| Caller subobject / event suffix | DamageTriggerConfigID | Configuration tuple | Selected damage effect class(es) |
| --- | --- | --- | --- |
| GA_Female046_Melee#/7; projectile/spawn entry | PlayerFemaleMelee9 | (0.0, 0.0, 0.15, 1.35, 7, true) | GE_Player_Female_Melee9_Damage |
| GA_Female046_Melee#/8; projectile/spawn entry | PlayerFemale051Melee3 | (0.0, 0.0, 0.12, 0.35, 2, true) | GE_Player_Female051_Melee3_Damage |
| GA_Female046_Skill#/5; Skill.4 | PlayerFemaleSkill4New | (0.0, 0.0, 0.0, 2.5, 1, true) | GE_Player_Female046_Skill4_Damage, GE_Player_Female046_Skill_Kill_Damage_lv1, GE_Player_Female046_Skill_Kill_Damage_lv2 |
| GA_Female046_Melee_UnArmed#/7; projectile/spawn entry | PlayerFemaleMelee9 | (0.0, 0.0, 0.15, 1.35, 7, true) | GE_Player_Female_Melee9_Damage |
| GA_Female046_Melee_UnArmed#/8; projectile/spawn entry | PlayerFemale051Melee3 | (0.0, 0.0, 0.12, 0.35, 2, true) | GE_Player_Female051_Melee3_Damage |
| GA_Female046_Skill_UnArmed#/6; projectile/spawn entry | PlayerFemaleSkill4New | (0.0, 0.0, 0.0, 2.5, 1, true) | GE_Player_Female051_Skill4_Damage, GE_Player_Female051_Skill_Kill_Damage_lv1, GE_Player_Female051_Skill_Kill_Damage_lv2 |

The 046 armed/unarmed Melee actors explicitly select shared Female_Melee9_Damage and Female051_Melee3_Damage, not newly invented Female046 versions. Their event-map tag could not be joined through SpawnActorMaps in this projection, so the actor container is located without claiming a specific natural Normal input. Armed Skill.4 uses Female046_Skill4_Damage and Female046 kill classes; the unarmed actor instead selects **Female051_Skill4_Damage** and Female051_Skill_Kill_Damage_lv1/lv2. The unarmed event tag has not been joined through this map. Native kill/level conditions remain necessary; these are not three guaranteed simultaneous packets.

### Female/male cue candidates

The corrected external-cue selection reads **12 female/male-folder candidates**, all warning-free, rather than treating the earlier folder whitelist as full-roster coverage. The actual carrier join is **Buff_Female046_PrisonAbility#/2 → GameplayCue.Display.Male.prison → Male_PrisonAbility#/6**. Its OnWhile **#/3 → graph#/1:498** caches **GetOwner as player** and requests **SwitchAnimationMode(1,0.2,false)**. Tick **#/4 → 197** repeats that request only if the current animation-mode byte differs from 1; OnRemove **#/2 → 661 → 10** resolves GetOwner again and requests mode0 with the same 0.2 argument. The numeric animation-mode values and blending input do not establish armed/unarmed ability arbitration, weapon loss or a damage clock. The Female_PrisonAbility name alone is not a substitute for this Male-tag join.

The other candidates supply material/camera/animation and SetCustomTimeDilation requests, without a located Cosmos Cycle/R6 team-ATK producer. In particular their Female Skill1/SkillBoss/slomo tags are not admitted as this current 1046 kit merely by sharing a folder or name. The [awakening carrier](#armed-normal-and-awakening-bindings) triggers R6. Cosmetic curves do not establish action durations. Sources: `cue-zero-functions.txt` and `cue-supplemental-joins.json`.

## Verification and provenance

- The [male](../../../../crates/data/src/native_damage/female046.rs)
  and [female](../../../../crates/data/src/native_damage/female051.rs) packet rows
  and [owner parameters](../../../../crates/content/src/characters/zero/parameters.rs)
  retain the exact scalars.
- [Continuing rotation tests](../../../../crates/content/src/simulation/tests/ordinary_hit_energy/zero_continuation.rs),
  [Skill and first-hit tests](../../../../crates/content/src/simulation/tests/zero_first_hit.rs)
  and [Burst tests](../../../../crates/content/src/simulation/tests/zero_burst.rs)
  exercise the executable model. Earlier [energy](../../../../reviews/q10-energy-ledger/zero-continuing-energy.json)
  and [Normal](../../../../reviews/q10-game-action-binding/zero-normal-chain.json)
  receipts preserve their original scenarios and assumptions.
