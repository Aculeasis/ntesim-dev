# Skia

`character:1008` · Lakshana · Fang Thrust, Tailed and Gnaw

[Damage](#packets-and-resources) · [Timing](#actions-and-clocks) · [Effects](#passives-awakenings-and-resonance) · [Limits](#unresolved-execution)

`character:1008` uses live ATK and Lakshana damage. Ultimate Energy and Esper Cycle are the shared gauges. Fang Thrust locks, Tailed and Gnaw are combat state.

## Packets and resources

| Action | Modeled packets | Raw Energy | Esper Cycle | Raw Break |
| --- | --- | ---: | ---: | ---: |
| Five Normal stages | 1 + 3 + 2 + 1 + 2 | 21.500 | 35.900 | 4.299 |
| Shadow Hound Chase | four Skill1, one Skill2 and one Skill3 | 5.400 | 9.000 | 1.100 |
| Gnaw contact | one SkillShadowAtk | 1.814 | 3.029 | 0.364 |
| The Pack | one spread, three converge | 0 | 0 | 1.501 |
| Arrest Warrant | one QTE hit | 6.700 | 0 | 2.500 |

Totals are for one recipient per packet. [Typed damage rows](../../../../crates/data/src/native_damage/skia.rs) retain the per-packet values and all 13 talent coordinates from `DT_SkillDamageData`. The direct Skill total is `4 × (1.080 / 1.800 / 0.220) + (0.166 / 0.277 / 0.034) + (0.914 / 1.523 / 0.186)` in Energy, Cycle and Break order.

With the ordinary hit model, positive HP loss from a Normal, Skill or Gnaw packet uses the raw Energy value. Skia receives 100% and each eligible ally receives 60% before their own Charge Efficiency and fractional carry. The QTE row's 6.700 is a data value. Its native energy trigger and recipient remain unverified. Shared Cycle settlement uses the listed native values and the owner's Cycle efficiency. Break applies to each hit recipient through the shared Break gauge rules. The Pack costs 100 Ultimate Energy.

## Actions and clocks

- **Normal.** The five-input chain loops. Field exit, another ability and more than 2 seconds between Normal inputs reset it. Source timing also resets the chain after a grounded section window closes or a Dash is admitted. Each stage settles its packets together on the selected dummy under the current contact model.
- **Shadow Hound Chase.** The current stationary model selects one target. The Skill contacts are at 0.153592, 0.216117, 0.296382, 0.369313, 0.871421 and 0.913168 seconds after cast. The separate cooldown marker starts a 15-second cooldown at 0.154028 seconds. Ordinary recovery is 1.335873 seconds. The first connected Skill1 contact on the living dummy establishes a three-fang lock for 6 World seconds or 12 with A4. This uses the Tailed duration as the lock lifetime approximation. The client treats Tailed and individual fang lifetime as distinct mechanics.
- **Gnaw.** The Skill's control marker at 1.048984 seconds grants up to 5 World seconds of Gnaw. The selected living dummy with a lock is treated as continuously in contact. The first hit comes 0.35 seconds after entry, then every 0.35 seconds while control and the lock last. The hits preserve the lock. A full window with continuous contact yields 14 hits. Normal, QTE, Burst, field exit or defeat terminate the control path. An eligible teammate entry can inspect Gnaw before field exit clears it.
- **The Pack.** The cast spends 100 Ultimate Energy. Spread reaches all living dummies. The three converge packets currently use the selected dummy. Source hit times are 2.482032, 3.232915, 3.336980 and 3.501793 seconds after cast. Recovery ends at 4.166666 seconds and cooldown is 15 seconds. The 15-World-second damage window for fang attacks starts on commitment.
- **Arrest Warrant.** The QTE hit is at 1.077783 montage seconds. Its distinct [input and switch gates](#follow-up-inputs) project the source contact pause. Native Skill, converge and QTE recipient caps remain unresolved.

## Follow-up inputs

The October PC_140 bundle and the December 4 local montage export agree for the default grounded Normal sections. `GA_Skia_Melee` selects `Melee1` on its default route and binds the remaining four sections by name. Source timing projects `BP_JumpSection` as its marker plus `nFrame` at 60 fps, with the notify end exclusive. These are nominal montage deadlines. Native queue acceptance and grounded Normal hitstop during playback still need a contact model with separate packet times.

| Outgoing section | Next grounded combo starts (µs) | Combo window ends (µs) | AnySkill for Skill, Burst or a Normal restart (µs) |
| --- | ---: | ---: | ---: |
| Melee1 | 299696 | 1023111 | 1017045 |
| Melee2 | 665497 | 1276853 | 1266681 |
| Melee3 | 846395 | 1335521 | 1333000 |
| Melee4 | 867857 | 1504608 | 1499692 |
| Melee5 | — | — | 998486 |

Direct switch and generic Dash after these grounded Normals keep the existing 800000 µs completion fallback. The section assets show neither an independent switch release nor an explicit Dash transition. Switch cooldown and incoming QTE qualification still apply. Grounded `BreakSkill_Jump` markers are separate from the combo and AnySkill windows. Skia's public input model has no Jump or plunge admission.

`GA_Skia_Skill` binds `Skia_Skill_001` to Default and separately selects an under-roof section. The two sections share the 1.335873 AnySkill coordinate and differ in their Jump windows. Standing Skill keeps its 1.335873-second ability recovery and provisionally opens a switch at its 938082 µs Jump marker on the same modeled clock. The separate under-roof profile retains its prior policy. All six modeled standing contacts precede the provisional gate. Established Gnaw state remains available to entry selection before field exit. The native shadow carrier removes itself on role change and ordinary Evade, Skill and Jump are restricted while it is active. The Skill1 and Skill2 effects request delayed pauses and Gnaw has its own contact pause. Combining those requests with each montage contact and projecting their clocks is unresolved, so no additional delay is applied here.

`GA_Skia_QTE` uses `Skia_QTE1` and inherits the QTE switch limit. The `BP_CantChangePlayerNS` interval and later AnySkill marker supply its distinct deadlines. `GE_Player_Skia_QTE1_Damage` supplies 0.4 seconds of owner dilation at 20% speed, which costs 0.320 seconds of progress. Both deadlines occur after the end of the pause. Source timing and its replay project both deadlines after the connected contact. Explicit caller timing uses the configured deadlines directly.

`GA_Skia_UltraSkill` starts with a switch limit and a montage prohibition through 4.154755, then separately releases the cinematic at 4.162118. The implementation retains 4.166666 as its ordinary recovery and direct switch fallback. The native switch limit's full cleanup is unresolved. The modeled four Burst contacts are already delivered by these boundaries. The Burst's fang bonus and previously established target locks survive field exit on their existing World timers.

The ordinary front and back Evade montages open Skill at frame zero. Source timing uses that gate for a ready Skill after an ordinary Dash outside Gnaw. A paid Dash retains its committed cost and cooldown. Back Evade's Normal transition selects `MeleePre`. The perfect-evade montages select `Atk` with their own section windows. Those transitions are distinct from the generic 500000 µs Dash recovery. Which route is entered during the native shadow state, and when its exit damage and control carriers survive Dash or switch, remain outside the modeled sequence. Appear, AppearMelee, parry entry and airborne landing have separate selectors. The model currently uses the default grounded Normal when no automatic QTE is dispatched.

## Relative combat timer binding

`GA_Skia_UltraSkill` binds cinematic release to `Event.Montage.Player.Common.EndAbilitySkill` at 4.162118 seconds in `Skia_UltraSkill`. The release is independent of normal recovery and the fang damage window. See [shared clock rules](../../shared/clocks-and-action-timing.md).

Source inputs are the installed client's `Skia_SkillDes`, `DT_CharacterAbilityConfig`, `DT_CharacterAbilityEffectConfig`, `1008AwakenEffect`, `DT_SkiaEffectFigure`, `DT_SkillDamageData`, `DT_ReactionExtendDataTable`, `CoolDwonCurveTable`, the Skill, QTE and Burst montages, and the named ability and effect assets.

## Passives, awakenings and resonance

| Effect | Simulator behavior |
| --- | --- |
| Suppression | At breakthrough 2, the modeled Skill lock reapplies Remora once to a target already under Remora. The three fangs count as one application. |
| Apprehension | At breakthrough 4, adds 10% damage to Gnaw hits for 15 World seconds after Burst. The Pack supplies a separate 10% damage bonus in the same window. |
| A1 | +60 percentage points to the ordinary Fang Thrust auto-attack ratio in client data. Ordinary fang dispatch is pending. |
| A2 | +10% Crit Rate for 15 seconds after Skill. The client's +50% interruption resistance is outside the stationary damage model. |
| A3 | +4% damage against a locked dummy and another +4% when exactly one dummy is locked by Skia. The hit establishing the lock receives neither modifier. |
| A4 | Extends the modeled lock from 6 to 12 seconds. Attachment damage gains 2% per whole second of native attachment time up to 40%. That component is pending until ordinary attachment dispatch and its timer are modeled. |
| A5 | The client adds 50 mass and reduces movement speed by 20% per fang. Stationary dummies have no mass or movement effects on damage. |
| A6 | Adds 20 percentage points to the Gnaw contact ratio. |
| Resonance at 3 | Adds one talent level to Normal, Skill and Burst. |
| Resonance at 6 | Removes two percentage points of Lakshana RES per fang. The modeled Skill lock contains three, for a six-point reduction. |

The [Gnaw and continuing-cycle checks](../../../../crates/content/src/simulation/tests/skia_actions.rs) keep the control window, target lock and Skill cooldown separate. At five seconds Gnaw stops even if the lock is live. [Spread and converge](../../../../crates/content/src/simulation/tests/skia_spread.rs) use separate recipient lists.

## Unresolved execution

- Ordinary Fang Thrust generation, automatic strikes and renewal during Tailed depend on native mark callbacks and stack timing. This also limits Suppression, A1, A4 and Resonance 6 outside the modeled Skill lock.
- The Pack's fang control effect, the Gnaw exit hit, other stealth and evade routes, plunge and riposte remain outside the modeled sequence. The serialized exit routes depend on input, state and montage selection. Their damage and resource settlement cannot be inferred from the presence of a packet row alone.
- The public model uses montage coordinates. Native travel, hitstop, contact coverage and recipients can change observed gameplay timing. Explicit research inputs retain their authored Burst spread time and the modeled intervals to its child hits.
