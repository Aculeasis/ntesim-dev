# Elyms

`character:1090` · Cosmos · Crosstalk and Connection Strength

[Damage](#2-damage-packets-dt_skilldamagedata) · [Timing](#4-montage-timing-timer-pauses-htgacomponent_abilitygamepaused-hitpause-and-ranges) · [Effects](#5-core-state-machine-buffs-passives-and-awakenings) · [Costs and resources](#3-cooldowns-costs-and-dt_elymseffectfigure)

Signature weapon: [Echoes on Hold (`weapon:fork_elyms`)](../../weapons/echoes-on-hold/passive.md).

## 1. Identity, Base Stats, and Ability Progression

- **Canonical identity:** `1090` (`090_elyms`), S-rank **Cosmos** (`<Guang>` / 光属性) character wielding a **Solid Arc** (`CHARACTER_GROUP_TYPE_ONE`, matching `weapon:fork_elyms`).
  - `DT_Character["1090"].ElementData` identifies `player_090_elyms_C`, Cosmos, group one, `elyms_lv` and `elyms_Breakthrough`.
- **Base stats:** See [character progression](../../shared/character-progression.md) for innate stats and [weapon progression](../../shared/weapon-progression.md) for the Arc's unconditional stats.
  - The client `elyms_base` row also records `UnbalReduceNatur=100`, `UnbalReduceReset=200`, `TenacityRecoverSpeed=10` and `TenacityResetTime=3`. Its `StrengthUseEfficiency`, `StrengthGetEfficiency` and `SumCosmosEfficiency` are all 1. These fields are outside the character stat projection.
- **Ability slots (`DT_CharacterAbilityConfig["1090"]` & `DT_CharacterAbilityEffectConfig`):**
  - Proactive (`AbilityIndex 1..4`): `GA_Elyms_Melee` (Normal Attack / Crosstalk / Branch / Aim / Plunge; tag `Ability.Melee`), `GA_Elyms_Skill` (Counting Electric Sheep: *The Ones Who Left*, *Intermittent Existence*, *Goodbye to You*; tag `Ability.Skill`), `GA_Elyms_UltraSkill` (+ `GA_Elyms_UltraSkillB` ST override; *Do You Get Deja Vu*; tag `Ability.UltraSkill`), `GA_Elyms_QTE` (*I'm Here*, Support Skill).
  - `DT_CharacterAbilityConfig["1090"].PassiveAbilityList[1]` binds `GA_Elyms_Passive1` and `GA_Elyms_Passive2` to `LevelsCostItems[0].RequireTupoLevel` 2 and 4. The simulator grants the passives at the effective breakthrough. Without an explicit cap, levels 31–40 and 51–60 first qualify for Relay Node and Pity System respectively. Explicit caps 40 and 60 qualify even at levels 30 and 50.
  - Non-combat Peculiarity: `GA_Elyms_Passive3` (*You There?* / `在吗在吗`).

## 2. Damage Packets (`DT_SkillDamageData`)

The current `DT_SkillDamageData` rows use `DamageTypeEX = DAMAGE_TYPE_COSMOS` and `DamageSourceCategory` A for Melee, MeleeB, Branch and Aim, X for AirAttack, E for Skills including Skill3Extra, Q for both Ultimates and Remembrance, Z for PerfectEvadeAttack and H for QTE. All have `FixedCritRate = 0`. The 13 `AtkRateBaseArray` entries use zero-based coordinates, so 9 is Lv10 and 10 is Lv11. The `HTGAComponent_FollowSkillLevel` references on MeleeB, UltraSkillB and XieTongSkillA/B follow Melee, UltraSkill, UltraSkill and UltraSkill respectively. R3 excludes QTE. See the [typed packet rows](../../../../crates/data/src/native_damage/elyms.rs) for coefficients and raw gauges.

### 2.1 Normal & Secondary Actions (`GA_Elyms_Melee`, `GA_Elyms_PerfectEvade`, `GA_Elyms_QTE`)

| Damage GE | Skill Label | Asset Tags | Hit Count / Action |
| :--- | :--- | :--- | :--- |
| `GE_Player_Elyms_Melee1_Damage` | Instant Glitch 1 | `State.Damage`, `TriggerParry`, `Melee` | 2 (`BulletActor_ElymsMelee1` x2) |
| `GE_Player_Elyms_Melee2_Damage` | Instant Glitch 2 | `State.Damage`, `Melee` | 2 (`Melee.2` x2) |
| `GE_Player_Elyms_Melee3_Damage` | Instant Glitch 3a | `State.Damage`, `Melee` | 2 (`Melee.3` x2) |
| `GE_Player_Elyms_Melee3_1_Damage` | Instant Glitch 3b | `State.Damage`, `Melee` | 1 (`Melee.3_1` x1) |
| `GE_Player_Elyms_Melee4_Damage` | Instant Glitch 4a | `State.Damage`, `Melee` | 3 (`Melee.4` x3) |
| `GE_Player_Elyms_Melee4_1_Damage` | Instant Glitch 4b | `State.Damage`, `Melee` | 2 (`Melee.4_1` x2) |
| `GE_Player_Elyms_Melee5_Damage` | Instant Glitch 5 | `State.Damage`, `Melee` | 1 (`Melee.5` x1; HitPause) |
| `GE_Player_Elyms_Branch1_Damage` | Interference a | `State.Damage`, `Melee` | 2 (`Branch.1` x2) |
| `GE_Player_Elyms_Branch2_Damage` | Interference b | `State.Damage`, `Melee` | 1 (`Branch.2` x1) |
| `GE_Player_Elyms_Branch3_Damage` | Interference c | `State.Damage`, `Melee` | 1 (`Branch.3` x1; HitPause) |
| `GE_Player_Elyms_MeleeB1_Damage` | Crosstalk 1a | `State.Damage`, `TriggerParry`, `Melee` | 1 (`Melee.1` x1) |
| `GE_Player_Elyms_MeleeB1_1_Damage` | Crosstalk 1b | `State.Damage`, `TriggerParry`, `Melee` | 1 (`Melee.1_1` x1) |
| `GE_Player_Elyms_MeleeB2_Damage` | Crosstalk 2a | `State.Damage`, `Melee` | 2 (`Melee.2` x2) |
| `GE_Player_Elyms_MeleeB2_1_Damage` | Crosstalk 2b | `State.Damage`, `Melee` | 2 (`Melee.2_1` x2) |
| `GE_Player_Elyms_MeleeB3_Damage` | Crosstalk 3a | `State.Damage`, `Melee` | 3 (`Melee.3` x3) |
| `GE_Player_Elyms_MeleeB3_1_Damage` | Crosstalk 3b | `State.Damage`, `Melee` | 1 (`Melee.3_1` x1) |
| `GE_Player_Elyms_Aim_Damage` | Memory Anchor | `State.Damage`, `Branch.AimAttack`, `Bullet`, `Melee` | 1 (`Branch.7` projectile) |
| `GE_Player_Elyms_AirAttack_Damage` | Falling Dream | `State.Damage`, `Branch.AirAttack`, `Melee` | 1 (`AirAttack.1`, +up to 100% height) |
| `GE_Player_Elyms_PerfectEvadeAttack_Damage` | Okay! Shake on It! | `State.Damage`, `PerfectEvadeDamage`, `TriggerParry` | 1 (`Melee.1`) |
| `GE_Player_Elyms_QTE_Damage` | I'm Here | `State.Damage`, `TriggerParry`, `QTE` | 1 (`QTE.1`; HitPause) |

### 2.2 Redirect Skills, Ultimates, and Coordinated Attacks (`GA_Elyms_Skill`, `GA_Elyms_UltraSkill*`, `GA_Elyms_XieTongSkill*`)

| Damage GE | Skill Label | Asset Tags | Hit Count / Action |
| :--- | :--- | :--- | :--- |
| `GE_Player_Elyms_Skill1_Damage` | The Ones Who Left a | `State.Damage`, `Skill.Elyms.Skill1` | 1 (`Skill.1`) |
| `GE_Player_Elyms_Skill1_1_Damage` | The Ones Who Left b | `State.Damage`, `Skill.Elyms.Skill1` | 4 (`Skill.1_1` x4) |
| `GE_Player_Elyms_Skill1_2_Damage` | The Ones Who Left c | `State.Damage`, `Skill.Elyms.Skill1` | 1 (`Skill.1_2`) |
| `GE_Player_Elyms_Skill2_Damage` | Intermittent Existence a | `State.Damage`, `Skill.Elyms.PowerSkill1` | 5 (`Skill.2` x5) |
| `GE_Player_Elyms_Skill2_1_Damage` | Intermittent Existence b | `State.Damage`, `Skill.Elyms.PowerSkill1` | 1 (`Skill.2_1`) |
| `GE_Player_Elyms_Skill3_Damage` | Goodbye to You a | `State.Damage`, `Skill.Elyms.PowerSkill2` | 5 (`Skill.3` x5) |
| `GE_Player_Elyms_Skill3_1_Damage` | Goodbye to You b | `State.Damage`, `Skill.Elyms.PowerSkill2` | 1 (`Skill.3_1`) |
| `GE_Player_Elyms_Skill3Extra_Damage` | R6 Final Extra Hit (per stack `n`) | `State.Damage`, `Skill` | 1 (`Skill3_1` on `Con_Elyms_Lv6ExtraDam`) |
| `GE_Player_Elyms_UltraSkillA1_Damage` | Do You Get Deja Vu (AoE) a | `State.Damage`, `UltraSkill`, `Elyms.UltraskillA` | 3 (`UltraSkill.1` x3) |
| `GE_Player_Elyms_UltraSkillA2_Damage` | Do You Get Deja Vu (AoE) b | `State.Damage`, `UltraSkill`, `Elyms.UltraskillA` | 1 (`UltraSkill.2`; HitPause inside pause) |
| `GE_Player_Elyms_UltraSkillB1_Damage` | Do You Get Deja Vu (ST) a | `State.Damage`, `UltraSkill`, `Elyms.UltraskillB` | 3 (`UltraSkill.1` x3) |
| `GE_Player_Elyms_UltraSkillB2_Damage` | Do You Get Deja Vu (ST) b | `State.Damage`, `UltraSkill`, `Elyms.UltraskillB` | 4 (`UltraSkill.2` x4) |
| `GE_Player_Elyms_UltraSkillB3_Damage` | Do You Get Deja Vu (ST) c | `State.Damage`, `UltraSkill`, `Elyms.UltraskillB` | 1 (`UltraSkill.3`) |
| `GE_Player_Elyms_XieTongSkillA1_Damage` | Remembrance (AoE) | `State.Damage`, `Elyms.XieTongA`, `Nanally.XieTongDamage` | 4 per trigger (x6 max = 24) |
| `GE_Player_Elyms_XieTongSkillB1_Damage` | Remembrance (ST) | `State.Damage`, `Elyms.XieTongB`, `Nanally.XieTongDamage` | 4 per trigger (x6 max = 24) |

A full Instant Glitch chain gives 31.098 raw Cycle and a full Crosstalk chain gives 14.801. The UI rounds them to 31 and 15 respectively.

## 3. Cooldowns, Costs, and `DT_ElymsEffectFigure`

- **Cooldowns (`CoolDwonCurveTable`):**
  - `GA_Elyms_Skill = 16.0s` (Lv1..7). Only base `Skill1` (*The Ones Who Left*) pays this cooldown (`CoolDown.Player.Skill.ShortPress`). Both `Buff_Elyms_PowerE1Dur` and `Buff_Elyms_PowerE2Dur` set `bIgnoreCoolDown = true` on `GA_Elyms_Skill` via `HTAssignAbilityExtraInfoGEComponent`, so `Skill2` (*Intermittent Existence*) and `Skill3` (*Goodbye to You*) ignore and do not wait on the 16 s cooldown.
  - Both `GA_Elyms_UltraSkill` and `GA_Elyms_UltraSkillB` bind the same 20 s `GA_Elyms_UltraSkill` row and `CoolDown.Player.UltraSkill.F` tag. The separate `GA_Elyms_UltraSkillB` row is unused by these variants.
- **Costs (`DT_GameplayAbilityCostData`):**
  - `GA_Elyms_Evade` uses the [shared stamina rules](../../shared/energy-and-gauges.md#account-stamina) and `HTGAComponent_EvadeCoolDown`. Both successful jumps require `Buff_ExtremeEvade`. At unit cost, a paid Critical Dodge takes stamina from 20 to 5 and back to 20.
  - `GA_Elyms_UltraSkill` / `GA_Elyms_UltraSkillB`: `GACost = 100.0` Ultimate Energy.
- **`DT_ElymsEffectFigure` (all 50 keys extracted):**
  - `ElymsPowerE1Dur = 12.0s` (`Buff_Elyms_PowerE1Dur` window for `Skill2`).
  - `ElymsPowerE2Dur = 6.0s` (`Buff_Elyms_PowerE2Dur` window for `Skill3`).
  - `ElymsERecoverEnergy = 100.0` (`Buff_Elyms_QRecoverEnergy` Cycle Energy gain on `Skill1` cast).
  - `ElymsP1ToP2Stack = 1.0`, `ElymsP2ToP3Lv2Stack = 3.0` (Optical Illusion gained on Weak->Med, and Med->Strong when **A3** is unlocked; base stack limit without A3 is `1`, raised to `4` by A3).
  - `ElymsPowerE2DamUpDur = 15.0s`, `ElymsPowerE2CoefModify = 1.0` (`+100%` DMG Ratio multiplier via `CoefModify` per Optical Illusion stack for `Skill3`), `Elyms_Buff_Elyms_PowerE2DamUpCnt = 4.0`, `Elyms_Buff_Elyms_TotalPowerE2ConsumedStack = 4.0`.
  - `ElymsXieTongCoefModify1 = 0.5` (Med AoE Q), `ElymsXieTongCoefModify2 = 0.5` (Med ST Q), `ElymsXieTongCoefModify3 = 1.0` (Strong AoE Q), `ElymsXieTongCoefModify4 = 1.0` (Strong ST Q), `ElymsXieTongCoefModify5 = 0.5` (Med AoE Remembrance), `ElymsXieTongCoefModify6 = 0.5` (Med ST Remembrance), `ElymsXieTongCoefModify7 = 1.0` (Strong AoE Remembrance), `ElymsXieTongCoefModify8 = 1.0` (Strong ST Remembrance).
  - `ElymsQAtkUp = 0.2` (`20%` of Elyms's `AtkBase`), `ElymsQAtkUpLevelExtra = 0.0` (`Cau_Elyms_QAtkBuff`), `ElymsQZhuijiUp = 0.1` (`+10%` Follow-up Attack DMG), `ElymsQAtkUpDur = 20.0s`.
  - `ElymsXieTongAPer = 3.0s`, `ElymsXieTongAMax = 6.0`, `ElymsXieTongBPer = 3.0s`, `ElymsXieTongBMax = 6.0`.
  - `ElymsPas2Def = 0.1` (`Buff_Elyms_Passive2` -> `+10% CritDamageBase`).
  - Both entries in `DT_ReactionExtendDataTable["1090"].ReactionDataArray` require `Buff_Elyms_Passive1`, granted by `DT_CharacterAbilityEffectConfig`. Remora uses `ApplyDelay = 7.5` and `TriggerCooldown = 7` seconds. Charge uses `GE_Reaction_GuangLingXiang_1090`, whose stack limit is 8. Its `DT_ReactionEffectFigure` curves `Reaction_GuangLingXiang5_DamageUpCosmosBase_1090` and `Reaction_GuangLingXiang5_Time_1090` give 0.0375 and 30 s. These match the English and Chinese `GA_Elyms_Passive_1_des` texts. The extension row’s free-text description instead gives 5% for 3 s. The GE bindings take precedence.
  - Awakenings (with `.uexp` attribute-name traps verified): `ElymsLv1DamUp = 0.1` (`ElymsLv1Dur = 20.0s`), `ElymsLv2CritDamageUp = 0.05` (actually modifies **`DefIgnore`** on `Buff_Elyms_PowerE2DamUp`, gated by `Con_Elyms_Lv2`), `ElymsLv3ExtraQCoefModify = 0.3`, `ElymsLv4Def = 0.2` (`ElymsLv4DefDur = 20.0s`, actually modifies **`CritDamageBase`** on `Buff_Elyms_Level4_1`), `ElymsLv5ECoefModify = 1.0`, `Elyms_Lv5CD = 30.0s`, `ElymsLv6XieTongDamUp = 0.25` (`ElymsLv6XieTongDamUpDur = 20.0s`), `ElymsLv6ExtraXiShu = 1.0`, `ElymsLvExtraPenetrateGeneral = 0.12` (`DamagePenetrate*`). (Unused/zero rows: `ElymsLv1Mag = 0.0`, `ElymsLv3Reaction1/6 = 0.0`, `ElymsLv6ExtraXieTongCoefModify = 0.0`.)

## 4. Montage Timing, Timer Pauses (`HTGAComponent_AbilityGamePaused`), HitPause, and Ranges

### 4.1 Timer-Pause Architecture (`HTGAComponent_AbilityGamePaused`)

Unlike standard characters that only attach `HTGAComponent_AbilityGamePaused` to Ultimate abilities, Elyms attaches it to **both** `GA_Elyms_UltraSkill`/`GA_Elyms_UltraSkillB` **and** `GA_Elyms_Skill`:
1. **`GA_Elyms_UltraSkill` (AoE Q) & `GA_Elyms_UltraSkillB` (ST Q):**
   - `HTGAComponent_AbilityGamePaused_0` triggers with `TriggerEndEventTags = ["Event.Montage.Player.Common.EndAbilitySkill"]`.
   - `Elyms_UltraSkill` & `Elyms_UltraSkill2` both hold `BP_CantChangePlayerNS_C`, `NotifyState_LimitPassiveSkillEffect`, `BP_ANS_PlayCameraSequence_C` (at `3.0s`, `BP_CantChangePlayerNS_C` at `0.0s`), and emit `EndAbilitySkill` at **`5.499266s`** (`5_499_266 us`) (`BP_TriggerEndAbilityEffect_C` at `5.569568s` / `5.566667s`).
   - *Model note:* This long `5.499266s` pause covers the full `Do You Get Deja Vu` animation/cinematic (`3.0s` sequence inside the montage, first hit at `3.124s`).
2. **`GA_Elyms_Skill` (`Skill2` / `Skill3` ONLY):**
   - `HTGAComponent_AbilityGamePaused_0` has `ActiveRequirement` = `AnyRequirementMet` with 2 sub-requirements (section checks corresponding to `Skill2` and `Skill3`), and `TriggerEndEventTags = ["Event.Montage.Player.Common.EndAbilitySkill"]`.
   - **`Elyms_Skill1` (*The Ones Who Left*)** has **NO** `BP_ANS_PlayCameraSequence_C`, **NO** `BP_CantChangePlayerNS_C`, and **NO** `EndAbilitySkill` notify -> **does NOT pause the timer**.
   - **`Elyms_Skill2` (*Intermittent Existence*)** and **`Elyms_Skill3` (*Goodbye to You*)** BOTH carry `BP_ANS_PlayCameraSequence_C`, `BP_CantChangePlayerNS_C`, `NotifyState_LimitPassiveSkillEffect`, `BP_AddLooseGameplayTagsNS_C` (`State.CantbreakSkill`, `State.Property.ImmuneDamage`, `State.Property.ImmuneAniState`, `State.Property.CantUseEvade`), and emit `Event.Montage.Player.Common.EndAbilitySkill` at **`1.719655s`** (`1_719_655 us`), ~`50ms` after `BP_TriggerEndAbilityEffect_C` (`1.669059s` on `Skill2` / `1.666238s` on `Skill3`) and `BP_CanBreakSkill_C(Move/AnySkill/Jump)` (`1.666549s` / `1.666667s`).

### 4.2 HitPause (`HitPauseData`), Projectiles, and Montage Notifies

- **HitPause (`HitPauseData`):**
  - `GE_Player_Elyms_Branch3_Damage`: `0.02s @ rate 0.01` (`19_800 us` lost progress on final `Branch.3` hit at `0.533002s`, before `0.649976s` `EndAbility`).
  - `GE_Player_Elyms_Melee5_Damage`: `0.03s @ rate 0.01` (`29_700 us` lost progress on `Melee.5` hit at `0.605117s`, before `0.632180s` `AddE` / `1.305152s` `EndAbility`). Note `19_800` / `29_700 us` are lost montage-clock progress if hits connect.
  - `GE_Player_Elyms_QTE_Damage`: `DelayTime = 0.0167s`, `0.02s @ rate 0.1` (`18_000 us` lost progress after `0.747546s` hit, before `1.246321s` `EndAbility`).
  - `GE_Player_Elyms_UltraSkillA2_Damage`: `0.05s @ rate 0.03` (`48_500 us`, occurs at `4.616667s` inside the Ultimate game-pause window).
- **Projectiles:**
  - `Melee1` (`AppearMelee` / `Appear_Parry` / `MeleePre`): spawns `BulletActor_ElymsMelee1` at `0.131303s` (`Melee.1`) and `0.307749s` (`Melee.1_1`); `ProjectileNormalAccSpeed` has `DelayTime = 0.068s`, `NormalAccSpeed = 1,000,000.0`, `MaxSpeed = 16,000.0`, homing `InitOpenTrack = true`.
  - `Aim` (`Elyms_AimFire`): spawns `ElymsBranchProjectile` at `0.048313s` (`InitialSpeed = 40,000.0`, `MaxSpeed = 50,000.0`).

**Montage event bindings (`Animation/Skill/*.json`).** The [timing
profile](../../../../crates/content/src/characters/elyms/clock/profile.rs),
[input gates](../../../../crates/content/src/characters/elyms/clock/cancel.rs)
and [event bindings](../../../../crates/content/src/characters/elyms/clock.rs)
give exact modeled coordinates. Native sequence lengths include unused tails.

- Ordinary `JumpSection` source starts for transitions to `Melee2` through
  `Melee5` are 0.084138, 0.083026, 0.0846045 and 0.081980 s, with frame
  offsets 23, 25, 65 and 28. The two Crosstalk starts are 0.0846045 and
  0.081980 s with offsets 22 and 18. The standalone Skill markers at
  0.955727 s on `Melee4` and 0.943447 s on `MeleeB3` are distinct from the
  earlier AnySkill markers.
- `Melee.Elyms.AddE` follows the final ordinary Normal hit but precedes the
  last `MeleeB3` hit. `Interference` requests `Branch.1`, `Branch.2`,
  `Branch.1`, then `Branch.3`. The Aim projectile uses `Branch.7`; the
  landing uses `AirAttack.1`. Riposte's `EndAbilitySkill` cleans up the
  buffer separately from the ordinary recovery boundary. The back Dodge
  Move marker is at 0.583301 s.
- `Skill1` requests `Skill.1` and four `Skill.1_1` hits before `AddE`, then
  one `Skill.1_2`. `Skill2` has two `Manage` markers, the first conditional
  on R3; Skill3's `Manage` precedes `Skill.3_1` and the conditional R6
  extra. The final AoE Ultimate hit uses `UltraSkill.2`; single-target
  Ultimate has four such contacts and a separate `UltraSkill.3` final hit.
- Remembrance's source `Elyms_XieTongA` / `B` montages emit `UltraSkill.1`
  at 0.254680 / 0.326896 s. The `PlayerElymsXieTongA` actor config declares
  a 0.12 s period, cap four, immediate trigger and 2 s lifetime. Use the
  [owner timer](../../../../crates/content/src/characters/elyms/on_the_line.rs)
  for simulated off-field delivery.

#### Incoming damage

The [simulator ignores these client immunity windows](../../shared/incoming-damage-harness.md#scope-of-scripted-hits).

Replacement or switching ends montage-bound protection. `GA_Elyms_Evade` and `GA_Elyms_PerfectEvade` use the shared [Dodge windows](../../shared/incoming-damage-harness.md#immunity-and-field-exit). Evade removes any previous `Buff_ExtremeEvade_Property`. Jump preserves the timers.

- Riposte emits `Melee.2` at entry. Its owner-targeted effect grants `Buff_ExtremeEvade_Property_Long` for up to 1 s. The `Atk` transition removes detection. `Common.EndAbilitySkill` removes the long protection at 651798 µs, before recovery at 651818 µs. A front Critical Dodge followed by Riposte at 644758 µs therefore protects through the original 800000 µs deadline and up to 1296556 µs if uninterrupted.
- `GA_Elyms_QTE` inherits `GA_QTEBase` immunity. Both Ultimates grant `Buff_UltraSkill_ImmuneDamage` directly. `Common.EndAbilitySkill` removes it at 1368357 µs for QTE (1386357 with contact) and 5499266 µs for Ultimate (5547766 for connected AoE). QTE recovery and switch open earlier.
- Skill2/3 grant the same damage immunity tag from 0 to 1683333 µs via `BP_AddLooseGameplayTagsNS.Received_NotifyBegin` and `Received_NotifyEnd`. This leaves 36322 µs before the cinematic release. Skill1 has no such grant.

#### Follow-up input and direct switch

- Round montage `LinkValue` to the nearest microsecond using the stored single-precision value. For example, Melee1 recovery at `0.6575555` s is about 657555.52 µs, while the Melee4 hit at `0.4114905` s is just below 411490.5 µs. Combine section start and frame offset before rounding.
- The rate-one grounded combo model uses the reached `BP_JumpSection` start plus `nFrame / 60`. Ordinary Normal advances at 467471, 499693, 1167938 and 548646 µs. Crosstalk advances at 451271 and 381980 µs. The corresponding Pre and Appear attack montages share the first-stage windows. Terminal attacks use completion. Interference uses its own held-input checks and retains completion when entered from another action at Weak Connection. `GA_Elyms_Melee` routes a 0.2 s hold to Branch1. `Buff_Elyms_Authority` grants `GA_Elyms_MeleeB`, whose hold checks advance the Crosstalk chain at Medium and Strong. This agrees with `GA_Elyms_Melee3_des` in English and Chinese. One authored held Normal advances one stage under the normal combo gate. Repeated inputs still require separate commands.
- Jump uses the explicit Jump marker. Automatic Burst uses AnySkill or full completion when it comes earlier. The Skill1 redirect `AddE` opens at 818769 µs, while automatic Skill2 preserves the 821274 µs finisher. Skill2/3 require cinematic release except for [deliberate Ultimate interruption](../../shared/action-timing.md#protection-and-deliberate-interruption). Forward and back Critical Dodge use their Perfect Evade montages for voluntary Jump, Skill and recovery. Their Riposte branches use montage completion in the simulation. The exact interaction between the jump section frame threshold, `0.033s` trigger delay and buffered Normal remains unresolved. The separate Riposte attack can admit Jump or Skill at its start, and Burst at 387993 µs after its damage request. The defensive effects on `GA_Elyms_PerfectEvade` have their own GE transitions on entering `Atk` and at cleanup.
- The QTE uses the `BP_CantChangePlayerNS` end as its direct switch gate. A connected, un-interrupted QTE projects the end to 1033589 µs after entry. Its EndAbility, Move and EndAbilitySkill markers are separate. The Skill2/3 switch bans end at 1648661 and 1647832 µs. The AoE and ST Burst bans end at 5326429 and 5318717 µs. Their direct switch also has to pass `EndAbilitySkill` after 1719655 µs for Skill2/3 or 5499266 µs for Burst. The owner projects reached hit pause once.
- Ordinary and Crosstalk Normals, Branch, Aim, Plunge, ordinary and Critical Dodge, Riposte and regular entry use completion. Skill1 follows the [shared Skill switch rule](../../shared/action-timing.md#redirect-skill-swaps). Skill2 and Skill3 still have to pass the cinematic release above. The native `BP_CanBreakSkill` wrapper supplies no independent swap grant. The regular entry, Dodge-to-ground chain and Riposte-to-ground chain have separate section and delay checks. Those transitions and conditional held routes keep their completion fallbacks. AimFire has no reached Move marker. Its own modeled fire cadence remains 146353 µs. Native buffer priority, the remaining parent switch predicates and flight under cancellation still need evidence.
- The simulator preserves delivered contacts and discards unissued montage requests when a replacement cast, Jump, Dodge, swap or defeat ends the outgoing action. An admitted [early Skill1 switch](../../shared/action-timing.md#redirect-skill-swaps) preserves the cast. For example, switching at 282946 µs leaves four `Skill.1_1` requests, `AddE` and the final `Skill.1_2` request. With no intervening pause, the final hit still occurs at 821274 µs. The modeled Melee1 and Aim projectiles deliver at their spawn checkpoints. Their independent flight and cleanup are outside the stationary-dummy model. Remembrance uses a separate owner-driven timer and packet train across field changes.

#### Target limits

The [default box limit](../../shared/dummy-targets.md#recipient-caps) applies to the Melee1 projectile explosion, the other ordinary and Crosstalk attacks, Interference, Plunge, QTE, the three Skills and the AoE Ultimate. The R6 extra hit uses the final Skill3 hit's scope. Riposte's `DamageRange_Elyms_PerfectAtk` uses 12. Remembrance uses its own 10/1 limits. Direct requests use primary-first order, autonomous requests declaration order. For 13 living dummies, one full Crosstalk chain therefore has at most `(2 + 4 + 4) × 10 = 100` contacts and ten packet resource opportunities.

- **Damage range dimensions:**
  - `Skill1`: Box `HalfSize=(600, 400, 300)`, `Offset/Trace=(600, 0, 0)`.
  - `Skill2` & `Skill3`: Box `HalfSize=(700, 800, 600)`, `Offset/Trace=(700, 0, 0)`.
  - `UltraSkill` (both AoE & ST): Box `HalfSize=(1500, 1500, 700)`, `Offset/Trace=(1500, 0, 0)`.
  - `RefreshUltraSkillRange` (target scan for ST vs AoE): Box `HalfSize=(2000, 2000, 2000)`, `ObjectTypes=[3, 12]`.
  - `XieTongA`: Sphere `r=1000`, `MaxCount=10`; `XieTongB`: Sphere `r=1000`, `MaxCount=1`.
  - `SearchRange_Elyms_XieTong`: Sphere `r=1500`, `MaxCount=1`.

## 5. Core State Machine, Buffs, Passives, and Awakenings

### 5.1 Connection Strength (`Buff_Elyms_Authority`), Optical Illusion, and Skill Redirect Flow

1. **Three Connection Strength states (`Buff_Elyms_Authority` stacks):**
   - **Weak (`0` stacks):** Default on battle start, after casting `Do You Get Deja Vu`, or upon leaving combat (`BUFF_LEAVE_BATTLE` removes `Buff_Elyms_Authority`). Basic Attack has five stages of `Instant Glitch` (`GA_Elyms_Melee`). **Observed simulator rule:** combat entry grants no `Buff_Elyms_PowerE1Dur`, so the first Skill is `The Ones Who Left` (`Skill1`); its `AddE` at `0.818769s` grants the `12.0s` `Skill2` window if Elyms is still Weak. This intentionally differs from `CharacterTeachGuide` / CN tutorial text (*"入战时，强化技能「不连续的存在」直接处于可施放状态"*), which claims `Skill2` is immediately available for `12s` on entry.
   - **Medium (`1` stack):** Reached from Weak via `Intermittent Existence` (`Skill2`) or on-field `I'm Here` (`GA_Elyms_QTE`). Basic Attack switches to three stages of `Crosstalk` (`GA_Elyms_MeleeB`). Entering Medium from Weak grants **`Optical Illusion`** (`Buff_Elyms_PowerE2DamUp`, `1` stack, `15.0s` duration; `Buff_Elyms_Authority` `BUFF_EVENT_BEGIN` also removes `Buff_Elyms_PowerE1Dur`).
   - **Strong (`2` stacks):** Reached from Medium via `Goodbye to You` (`Skill3`, unlocked for `6.0s` by the `AddE` notify of Crosstalk stage 3 at `0.617396s`, before its last hit at `0.665314s`, or instantly via R3).
2. **`GA_Elyms_Skill` Redirect Logic:**
   - **At Weak without `PowerE1Dur`:** Casts **`The Ones Who Left` (`Skill1`)** -> puts `GA_Elyms_Skill` on `16.0s` CD -> `Buff_Elyms_QRecoverEnergy` adds **`+100` Cycle Energy** (instant Cycle readiness), `AddE` (`0.818769s`) grants `Buff_Elyms_PowerE1Dur` (`12.0s`, `bIgnoreCoolDown=true`).
   - **With `PowerE1Dur`** at Weak, `Intermittent Existence` removes the permission and pauses the World clock for 1.719655 s. Each `Skill.Elyms.Manage` applies one Authority stack via `GA_Elyms_Skill.OnReceiveEvent` and its effect container. Normally the 605117 µs event grants Medium. At R3 a conditional event at 604148 µs grants Medium, then the 605117 µs event grants Strong. The first reached event refreshes Ultimate targeting and clears `bRefreshUltraSkill`.
   - **At Medium or Strong without `PowerE2Dur`:** Can still cast **`The Ones Who Left` (`Skill1`)** if off its 16 s CD to refill `100` Cycle Energy (however `PowerE1Dur` cannot apply while `Authority` is active, per `Con_Elyms_NotHaveAuthorityBuff`), which explains why C0 rotation is `QTE (Weak->Med) -> E (Skill1, +100 Cycle) -> Crosstalk B1-B3 -> E (Skill3, Med->Strong) -> Q`!
   - **With `PowerE2Dur`** at Medium or Strong, `Goodbye to You` removes the permission and consumes Optical Illusion at cast for +100% DMG Ratio per stack. It stores up to four consumed stacks and pauses the World clock for 1.719655 s. Its `Manage` notify at 1137738 µs upgrades Medium to Strong and scans for the Ultimate after the first five hits, 48366 µs before the final hit. The cast therefore cannot consume the three new A3 stacks earned at that notify.
   - [Hotori's playback](../hotori/time-stop-resource-and-cooldown.md) executes the recorded redirect without paying another PowerE permission or starting a cinematic. Manage advances live Connection. Skill3 consumes current Optical Illusion, which can be zero.
3. **Ultimate (`Do You Get Deja Vu`) & Coordinated Attack (`On the Line` / `Remembrance`):**
   - Skill2, Skill3, and QTE invoke `RefreshUltraSkill`, which checks `RefreshUltraSkillRange` at that action. A scan of one living target selects single-target `GA_Elyms_UltraSkillB`; any other count selects AoE `GA_Elyms_UltraSkill`. The Ultimate uses the last scan and always uses AoE at Weak Connection.
   - `Cau_Elyms_Authoriy_SkillCoef` scales both `Do You Get Deja Vu` and subsequent `Remembrance` DMG Ratios by Connection Strength snapshot at cast time (`LastAuthorityOnUltraSkillActivated`): Weak `+0%`, Medium `+50%` (`+0.5`), Strong `+100%` (`+1.0` `CoefModify`).
   - Grants team `Buff_Elyms_QAtkBuff` for **`20.0s`**: **`+20%` of Elyms's `AtkBase`** (`+132` ATK at Lv80 S6 without weapon) + **`+10%` Follow-up Attack DMG** (note `ATK` bonus uses Elyms's `GetAtkBase()`, which includes Base Character ATK + Weapon Base ATK!).
   - Grants **`On the Line`**: while Elyms is **off-field**, automatically spawns `GA_Elyms_XieTongSkillA` (AoE) or `B` (ST) every **`3.0s`** up to **`6` triggers**; each trigger spawns `DamageActor` (`Period=0.12s`, `4` hits). The modeled timer triggers on field exit and then every 3 s off field. `player_090_elyms.ElymsLogicObj.bActivateXieTongSkillImmediately = true` supports the immediate first trigger. Re-entry pauses the modeled timer. Exact native resume timing remains unresolved. Deals `Follow-up Attack` DMG (`Ability.Player.Nanally.XieTongDamage`). Connection Strength resets to Weak on Ultimate cast.

### 5.2 Passives and Awakenings (`1090AwakenEffect.json` & `Upgrade/*`)

- **Passive 1 (`Relay Node` / `中继节点`) from breakthrough 2:**
  1. *Charge Enhancement:* Each eligible Ultimate Energy gain by the **active character** grants the team `+3.75%` Cosmos DMG and refreshes the `30s` duration, up to `8` stacks (`+30%`). A grant that fills the pool and partly overflows counts once. A grant to an already full pool neither adds a stack nor refreshes the duration.
     - Observed Skill damage at full energy supports this rule for ordinary hits and Shinku's Defiant Spirit. The simulator applies the same cap rule to eligible reaction, kit and equipment grants. Starting energy and off-field-only grants do not count.
     - Below capacity, the model counts ordinary hit energy even when it only increases [fractional carry](../../shared/energy-accounting.md). Shinku's own hit requires an increase in whole Defiant Spirit. Gameplay evidence does not settle these fractional cases.
  2. *Remora Enhancement:* When any ally applies **Remora**, Elyms reapplies **Remora** to the same target **`7.5s`** later (`7.0s` ICD; self-applied Remora cannot re-trigger this). Both the `7.5s` delay and `7.0s` ICD operate on relative combat time (`ClockDomain::World`, pausing during `Skill2`/`Skill3`/`UltraSkill` pauses alongside the Remora status itself, rather than advancing on `ClockDomain::Absolute`).
- **Passive 2 (`Pity System` / `保底机制`):** From breakthrough 4, `+10%` Crit DMG (`CritDamageBase += 0.10`) for Elyms.
- **Awakenings & Resonances:**
  - **A1 (`404: Island Out of Reach`):** Casting `Do You Get Deja Vu` grants whole team `+10%` Crit DMG for `20s` per Optical Illusion stack consumed before casting Q (`max 4` = `+40%`), clears accumulated count and refreshes on next Q.
  - **A2 (`200: Nodes Connected`):** `Do You Get Deja Vu` DMG Ratio `+30%` (`CoefModify += 0.30`); `Goodbye to You` ignores `5%` target DEF per Optical Illusion stack consumed (`Buff_Elyms_PowerE2DamUp` `DefIgnore += 0.05/stack`).
  - **A3 (`504: Gateway Timeout`):** Upgrading Medium -> Strong grants `3` stacks of `Optical Illusion`, after Skill3 consumes the existing stacks if it triggered the upgrade. Another Crosstalk finisher can unlock Skill3 at Strong to consume those three stacks. `Optical Illusion` max stacks raised to `4` (and `TotalPowerE2ConsumedStack` max `4`).
  - **A4 (`302: Wish Redirected`):** While Elyms is on the team and alive, whole team gains `+20%` Crit DMG (`Buff_Elyms_Level4` / `4_1`).
  - **A5 (`304: Nothing Has Changed`):** `The Ones Who Left` DMG Ratio `+100%` (`CoefModify += 1.0`); on combat entry, Cycle Energy set to `100` (`30s` CD, max `1` time per battle).
  - **A6 (`301: Moved Permanently`):** Casting `Do You Get Deja Vu` grants Elyms `+25%` Follow-up Attack DMG for `20s` per Optical Illusion stack consumed before Q (`max 4` = `+100%`).
  - **R3 (`For Auld Lang Syne, My Dear`):** `+1` level to Basic / Redirect Skill / Ultimate (Lv10 -> Lv11). Casting `I'm Here` (QTE) or `Intermittent Existence` (`Skill2`) at Weak advances **directly to Strong**, triggering both Weak->Med (`+1` Optical Illusion) and Med->Strong (at A3: `+3` -> `4` stacks total!), and immediately unlocks `Goodbye to You` (`Skill3`) -> enables fast `E (Skill2) -> E (Skill3, 4 stacks) -> Q` rotation!
  - **R6 (`Until Next Time, New Friend`):** Whole team ignores `12%` All Resistances while Elyms is alive (`Buff_Elyms_LevelExtra6_1`). On the final hit of `Goodbye to You`, if Optical Illusion was consumed, deals `1` extra hit of `GE_Player_Elyms_Skill3Extra_Damage` (`Lv10 335.8%`, `Lv11 362.7%`, with `CoefModify = 1.0 * (stacks - 1)`, i.e. `335.8% * n_stacks`, or `1450.8%` at Lv11 & 4 stacks).

- **`Buff_Elyms_QAtkBuff` whole-team & Follow-up verification:** Although `GA_Elyms_UltraSkillB_ef_ElymsQAtkUp_des` says *"Other Allies' ATK Bonus"*, both `GA_Elyms_UtraSkill_des` and `Cau_Elyms_QAtkBuff` + `.uexp` properties confirm `Buff_Elyms_QAtkBuff` grants `+20%` of Elyms's `AtkBase` (`AtkAdd`) **and** `+10%` Follow-up Attack DMG (`ElymsQZhuijiUp = 0.1`, checked via `FollowUpDamage` and `Con_Elyms_isXieTongDamage` matching `Ability.Player.Nanally.XieTongDamage`) to **the whole team including Elyms** for `20.0s` (`OwnerActor == HitActor` only adds `ElymsQAtkUpLevelExtra = 0.0`). On cast (`K2_ActivateAbility` -> `GA_ElymsUltraSkillBase:UltraSkillAddBuffFun`), Elyms also converts `TotalPowerE2ConsumedStack` into `Buff_Elyms_Lv1_1` / `Buff_Elyms_Lv6_1` and clears `TotalPowerE2ConsumedStack` immediately so `Do You Get Deja Vu` itself receives `A1` Crit DMG.
- **Asset & guide caveats verified:**
  - `GE_Player_Elyms_XieTongSkillA1_Damage` / `B1_Damage` carry native asset tag `Ability.Player.Nanally.XieTongDamage` (not `State.Damage.Followup`); `crates/content` must bind both packets to `FOLLOW_UP_DAMAGE_TAG` (`State.Damage.Followup`) in `packet_semantics.rs` (just like Haniel) so `weapon:fork_elyms` (*Echoes on Hold*) counts `Remembrance` as Follow-up Attack DMG.
  - `GA_Elyms_PerfectEvade` and `GA_Elyms_XieTongSkillB` contain dormant cloned `Zankou` (`Buff_Zankou_Level1_C` / `SpreadDotDamage`) checks in `OnReceiveEvent`; they never trigger on Elyms and fall through cleanly to `GA_MontageBase_C::OnReceiveEvent`.
  - Several community web guides misnumber or swap awakenings (e.g., `neverness.gg` places `R3`'s Weak -> Strong jump in `A2`, while some guides mix up `R3` and `R6`). Always follow `1090AwakenEffect` + `elyms_locres_en.json`. *(Also note `A1` / `A6` stack tracking and `R3` Weak -> Strong without `A3` follow canonical individual awakening rules: `R3` without `A3` triggers Weak -> Med `+1` Optical Illusion and Med -> Strong `+0`, remaining capped at `1`.)*
  - `Elyms_Appear` (`1.45s`) transitions to `AppearMelee` / `AppearMeleeB` at `0.049422s` (`nFrame=12`); `Elyms_PerfectEvadeFront` (`1.6333s`) / `Back` (`3.4833s`) jump to `PerfectEvadeAtk` (`4.95s`, `fDelayTriggerTime=0.033s`). `Buff_Elyms_BackendManagement` also carries self-removal on unequip, leaving battle and switching out when `Con_TargetIsNotInFightState` is met. Its current event list has no reaction-based removal.

## Live rotation checks

Read `.elyms.res.connection`, `.elyms.res.optical_illusion` and `.elyms.res.consumed_stacks` separately. Consuming Optical Illusion stores the count for the next eligible Ultimate. `.elyms.power_e1.active` and `.elyms.power_e2.active` report the two redirect permissions. `.elyms.res.on_the_line` counts remaining triggers. The [two-cycle rotation](../../../../crates/content/src/simulation/tests/elyms_actions.rs) checks these values alongside Skill and Burst readiness.

## Implementation references

Delayed Remora checks that Elyms and the target are still alive and cannot retrigger itself. Both Remembrance damage rows carry `State.Damage.Followup`. [Rust checks](../../../../crates/content/src/simulation/tests/elyms_actions.rs)
