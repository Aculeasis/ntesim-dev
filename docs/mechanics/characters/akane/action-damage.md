# Akane Rin

`character:1057` · Lakshana · Rhythm Wave and the two stages of Sonic Boom

[Damage](#2-damage-packet-inventory-dt_skilldamagedata) · [Timing](#4-montage-timing-projectile-delivery-hitpause-and-cancelswitch-gates) · [Effects](#5-mechanics-state-machine-and-confirmed-behavioral-choices) · [Costs and resources](#3-cooldowns-costs-and-dt_akaneeffectfigure)

Akane Rin uses a Liquid Arc. Her Ultimate grants a second activation.

## 1. Identity, base stats, and progression

- **Native ID / Slug / Name:** `1057` (`057_Akane`) / `akane` / **Akane Rin**.
- **Rarity / Element / Weapon Group:** S-Class (`Orange`), **Lakshana** (`Element::Lakshana`), **Liquid** / `WeaponGroup::Two` (matches already-implemented exclusive Arc `weapon:fork_prism`, *Far Side of the Moon*).
- **Registered Abilities (`DT_CharacterAbilityConfig[1057]`):**
  - Proactive (`CharacterAbilityList`): `GA_Akane_Melee` (index 1, English title **`"Stringblade"`**), `GA_Akane_Skill` (2, **`"Rhythm Wave"`**), `GA_Akane_UltraSkill` (3, **`"Sonic Boom"`** — grants `GA_Akane_UltraSkill_End` `"Sonic Boom"` / `"Ultimate: Sonic Boom - Stage 2"`), `GA_Akane_QTE` (4, **`"Altered Chord"`**).
  - Native GameplayTags (`DT_CharacterAbilityEffectConfig`): `GA_Akane_Melee` -> `Ability.Melee`, `GA_Akane_Skill` -> `Ability.Skill`, `GA_Akane_UltraSkill` -> `Ability.UltraSkill`; `GA_Akane_Passive_1` activates `Buff_Akane057_Passive1`, `GA_Akane_Passive_2` activates `Buff_Akane057_Passive2`. (`GA_Akane_PerfectEvade` -> `Ability.Evade.PerfectEvade`; `GA_Akane_Evade` -> `Ability.Evade`.)
  - `DT_CharacterAbilityConfig[1057].PassiveAbilityList[1]` sets `LevelsCostItems[0].RequireTupoLevel` to 2 for **Perfect Pitch** and 4 for **Starlit Anthem**. The first eligible level caps are 40 and 60 respectively. `DT_CharacterAbilityEffectConfig` activates the corresponding passive buffs. `Player_057_Akane.MingYinLogicObj_0.PlayerAwakenBuffMap` distinguishes those buffs from the innate `Passive3`. Both Sonic Boom stages apply `Buff_Akane_Skill_UltraSkill_passive2`, whose `Con_Akane_Passive2` and `Con_Akane_Level6` check the passive for the ATK and A6 effects. The Anthem ATK buff removes the A6 effect on `BUFF_EVENT_FINISH`.
  - Derived / Reaction / Dodge: `GA_Akane_PerfectEvade` (**Critical Riposte: Featherblade Reverb**), `GA_Akane_Evade`, `GA_Akane_Appear`, `GA_Akane_Skill_instead` + `GA_Akane_Skill_instead_PlayMontage` (**Synced Resonance**), `GE_Reaction_3_new_1057_Damage` (Perfect Pitch Remora proc). Overworld gimmick `GA_Akane_Skill_Gitar` (*Play It by Ear*) is non-combat.
- **Skill upgrade material family (`DT_CharacterAbilityConfig[1057]`):** `SkillUpMaterial_04_lv1..3` + `OrdinaryMonMaterial_04_lv1..3` + `weeklycloneboss_a01_01`.

See [character progression](../../shared/character-progression.md) for base stats, growth and breakthrough values.

## 2. Damage packet inventory (`DT_SkillDamageData`)

The [typed packet rows](../../../../crates/data/src/native_damage/akane.rs) hold the talent curves and raw gauge inputs; the inventory below also identifies two source-only rows. Direct damage uses live ATK and Lakshana RES.

| Packet ID (`GE_*`) | Cat | Owner `GAName` | Hits / Cast Role |
| :--- | :---: | :--- | :--- |
| `GE_Player_Akane_Melee1_Damage` | A | `GA_Akane_Melee` | N1 x2 (and `AppearMelee` x2 / `MeleePre` x2) |
| `GE_Player_Akane_Melee2_Damage` | A | `GA_Akane_Melee` | N2 x2 |
| `GE_Player_Akane_Melee3_Damage` | A | `GA_Akane_Melee` | N3 first 3 hits (`Melee.3` x2 + `Melee.3_1` x1) |
| `GE_Player_Akane_Melee3_1_Damage` | A | `GA_Akane_Melee` | N3 final 4 rapid hits (`Melee.3_2` x4) |
| `GE_Player_Akane_Melee4_Damage` | A | `GA_Akane_Melee` | N4 x1 |
| `GE_Player_Akane_Airattack_Damage` | X | `GA_Akane_Melee` | Stage Dive plunge x1 (+up to 100% fall-height scaling) |
| `GE_Player_Akane_Branch_Damage` | A | `GA_Akane_Melee` | **Unused/legacy** (`0.001..0.003` ATK, 4.100 Charge, 6.800 Cycle, 0.800 Break; no held-basic branch in live kit) |
| `GE_Player_Akane_PerfectEvadeAttack_Damage` | Z | `GA_Akane_PerfectEvade` | Critical Riposte: Featherblade Reverb x1 |
| `GE_Player_Akane_QTE_Damage` | H | `GA_Akane_QTE` | Switch-in QTE: Altered Chord x1 |
| `GE_Player_Akane_Skill_Damage` | E | `GA_Akane_Skill` | Redirect Skill Press: Overtone initial hit x1 (+A3 `CoefAdd`) |
| `GE_Player_Akane_Skill2_Damage` | E | `GA_Akane_Skill` | Redirect Skill Hold: Reverb Field initial hits x2 |
| `GE_Player_Akane_UpgradeSkill_Damage` | E | `GA_Akane_Skill` | Synced Resonance base AoE/base (`Upskill_Short_CoefAdd` added in Overtone; +R3 `CoefAdd`) |
| `GE_Player_Akane_UpgradeSkill_DisplayGE` | E | `None` | **Display-only UI row** for Overtone. At Lv8 it shows 19.281 while the damage calculation gives 17.352 + 1.9281 = 19.2801 |
| `GE_Player_Akane_UltraSkill1_Damage` | Q | `GA_Akane_UltraSkill` | Sonic Boom Stage 1 x10 hits |
| `GE_Player_Akane_UltraSkill2_Damage` | Q | `GA_Akane_UltraSkill` | Sonic Boom Stage 2 x1 hit (+R3 `CoefAdd`) |
| `GE_Reaction_3_new_1057_Damage` | E | `None` | Perfect Pitch Remora-reapply proc x1 (counts as Skill DMG) |

## 3. Cooldowns, costs, and `DT_AkaneEffectFigure`

- **Cooldowns (`CoolDwonCurveTable`):**
  - `GA_Akane_Skill`: **16.0 s** (shared by Press `Overtone` and Hold `Reverb Field`).
  - `GA_Akane_UltraSkill`: **20.0 s**.
  - `GA_Akane_UltraSkill_End`: **0.1 s** (unlocked during `Solo Cadenza` from `t >= 4.0s` until `t < 20.0s`).
  - `GA_Akane_Skill_instead` (**Synced Resonance**) and its `_PlayMontage` ability each serialize `CooldownDuration.Value = 0.1 s`. The latter uses `CoolDown.Player.Skill.Akane`, distinct from Rhythm Wave's `CoolDown.Player.Skill.ShortPress`. English and Chinese `GA_Akane_Skill_des` describe no independent cooldown. The simulator applies no extra admission gate and preserves Rhythm Wave's 16 s cooldown. Both enhanced forms lock input longer than 0.1 s.
- **Costs (`DT_GameplayAbilityCostData`):**
  - `GA_Akane_UltraSkill`: `GACost = 100.0` Ultimate Energy (`ChargeMax = 100.0`). Note `DT_GameplayAbilityCostData` also lists `100.0` on `GA_Akane_UltraSkill_End`, whereas the active gameplay ability `GA_Akane_UltraSkill_End` omits `HTAbilityChargeCost` and `Solo Cadenza` allows free manual Stage 2 casting with zero extra energy cost.
  - `GA_Akane_Evade`: `GAStrengthCost = 15.0` stamina.

### `DT_AkaneEffectFigure` Scaling & Constant Rows

The [typed effect parameters](../../../../crates/content/src/characters/akane/parameters.rs)
hold the full curves. `Calculation_Akane_Upskill_AtkPerUP` adds
`Upskill_Short_CoefAdd` to Synced Resonance at Skill talent in Overtone.
`Upskill_Long_CoefAdd` is zero in Reverb Field. Overtone adds per-packet
`CoefAdd` to ground Normals and Featherblade Reverb at Normal talent, using
the separate `_level5` curves at A5. Stage Dive receives neither this
addition nor Reverb Field's `DamageUpGeneralBase`.

A1's source carrier also declares 60% poise through `SuperArmorCoefficient`.
The legacy `Player_Akane_Level2_DamageUP`, `Player_Akane_Level1_CritBase`,
`Player_Akane_Level3_DamageUP`, `Player_Akane_Level6_GlobleDamageUP` and
`Player_Akane_Level3EX_DamageUP` rows are unreferenced or zeroed by the
active abilities. In `Cau_Reaction3_1057`, the `DT_FemaleEffectFigure`
handles and `Ability.Player.Adler.SkillDamageTag` are unused template
leftovers from Zero's `Cau_GuangLingXiang1_Female`.

[String Energy](../../../../crates/content/src/characters/akane/skill.rs)
is granted once per cast, in the amount set by the first qualifying contact.
The Cycle display rounds the Normal chain's 23.999 to 24 and held Skill's
8.2 to 8; the simulation uses the exact per-hit values.

## 4. Montage timing, projectile delivery, HitPause, and cancel/switch gates

The [contact and recovery profile](../../../../crates/content/src/characters/akane/clock/profile.rs), [cancel gates](../../../../crates/content/src/characters/akane/clock/cancel.rs) and [secondary timings](../../../../crates/content/src/characters/akane/clock/secondary.rs) hold the projected montage coordinates. The Normal combo uses `JumpSection` start plus `nFrame / 60`, or ordinary completion if it opens sooner. Grounded taps after Skill use the applicable AnySkill gate. A funded Q after ordinary tap E uses that same gate. Grounded taps after either Ultimate stage also have to wait for cinematic release.

The separate `HoldToMelee` predicates require Melee held for 16.7 ms and open after 910000 µs for tap E, 1310000 µs for held E, 610000 µs for enhanced Overtone and 1310000 µs for enhanced Reverb. The Ultimate stages use 4050000 and 1570000 µs. The current model covers tap Normals. Held Melee after these casts still needs an owner input binding and validation of the native hold dispatch.

The saved November 24 export binds `GA_Akane_Evade` to `FrontEvade` and `BackEvade`, and `GA_Akane_PerfectEvade` to `PerfectEvadeFront`, `PerfectEvadeBack` and `Atk`. The export manifest records package paths and omits the client build ID. Under the existing `JumpSection` projection, an ordinary dodge into MeleePre opens at 319375 µs front or 350055 µs back. Both Critical Dodge directions reach `Atk` after 250000 µs. Riposte damage is anchored 251899 µs into `Atk`, and the next grounded Normal uses the 416000 µs candidate. The client also configures a 10 ms section trigger delay for MeleePre and the Normal after `Atk`, and 33 ms for the transition into `Atk`. The model uses the section candidates and leaves native buffer and trigger scheduling unresolved, including how long the post-dodge follow-up can be queued. AttackEvade and the separate parry entry variant have no modeled selector.

On the `Atk` section, a ready Skill and Jump can cancel from zero progress. The direct Riposte hit request remains pending until its montage event and is removed by a cancel before contact. Burst uses the 652000 µs AnySkill window, by which point the Riposte contact has resolved. The client also grants a separate protection effect at entry. Ordinary back dodge allows Skill at 166629 µs and uses AnySkill at 383426 µs for Burst. Critical front and back dodge use their respective Skill, AnySkill, Jump and recovery markers. Input admission also checks the destination action's resources and cooldown.

The qualified switch-in QTE uses its explicit 875734 µs switch lock. Both Synced Resonance forms and both Burst stages carry montage-local `BP_CantChangePlayerNS` prohibitions. The enhanced Skill switch locks end at 611700 and 1309400 µs before applicable pause. They are later than the provisional openings and govern admission. Both Burst stages retain ordinary completion pending evidence of the first admissible input. A legal cancel that replaces or ends those montages removes their prohibition. Switching still requires cinematic release. Normal stages, entry Normal, evades, Riposte and Stage Dive use completion fallbacks. Ordinary tap and held Skill provisionally borrow their Jump gates at 422076 and 1229058 µs on the respective reached clocks. Synced Resonance retains the later owner restrictions described above. `AnimNotifyState_SwitchRole` on appearance or airborne entry names a camera modifier. The exports lack a reached direct-switch admission binding for those actions. The bounded model delivers N1 and tap Skill projectiles at their spawn anchors. The modeled Skill requests continue after a provisional early switch. Native projectile flight remains unresolved. Reverb mode and already-applied effects continue on the World clock.

The delivery bindings come from `HT/Content/Characters/Player/057_Akane_fashion2/Animation/Skill/*.uasset` and the corresponding ability defaults:

- **HitPause (`HitPauseData`) audit & lost progress:** `melee_2_Montage` projects 19,800 µs of lost Action progress on each connected hit. `melee_3_Montage` projects 19,800 µs per hit on its first three connected hits and 18,000 µs per hit on the final four. With every hit connected, the totals are 39,600 µs for N2 and 131,400 µs for N3. The damage effects carry these settings in `HitPauseData`. `GE_Player_Akane_UltraSkill1_Damage.HitPauseData` also declares `0.02s @ rate 0.01` for the packet shared by all ten hits. The bounded runtime uses the cinematic clock without adding separate Burst hit pause because the local HitPause interaction with `HTGAComponent_AbilityGamePaused` has no verified playback binding. These contact-pause projections leave World timers unchanged.
- `GA_Akane_Melee` routes `Melee.3_2` to `Melee3_1_Damage`. `GA_Akane_Skill_instead_PlayMontage` routes both `Skill.1_1` and `Display.2` to `UpgradeSkill_Damage`. `GA_Akane_UltraSkill` routes `UltraSkill.2` and `UltraSkill.6` to `UltraSkill1_Damage`, while `GA_Akane_UltraSkill_End` routes `UltraSkill.2` to `UltraSkill2_Damage`. `GE_Player_Akane_Skill_Damage.CustomApplicationModifierInfos` binds `Calculation_Akane_Level3` to `CoefAdd`.
- **Projectile delivery:**
  - `Melee1` / `MeleePre` / `AppearMelee`: `Event.Montage.Player.Melee.1` spawns `BulletActor_AkaneBase` (`InitialSpeed=2000.0, MaxSpeed=3500.0`), whose `ProjectileHitExplodeEffect` delivers Hit 1 (`GE_Player_Akane_Melee1_Damage`, relayed via `DamageRange_Akane_LogicObjTarget`); `Event.Montage.Player.Melee.1_1` delivers direct Hit 2 (`GE_Player_Akane_Melee1_Damage` + `LogicObjTarget`).
  - `Skill` Press (`Overtone`, `skill_1_Montage`): `Skill.3` (`0.342294s`) grants caster mode buff `Buff_Akane057_Skill_short`; `Skill.1_1` (`0.345126s`) spawns `BulletActor_Akane_SoundMark` (`InitialSpeed=4477.1436, MaxSpeed=5049.5483`), whose impact delivers `GE_Player_Akane_Skill_Damage` + `Buff_Akane_Skill_SoundMark`. (Unused `Skill.1` container in `GA_Akane_Skill` is never triggered by `skill_1_Montage`.)
- **Cinematic pause release.** Both `GA_Akane_UltraSkill` and `GA_Akane_UltraSkill_End` include `HTGAComponent_AbilityGamePaused` with `TriggerEndEventTags` set to `Event.Montage.Player.Common.EndAbilitySkill`. Stage 1 fires this event at `4.012833s` in `char_Akane_skill_ultraskill_Montage`. Stage 2 fires it at `1.547001s` in `char_Akane_skill_End_ultraskill_Montage`. The simulator resumes world timers at those markers. The Stage 2 jump gate opens at `1.526601s`, so the jump executes at `1.547001s` and skips the remaining `21.250ms` of recovery.

**Additional source observations.** The saved `Animation/Skill` montages
contain notifies outside the consumed timing profiles. Their sequence lengths
include unused tails and do not establish action recovery.

- Grounded `JumpSection` inputs: `Melee1`, Pre and Appear all target `Melee2`
  from 0.149882 to 0.888861 s with `nFrame=24`. `Melee2` targets `Melee3`
  from 0.171792 to 0.493901 s with `nFrame=14`; `Melee3` targets `Melee4`
  from 0.073024 to 1.036273 s with `nFrame=52`. `Melee4` names `Melee1`
  from 0.500000 to 0.760000 s with `nFrame=12`. The next Normal restarts
  at 700,000 µs of montage progress, before ordinary recovery at 747,497 µs.
  The raw notify spans do not establish measured input windows.
- In `perfectattack_Montage`, `Melee.2` grants the protection at entry.
  `Melee.1` delivers Riposte. The candidate for the next `Melee1` comes from
  the 0.166000–0.833000 s span with `nFrame=15` and a separate 10 ms trigger
  delay. The two ordinary Dodge sections name `MeleePre`, with spans
  0.086042–0.436425 s / 0.083388–0.484589 s and frame offsets 14 / 16.
  Regular `Appear` instead names `AppearMelee` from 0.049422 to 0.358162 s
  with `nFrame=12` and an EndAbility marker at 0.349956 s.
- `qte_Montage` delivers `QTE_Damage` on `QTE.1`. `EndAbilitySkill1` at
  1.138941 s and `EndAbilitySkill` at 1.295967 s are distinct from the
  switch lock and ordinary input gate. The switch lock starts at 0.000100 s,
  as does the separate `BlockMovement` span, which ends at 1.284477 s.
- `skill_2_Montage` opens with `Skill.2`, grants Reverb Field at `Skill.5`,
  spawns the base field at `Skill.2_1` (0.629763 s) and the A3 field at
  `Skill.4` (0.639976 s), then issues the second `Skill2_Damage` at
  `Skill.4_1`. The press montage's `HoldTimeTrigger` is 0.2 s. In both
  Synced Resonance forms, `Skill.1` applies the owner effects before the
  hit on `Skill.1_1` (Overtone) or `Display.2` (Reverb). The montage-local
  passive-effect limits begin at 0.000100 s for both forms.
- Stage 1 emits `UltraSkill.1` and `UltraSkill.4` for visual effects at
  2.694826 and 2.853346 s before the damage requests; `UltraSkill.6`
  delivers the tenth hit and requests HitOut. The separate passive-effect
  limit ends at 4.008655 s for Stage 1 and 1.519570 s for Stage 2. Stage 2
  has a movement lock ending at 1.554679 s, distinct from cinematic release.

### `DamageTriggerActorDataTable` and `DamageRange` / multi-dummy routing

The current `DamageTriggerActorDataTable` includes the following rows. Times are in seconds. A row applies through its referencing spawn configuration.

| `DamageTriggerConfigID` | `DelaySpawnTime` | `DelayTriggerTime` | `Period` | `duration` | `MaxTriggerCount` | `TriggerOnSpawn` | Caller / Role |
| :--- | ---: | ---: | ---: | ---: | ---: | :---: | :--- |
| `BulletActor_AkaneBase` | `0.0` | `0.03` | `0.0` | `1.0` | `1` | `true` | N1 / `MeleePre` / `AppearMelee` projectile |
| `BulletActor_Akane_SoundMark` | `0.0` | `0.03` | `0.0` | `5.0` | `1` | `true` | Press `Rhythm Wave` projectile (`Skill_Damage` + `Buff_Akane_Skill_SoundMark`) |
| `SoundField_AkaneSkill` | `0.0` | `0.03` | `0.0` | `0.0` | `1` | `true` | Hold `Rhythm Wave` field (`GA_Akane_Skill` `HTAbilitySpawnDamageTriggerActor_0`) |
| `SoundField_AkaneSkill_Level3` | `0.0` | `0.03` | `0.0` | `0.0` | `1` | `true` | The A3 actor uses `FieldRadius = 1690.0` and an 8 s pull. `HTAbilitySpawnDamageTriggerActor_2` selects this actor class but uses the base `SoundField_AkaneSkill` config ID |
| `DamageActorAkane_Melee4` | `0.0` | `0.03` | `0.0` | `5.0` | `1` | `true` | N4 display actor for ground and air targets |
| `DamageActorAkane_ProSkill2` | `0.0` | `0.03` | `0.0` | `5.0` | `1` | `true` | Reverb Synced Resonance display actor |
| `UltraSkillField_AkaneSkill` | `0.0` | `0.03` | `0.0` | `25.0` | `1` | `true` | `GA_Akane_UltraSkill` stage field (`UltraSkillField_AkaneSkill`) |

`GA_Akane_Melee.EffectContainerMap[Melee.4]` applies `GE_Player_Akane_Melee4_Damage` directly at 589367 µs. Only `Display.1` at 500000 µs and `Display.2` at 616667 µs reference `Melee4AirTargetEffects` and `Melee4GroundTargetEffects`. Both spawn entries have empty effect containers. The actor's 30000 µs trigger delay belongs to the display path. With every hit connected, the fourth hit stage lands at `549882 + (405125 + 39600) + (896640 + 131400) + 589367 = 2612014 µs` from the first input. Likewise Reverb Synced Resonance delivers its direct `Display.2` hit at 1004348 µs before `Display.1` spawns the actor with an empty effect container at 1038592 µs.

- **Targeting volumes (`DamageRange_Akane_*` & `LockRange_Akane_*`):**
  - Lock ranges: `Melee` `SphereRadius = 1200` (`1200x1200x300`), `AppearMelee` `900`, `Skill_Instend_PlayMontage` `1200`, `Skill` / `UltraSkill` `2000` (`2000x2000x500`), `SoundMark` `5000`.
  - Hitbox volumes: `Melee1` box `100x100x120` (socket-bound), `Melee1_1` swept box `500x200x150` (`Offset X=500`), `Melee2` sphere `800`, `Melee3` box `600x270x200` (`Offset X=550, Z=100`, `MaxCount=12`), `PerfectAtk` box `800x300x200` (`Offset X=700, Z=100`, `MaxCount=12`), `Airattack` box `200x150x120`, `QTE` box `600x600x300` (`Offset X=600`), `Skill2` sphere `800` / box `800x800x800` (`MaxCount=99`), `Skill2_1` box `500x500x300`, `ProSkill2` sphere `800`, `UltraSkill` sphere `1500` (`MaxCount=20`), `UltraSkill2` box `1000x1200x300` (`Offset X=600`), `ShpereSpawnActor` sphere `1200` (`MaxCount=1`), `InstandSkill` (`MaxCount=0`), `LogicObjTarget` (`{}`).
  - Note `AddTargetType = DamageRange_Akane_LogicObjTarget` is attached alongside primary `TargetType` on `BulletActor_AkaneBase` (Melee1) and `GA_Akane_PerfectEvade` (`Featherblade Reverb`), while `Overtone` vs `Reverb Field` relay predicates use `Con_MMO_Akane_Mark` and `Con_MMO_Akane_Field` respectively.
- **Multi-dummy model:**
  - The [primary-first cap](../../shared/dummy-targets.md#recipient-caps) is 20 on each of Stage 1's ten hits and 99 on held Rhythm Wave's `Skill.4_1`. The model keeps Stage 2, the first held hit, Reverb Synced Resonance, Stage Dive and QTE uncapped.
  - Without a relay, `Melee.3`, `Melee.3_1`, `Melee.3_2` and `Melee.4` use `DamageRange_Akane_Melee3.MaxCount = 12`. Critical Riposte uses `DamageRange_Akane_PerfectAtk.MaxCount = 12`. These containers also specify `AddTargetType = DamageRange_Akane_LogicObjTarget`. The model retains the all-living area policy during a mode. Reverb relays across the field once per contact. Overtone routes N1 to the mark and restricts the ratio increase on area hits to the mark. Native selection when the mark lies outside the first twelve targets remains unresolved.

## 5. Mechanics, state machine, and confirmed behavioral choices

1. **String Energy (`0..30`, confirmed behavior), `MingYinLogicObj`, & Basic Chain Preservation:**
   - Gains per qualifying attack stage/cast (managed in native C++ `MingYinLogicObj_0`; per-stage deduplication across multi-tick and multi-target hits is inferred):
     - `Melee 1`: `+1`, `Melee 2`: `+1`, `Melee 3`: `+2` (`Melee3_1 = 0`), `Melee 4`: `+6` -> **10 String Energy per full N1–N4 chain**.
     - `Stage Dive`: `+1`; `Featherblade Reverb` (Crit Riposte): `+2`; `Altered Chord` (QTE): `+4`.
     - `Rhythm Wave` Press (`Overtone`): `+6`; Hold (`Reverb Field`): `+6`.
     - `Sonic Boom` / `Synced Resonance` / `Perfect Pitch`: `+0`.
   - Capped strictly at `30`. `R3` sets String Energy to `30` on battle entry (once per battle).
   - **Dodge / Riposte chain preservation (`ComboSectionMap`):** Dodging (`EvadeForward` / `EvadeBack`) transitions via `BP_JumpSection_C` into `MeleePre` (which chains to `Melee2`), and `PerfectEvade Atk` (`perfectattack_Montage`) preserves the current Basic Attack chain via `ComboSectionMap` (`Melee1->Melee2->Melee3->Melee4->Melee1`, `MeleePre/AppearMelee->Melee2`).

2. **`Rhythm Wave` Forms (`Overtone` vs `Reverb Field`) & Relay (confirmed behavior):**
   - A press shorter than 0.2 s selects Overtone. A hold of at least 0.2 s selects Reverb Field. When Synced Resonance is ready, that hold is rejected.
   - Both forms last `25.0s` (`SoundMarkDuration` / `SoundFieldDuration`) and are mutually exclusive (`AkaneMode_RemoveOpposite`); establishing a new form replaces the old one. Both share the `16.0s` cooldown.
   - **Relay does NOT add extra hits/ticks:**
     - **Overtone (`Buff_Akane057_Skill_short` + target mark):** Single-target focus on the marked dummy; adds `GE_Player_Akane_*_CoefAdd` (`+40%` of base ratio, or `_CoefAdd_level5` `+64%` with A5) to relayed `Stringblade` (`N1..N4`) and `Featherblade Reverb` hits on that target. (`Stage Dive` receives no CoefAdd.)
     - **Reverb Field (`Buff_Akane057_Skill_Long` + field zone):** Relays all `Stringblade` (`N1..N4`) and `Featherblade Reverb` hits in full AoE across all eligible targets in the field with `+60%` (`Skill_Long_DamageUp`) or `+90%` (`Skill_Long_AtkDamageUp_Level5` with A5) additive `DamageUpGeneralBase`.

3. **`Synced Resonance` (`GA_Akane_Skill_instead`, Press-only):**
   - Available only when `String Energy == 30` AND an active `Overtone` or `Reverb Field` is present. Zero cooldown; does not start or alter `Rhythm Wave`'s 16 s cooldown.
   - Under `Overtone`: deals single-target `UpgradeSkill_Damage + Upskill_Short_CoefAdd` (`1125.0%` Lv1 / `2248.89%` Lv10).
   - Under `Reverb Field`: deals AoE `UpgradeSkill_Damage` (`1012.5%` Lv1 / `2024.0%` Lv10) to all enemies in the field.
   - Consumes `30` String Energy **on hit** (0 if missed); preserves the existing `Overtone` or `Reverb Field` without refreshing its remaining 25 s timer.
   - [Hotori's playback](../hotori/time-stop-resource-and-cooldown.md) retains the recorded single-target mark or area attack. The Overtone ratio bonus checks the live mode on contact. Playback spends no String Energy and receives no R6 refund.
   - **R6 settlement order (critical):** On montage (`Proskill_1`: `Skill.1` at `0.423777s` before `Skill.1_1` at `0.429237s`; `Proskill_2`: `Skill.1` at `0.938194s` before `Display.2` at `1.004348s`), `Skill.1` fires before impact. With `R6`, the `10` String Energy refund **must** be settled after `30` energy is spent on a successful hit (`30 -> 0 -> 10`, not capped as `min(30 + 10, 30) - 30 = 0`), and must not grant `+10` if `Synced Resonance` misses; `R6` also grants `+64%` Crit DMG (`CritDamageBase`) for `25.0s`.

4. **`Sonic Boom` Two-Stage Ultimate, Passives, and Out-of-Combat Energy Regen:**
   - **Stage 1 (`GA_Akane_UltraSkill`):** Costs `100` Ultimate Energy, starts `20.0s` cooldown, delivers 10x `UltraSkill1_Damage`, enters **`Solo Cadenza`** (`20.0s`, `+75%` interruption resistance, independent of `Overtone`/`Reverb Field`), and, from breakthrough 4, triggers **`Starlit Anthem`** (`+20%` `AtkUp` for `20.0s`, non-stacking refresh). None of the `Solo Cadenza` buffs (`Buff_Akane_Skill_UltraSkill_Begin`, `Buff_Akane_Skill_UltraSkill_Enhanced`, `Buff_Akane_Show_UltraSkillUI`, `Buff_Akane_Auto_UseEnhancedUltraSkill`) apply `State.Property.ForbidSelfCharge` / `ForbidOthersCharge`, so Akane continues gaining Ultimate Energy from ordinary hits/skills/team energy during `Solo Cadenza` before Stage 2 is cast.
   - **Stage 2 (`GA_Akane_UltraSkill_End`):** Manually castable anytime after `Solo Cadenza` has been active for `>= 4.0s` and before `20.0s` expiration (`0.1s` CD, `0` extra Ultimate Energy). Ends `Solo Cadenza` early, deals 1x `UltraSkill2_Damage`, and, from breakthrough 4, triggers or refreshes `Starlit Anthem` (`+20%` `AtkUp` for `20.0s`). **Never auto-casts on expiry:** both the client tooltip (`GA_Akane_UltraSkill_des` / `GA_Akane_UltraSkill_End_des` / `AkaneCadenza_des`) and gameplay guides explicitly state that if Stage 2 is not pressed manually before `Solo Cadenza` ends at `20.0s`, the second strike is lost.
   - **Out-of-combat passive Ultimate Energy regen (no simulator implementation required; combat-only sim):** Stated only in full `GA_Akane_UltraSkill_des`. Innate character buff `Buff_Akane057_Passive3` (referenced directly by `Player_057_Akane`) adds `Buff_Akane057_BattleState` on initialization (`BUFF_EVENT_BEGIN`) and on leaving combat (`BUFF_LEAVE_BATTLE`), and **removes** `Buff_Akane057_BattleState` on entering combat (`BUFF_ENTER_BATTLE`). While `Buff_Akane057_BattleState` is active (out of combat only), its `1.0s` `BUFF_EVENT_PERIODIC` ticks apply `Buff_UltraSBuff_Akane057_AddEnergy` (`ChargeExecution`, `PParameter1 = 3.0`, `BySelf = true`) -> **+3.0 Ultimate Energy/sec to Akane herself (self-only, does not distribute to teammates, and turns off once combat starts)**. Retained here for completeness only — **does not require implementation** in `ntesim`'s combat-only simulation. In combat, Akane receives team Ultimate Energy from allies normally (`0.6 × ChargeAdd × own ChargeEfficiency` via standard `DT_SkillTeamChargeRelationData`).
   - **Perfect Pitch.** From breakthrough 2, the first team Remora (Cosmos + Lakshana) unlocks the passive for the battle. With a live mode, the first tick occurs three seconds after both conditions hold. Ticks continue every three seconds off field while Akane lives and the mode lasts. Overtone selects the marked living target. Reverb Field selects all living dummies.
   - **Reapplication.** A first application deals no Perfect Pitch damage. A team refresh, including Akane's own tick, can trigger one `GE_Reaction_3_new_1057_Damage` per target per second. The native row has `GAName = None`, category `E` and tag `State.Damage.Skill`. The simulator binds the packet to `GA_Akane_Skill`. It deals 150% ATK as Lakshana Redirect Skill damage and qualifies for [Far Side of the Moon](../../weapons/far-side-moon/passive.md).
   - **Remaining time.** The [simulator](../../../../crates/content/src/characters/akane/passive.rs) samples the old Remora deadline before refresh. The model interprets `GetXiangGuangReactionEightDamageRatio` in whole seconds and adds `min(8, floor(remaining_seconds)) / 5` to the final damage bonus. At 4.6 s the bonus is 80%. With Hathor extending Remora to 12 s, an 8.7 s remainder gives the capped 160%. With 636 ATK and neutral mitigation the latter gives `636 × 1.5 × 2.6 = 2480.4`.

5. **Off-field persistence & switch policy (`on_field_entry` / `on_field_exit`):**
   - Persists and continues ticking on World time when Akane switches out: `Overtone` (`25s` target mark), `Reverb Field` (`25s` zone + A2 `-12%` Lakshana RES), `Perfect Pitch` permanent battle enablement (and its `3.0s` Remora ticks while she stays alive), `String Energy` (`0..30`), `Starlit Anthem` (`+20% ATK`, `20s`, + A6 `16%` DEF Ignore), `A1` DEF/Poise (`15s`), `A4` (`+30%` Crit DMG, `15s`), `R6` (`+64%` Crit DMG, `25s`), and `Solo Cadenza`'s `20s` World timer (though Stage 2 can only be pressed when Akane is active on field before expiry).
   - Resets on field exit: `normal_stage` (`N1..N4` combo index) via standard `character.reset_normal_chain()`, and finite active montage replay clocks follow `ReplayClock`.

6. **Awakenings (`1057AwakenEffect`, identity-gated `A1..A6` and count-gated `R3`/`R6`):**
   - **A1 (*After-School Tabs*):** Casting `Synced Resonance` heals Akane for `1000%` Base ATK (`Calculation_Akane_Treat`) and grants `+50%` DEF + `60%` Poise for `15.0s`.
   - **A2 (*Capo On*):** Targets affected by `Overtone` or inside `Reverb Field` suffer `-12%` Lakshana RES (`Player_Akane_DamageRseistBase = -0.12`). (`Upgrade/Level2/Buff_Akane057_Level2_Damageup` is unused.)
   - **A3 (*Shade Capsules*):** Press `Rhythm Wave` (`GE_Player_Akane_Skill_Damage`) gains `+1000%` fixed ATK ratio (`Skill_Short_DamageUp_Level3 = 10.0`); `Reverb Field` radius expands `+30%` (`SoundField_AkaneSkill_Level3`: `Radius = 1690.0` vs base `1300.0`) and pulls enemies (`duration = 8.0s`). (`Upgrade/Level3/Buff_Akane057_Level3_DamageUP` is unused.)
   - **A4 (*Headphone Static*):** Casting `Synced Resonance` grants `+30%` Crit DMG (`CritDamageBase`, `Buff_Akane_Skill_insteadSkill_Level3`) for `15.0s`. (Internal asset name ends in `_Level3` while gated by `Con_Akane_Level4`.)
   - **A5 (*Rehearsal Click*):** Increases `Overtone` relay CoefAdd from `40%` to `64%` (`*_CoefAdd_level5`) and `Reverb Field` relay DMG bonus from `60%` to `90%`.
   - **A6 (*Front-Row Supernova*):** `Starlit Anthem` (`20.0s`, triggered on Stage 1 and Stage 2) additionally grants `16%` DEF Ignore (`Player_Akane_Level6_DefIgnore = 0.16`, asset `Buff_Akane057_Level6_GlableDamageUP`).
   - **R3 (*Diatonic*, `count >= 3`):** `+1` level to `GA_Akane_Melee`, `GA_Akane_Skill`, `GA_Akane_UltraSkill`; fills `30` String Energy on battle entry; adds `+800%` fixed ratio (`Player_Akane_Level3EX_UpSkill_CoefAdd = 8.0`) to `Synced Resonance`; adds `+1000%` fixed ratio (`Player_Akane_Level3EX_Ultra2_CoefAdd = 10.0`) to `Sonic Boom` Stage 2. (`Buff_Akane057_Level3_extra`'s `Player_Akane_Level3EX_DamageUP = 0.0` adds zero `AtkUp`.)
   - **R6 (*Polyphony*, `count >= 6`):** Casting `Synced Resonance` refunds `10` String Energy (after `30` energy is spent on hit) and grants `+64%` Crit DMG for `25.0s` (coexists independently with A4's 15 s `+30%` Crit DMG buff).

## Live rotation checks

[Source rotations](../../../../crates/content/src/simulation/tests/akane_actions.rs) read `.akane.res.string`, `.akane.overtone.active`, `.akane.reverb.active` and `.akane.skill.cd` around Synced Resonance. The optional `start_string_energy` accepts integers from 0 to 30 and defaults to zero before battle-entry effects. A connected redirect spends String Energy while the mode and ordinary cooldown continue. `UpgradeSkill_DisplayGE` contributes no damage. The out-of-combat recovery described above applies to Ultimate Energy.

After Sonic Boom, inspect `.akane.cadenza.active`, `.akane.anthem.active` and `.akane.burst.ready` separately. The second stage requires another input. `.akane.perfect_pitch.active` tracks the unlock across later mode changes. The [Far Side of the Moon check](../../../../crates/content/src/simulation/tests/far_side_moon.rs) exercises the interaction between Redirect and Perfect Pitch.
