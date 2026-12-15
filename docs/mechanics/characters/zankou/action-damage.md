# Zankou

`character:1036` · Incantation · Vile Ash and Delusion

[Damage](#consumed-packet-and-resource-bindings) · [Timing](#current-action-timing-contract) · [Effects](#managed-hunt-delusion-and-self-ci) · [Limits](#open-questions)

[Zankou Vile Ash DoT coefficient](vile-ash-dot-coefficient.md) · [Client evidence](evidence.md)

## Implemented form and Skill state

`zankou.forms_v1` replaces the former Normal/Hunt stance flag with Reality/Illusion. A successful entry commits at 496507 µs montage progress and arms an eight-world-second, half-open Illusion deadline. Soulcross commits Reality at 2039354 µs progress. The selected Skill is captured at admission: an enhanced Soulcross admitted one microsecond before natural expiry still completes afterwards; an input exactly at expiry selects Reality entry. Expiry generations prevent an old timer from ending a later form.

The canonical Skill input retains its identity while the owner derives all five entry or seven return packets. Both entry variants have 998950 µs base recovery, with 27000 µs lost progress from the sourced final contact pause. The paused-world five-second cooldown begins at accepted input and survives interruption. Enhanced Soulcross becomes eligible at 3500000 µs remaining Illusion time. Enhanced entry belongs only to the current eligible Reality section, from its Skill gate through its final recovery boundary; an idle microsecond or a replacement action discards it. There is no script-controlled form setter.

Ordinary field exit returns Zankou to Reality and cancels unissued contacts, notifications and form permissions. Committed cooldowns, launched DoTs and pending [redirected Skill](#current-action-timing-contract) requests persist. Re-entry restores no lost permissions.

Both entry montages set `BP_ZanKouChangeState_C.bEnableCondition` and `NotifyConditions[].bRequirePlayerIsControlledOrNot`. The model checks the active actor at the form notify, before either switch opening. An earlier interruption prevents Illusion. At the same timestamp, transformation occurs first. Switching cannot trigger a later off-field transformation.

## Implemented canonical Ultimate variants

`burst` keeps `GA_Zankou_UltraSkill` in source and replay. It selects Bloodfeast first, then free enhanced Inferno, then ordinary Inferno. Scripts cannot override the Magic/Force variant or packet. Enhanced Soulcross earns Bloodfeast at 1860000 µs. Paid variants cost 120 Energy and start a 20 World-second cooldown.

Only Bloodfeast applies five Vile Ash at 4216667 µs. Its 5675956 µs notify grants one enhanced Inferno for five World seconds, excluding expiry. That command reports zero cost and cooldown. Consumption, expiry, interruption or field exit leaves the original paid deadline in force. Interruption before the notify prevents the grant. Applied DoTs continue.

## Managed Hunt, Delusion and self CI

Hunt and Delusion are actual managed stat carriers under `zankou.form_modifiers_v1`. A0 Reality Normal/held grants self damage+25% for that action; Illusion Normal/held grants the team DoT critical damage+25% for that action. A legally adjacent Skill carries the earned action effect through setup. Successful entry retains Hunt for eight World seconds; successful Soulcross retains an earned Delusion for eight World seconds. An idle gap can end the action effect before Skill and cannot invent retention. Contact pauses extend the action component only; rejected inputs preserve the predecessor, interruption discards only its unborn/action component, and A0 field exit clears both retained components. These duration/recipient contracts agree with the current carriers and [published kit description](https://neverness.app).

Selected A1 installs permanent living-source Hunt40% on Zankou and Delusion50% on the team, including off field. Their damage and critical effects pass through normal stat projection once; the old owner callback no longer adds Hunt a second time. Native checks exercise overlap at 13.833889 s, Hunt expiry at 13.833890 s, and Delusion expiry at 21.409662 s for a complete Reality/Illusion chain. Ten level-eight Heartwrench stacks at ATK 1000 with Hunt give 325 noncritical damage; adding Delusion with zero authored critical bonus gives 1625/4 critical damage. A0 field exit and actual source defeat remove their contributions; selected A1 can restore its passive carriers on revival without repeating entry Cycle.

`DT_CharacterAbilityConfig[1036].PassiveAbilityList[1]` lists `GA_Zankou_Passive1` and `GA_Zankou_Passive2`. Their level-zero `RequireTupoLevel` entries are 2 and 4. `DT_CharacterAbilityEffectConfig` maps each to its corresponding passive buff. Under the [passive purchase model](../../shared/character-progression.md#character-passives), Silent Sunset therefore starts at B2 and Crimson Reverie at B4, independent of awakening selection. With no native maximum declared, levels 31–39 use B2 and 51–59 use B4. A declared maximum of 40 or 60 selects B2 or B4 even at level 30 or 50 respectively.

At B4, Crimson Reverie sets the living owner's entry Cycle to 100 once and supplies **self CI 100**. Below B4 the authored starting Cycle is preserved and this bonus is absent. It gives teammates no CI. The independent Blackbird/Twinflight case is 53100 Nova damage from 45000*(1+108/600), with Zankou alive or defeated; the earlier 60600 team-aura result is obsolete. Zankou retains her own CI 100 on and off field, and no field return refills Cycle or Ultimate Energy.

For earlier packet identities, see the [historical inventories](evidence.md). Skill selection reads the **player's** `bIsMagic` and `bCanReleaseStrongSkill`. False form selects Skill1/PowerSkill1; true form selects Skill2/PowerSkill2. This is distinct from both shadow selectors described below.

Joining those montage keys to their event tags and the player's `EffectContainerMap` (`#/8`) gives the following direct packets. Packet suffixes omit `GE_Player_Zankou_`; coordinates are asset seconds, before any native playback or contact-pause interpretation.

| Player selection | Montage | Direct packet counts | Direct-event coordinates | Level-8 direct ATK coefficient |
| --- | --- | --- | --- | --- |
| Ordinary Sanguine Dash | `Zankou_Skill1` | `Skill2_Damage` x4; `Skill2_1_Damage` x1 | .122519, .226651, .345053, .453684; .666135 | 4*.386+1.028 = **2.572** |
| Enhanced Sanguine Dash | `Zankou_PowerSkill1` | `Skill1_Damage` x4; `Skill1_1_Damage` x1 | .122519, .22665128, .345053, .45368373; .6661353 | 4*.451+1.200 = **3.004** |
| Ordinary Soulcross | `Zankou_Skill2` | `Skill4_Damage` x2; `Skill4_1_Damage` x4; `Skill4_2_Damage` x1 | .09001875, .1966165; .6016507, .7222599, .87049174, 1.0069857; 1.86 | 2*.226+4*.459+2.854 = **5.142** |
| Enhanced Soulcross | `Zankou_PowerSkill2` | `Skill3_Damage` x2; `Skill3_1_Damage` x4; `Skill3_2_Damage` x1 | .090019, .196617; .601651, .72226, .870492, 1.006986; 1.86 | 2*.339+4*.687+4.281 = **7.707** |

These totals exclude summoned-shadow delivery, DoTs, buffs and recipient multipliers. In particular, the executable `Skill3`/`Skill3_2` pair is neither an ordinary Sanguine Dash nor a complete enhanced Soulcross. The original montage binding also resolves the apparent [A6 packet-identity conflict](evidence.md#force-cleanup-and-per-target-a6-magnitude): `Skill3_2_Damage` is the enhanced Soulcross finisher associated with Oblivion, rather than an Inferno Flamenco or Bloodfeast packet. Its located additive `DamageUpGeneralBase` consumer still requires its actual target-stack query at delivery.

Both enhanced montages emit `Event.Montage.Player.Skill.2_2`; the player's effect map contains **five** `DotDamage` applications for that event. `OnReceiveEvent` (`#/6`, statements 5..302) applies that container at the independently obtained **Normal** talent level. Enhanced Sanguine Dash emits it at .66205525 asset seconds; enhanced Soulcross emits it at 1.86, together with `Display.1`. The latter maps to `Buff_Zankou_GiveUltraMagic` on the owner. These are configured producers, not evidence that every ordinary Skill grants Heartwrench or that a transition commits at the first direct hit.

The saved `CoolDwonCurveTable` export (`793dde3db1a1b16444a74f28119bbb6ff6a779e479c9ccb37e6465714d280ff4`) supplies **5 seconds** for `GA_Zankou_Skill` and **20 seconds** for `GA_Zankou_UltraSkill`, constant at its two retained coordinates. `GA_Zankou_Skill#/8` references that Skill row and explicitly serializes `CancelCooldownDuration.Value=0`. Thus the existing twelve-second/.12-second-notify shortcut and the historical two-second cancel surcharge below are not established by these sources. The nominal five-second row is consistent with a short Skill interval; the current finite owner clock above binds its start, progress and form-dependent admission.

`DT_ZankouEffectFigure` supplies `ZankouMagicDur=8`, `ZankouMagicSkillRemainTime=3.5`, its separate `_Show=3`, `ZankouGiveUltraForceTime=5`, and both retained-modifier durations=8, all in seconds. The `MagicDur` carrier explicitly binds the eight-second row and removes itself on field exit. The late window opens `8 − 3.5 = 4.5` seconds after entry. The comparison comes from the logic below. The `_Show` row alone cannot establish entry time or the action deadline.

### Current logic decode and rolling source selection

The older `player_036_zankou` export has a scoped **ZanKouLogicObj** decoder error at `bRecycleSummonedCharacter` (invalid bool 235). Its reported `SummonedCharacterLocationObj`, `SummonedCharacterRotationObj` and `SummonedCharacterSkill` values point to the three Ultimate classes; those are incorrect labels from the broken mapping. The current read-only extraction repairs this object using its 37 reflected fields and independently calibrated primitive/compound types. A separate player-CDO movement-array warning does not concern the repaired logic object.

The repaired `ZanKouLogicObj_0` binds `RealUltraSkillClass=GA_Zankou_UltraSkill`, `ForceRealUltraSkillClass=GA_Zankou_UltraSkillForce`, `MagicUltraSkillClass=GA_Zankou_UltraSkillMagic`, the two grant carriers, MagicDur, MagicMelee, Hunt, Delusion and the retain-state carrier. `MeleeSectionArrCanReleaseStrongSkill` is exactly **Melee4, Melee5, Branch1, Atk**. `StrongSkillMagicRemainTime` binds the actual **3.5-second** row; the separate three-second `_Show` value is presentation. Passive entry uses `ZankouSetMagPas2=100` and its own thirty-second cooldown carrier. The A2 reaction counter is a separate configured class.

### Selected finite action and permission model

The following is a bounded executable contract from current player montage notifies, current owner configuration and the [published combat description](https://neverness.app). It uses one source montage second per real second before connected contact pauses. This is an explicit playback model, not a recovered native montage interpreter. Source coordinates are rounded once to the nearest microsecond. World cooldowns and deadlines continue during local montage hitlag; global mode pauses preserve their exact remaining time and periodic phase.

- Skill selects Skill1/PowerSkill1 in Reality and Skill2/PowerSkill2 in Illusion. The five-second cooldown starts on accepted input; no separate cooldown notify is present in these four montages. The form-change notify begins at **496507 µs** for entry and **2039354 µs** for return. The selected model commits at that notify's start. Cancelled unborn notifies cannot transform; delivered packets and paid costs remain committed. Entry lasts eight World seconds, and enhanced Soulcross is available with at most 3.5 seconds remaining, before the half-open expiry.
- Enhanced entry requires an eligible current Normal4/Normal5, Reality held attack or earned counter. Its permission follows that action's Skill cancel window and ends with the action or an unrelated accepted input; a failed input leaves it intact. The repaired section array supplies the allowed actions. The client move descriptions name the matching form's Normal1 and Normal2 as the held branch prerequisites. The source hold starts Normal1 from a fresh chain or Normal2 after a tap of Normal1. Native replay retains a separate command for the held branch and checks its predecessor at admission.
- A Reality Normal chain has packet multiplicities **2/1/3/5/6**. Its Skill gates are **483052/519612/992815/601789/1228513 µs**; ordinary recovery gates are **1084427/1127670/1117351/1958435/1474013 µs**. Reality held emits Branch1 at 50454 and 309436 µs, Branch2 at 179547 µs and Branch3 at 850204 µs; Skill/recovery gates are **1041360/1580795 µs**.
- Illusion Normal direct multiplicities are **1/3/4/3**, with one Heartwrench application alongside each configured direct contact. Skill gates are **337351/616365/941312/892160 µs**; ordinary recovery gates are **1084427/1279700/1691888/892160 µs**. Illusion held emits MagicBranch1/2/3/4/4 at **152536/359393/562700/927319/1090510 µs**, each with one Heartwrench; Skill/recovery gates are **1430433/1620425 µs**. Both chains retain their own progression and reset on form exit or an unrelated accepted action.
- Sanguine Dash ordinary/enhanced recovery is **998950 µs**, with Jump gates **737301/748330 µs**. Soulcross ordinary/enhanced recovery is **2267783/2267928 µs**, after their respective switch locks **2250017/2249976 µs**. A cancelled montage discards unlaunched owner events. Already delivered persistent carriers keep independent generations and real lifetimes.
- Support uses the earned shared Support admission boundary: QTE contact **791367 µs**, recovery **1034234 µs**, switch lock **1015890 µs**. Counter requires an earned Critical Dodge; its contact is **166172 µs**, Skill/Jump gate zero, ordinary recovery **387993 µs**. Plunge requires the existing airborne/landing input, uses AirAttackEnd contact **83928 µs**, recovery **281249 µs**, and the sourced fall-height enhancement capped at +100%. Ordinary dodge has no damage; shared stamina costs and direction bindings apply. None is fabricated in the curated rotation.
- Ordinary Inferno uses UltraSkill1/2 at **3166667/3783333 µs**. Free enhanced Inferno uses ForceUltraSkill1/2 at the same rounded coordinates. Bloodfeast uses MagicUltraSkill1 three times at **2991323/3338388/3664250 µs**, then MagicUltraSkill2 and five Vile Ash applications at **4216667 µs**. Bloodfeast's free-finisher grant occurs at **5675956 µs**. Inferno/Bloodfeast ordinary recovery is **4818122/5697196 µs**, with switch locks **4799427/5649767 µs**.

The ordinary/enhanced Skill mappings and packet coefficients above match the current export. Shadow Skill has a distinct `GA_SkillBase` parent, no configured direct effect map, and presentation-only ShadowSkill1/ShadowPowerSkill1 montages; it does not authorize an additional copy of the player's damage. The selected model emits only the configured player producers. Native spawn presentation and geometry are outside the dummy contract. Contact pauses consume explicitly recovered owner delay/duration/rate inputs; omitted native constructor defaults are not represented as measured values. Current independent tests must establish the resulting model, cancellation and continuing-state behavior before any full-kit or preset-completion claim.

### Current grants, modifiers and DoT composition

The current player Skill `OnReceiveEvent` (`#/6`, statements 528/579) explicitly requires `Buff_Zankou_Level1` before `SpreadDotDamage` at 715. Thus **both enhanced Skill spread notifies require selected A1**, including enhanced Soulcross in Illusion. Ordinary Illusion Normal/held spreading remains its separate A0 path. A notify alone does not bypass its receiving function's node guard.

The repaired class configuration identifies Magic as **Bloodfeast Reverie** and Force as the **free enhanced Inferno Flamenco**. The Magic montage emits the five Vile Ash applications and the Force-time grant; its activation removes GiveUltraMagic and MagicDur. Force activation consumes GiveUltraForce and installs the negative-priority HideUltraForce until ability end. The published description supplies the shared-input priority and free-energy rule. The bounded owner admission model gives earned Bloodfeast priority, then an active one-use free Inferno, then ordinary paid Inferno. Paid casts require 120 energy and their twenty-second cooldown; the five-second Force grant bypasses that paid cooldown and costs zero. Expiry is half-open. A rejected input consumes nothing. Field exit cancels Illusion and pending action-derived opportunities; it cannot extend or recreate the real free-cast deadline.

Enhanced Soulcross grants Bloodfeast at its configured Display event. A4 additionally unlocks Bloodfeast when the **paid** Inferno prerequisites are ready; a free Force grant is not a second paid-ready event. This prevents an infinite A4 grant loop. No-A4 Bloodfeast requires enhanced Soulcross.

Current `GC_Zankou_Level2:OnActivateAbilityEvent` tests the repaired Real/Force/Magic class fields. The capture predicate is **Real OR (Magic AND A4) OR (Force AND NOT A4)**, followed by copying positive ReactionCnt to Lv2UltraDamUp and removing ReactionCnt. The reaction counter has cap **one**. The end callback removes the captured damage carrier after Real or Force, so A4's Magic/Force pair shares one capture. Without A4, Magic leaves the stored stack for Force. New Cycle participation can store a stack independently of an active capture. The client Kindling description clears all stacks if the free cast expires unused. The fight-state callback clears both carriers on a combat transition.

`Buff_Zankou_ListenBattle` supplies the previously missing **additive CoefModify** consumer of `Calc_ZankouDotStackCoef`, with coefficient one and no extra application requirement. The helper accepts only the two exact DoT classes, bypasses its stack read when the class-default `fExpandMult` is positive, and otherwise returns `clamp((class_stack_count-1)*1,0,10)`. The selected packet composition is native coefficient times **1+CoefModify**. Thus ordinary one-/five-/ten-stack carriers give exactly **1/5/10 times** their native coefficient; multiplying by the stack count again would be incorrect. Both classes are source-aggregated, cap ten, period one second, duration thirty seconds, without immediate execution and with NeverReset phase. The current model preserves phase on live reapplication, refreshes duration, uses half-open expiry, and invalidates old generations on removal/replacement. This replaces the old Vile Ash phase-reset/inclusive-endpoint shortcut.

Illusion Normal and held contacts apply Heartwrench at the damage request. Spread captures up to four carriers at its own notify. On Illusion Normal 2, `Zankou_MagicMelee_002` sends Spread at 55813 µs and the first contact at 56018 µs. A new Heartwrench from that contact misses the snapshot by 205 µs. Enhanced entry/exit each apply five Heartwrench stacks; Bloodfeast applies five Vile Ash stacks. The selected spread model copies each carrier's source, current stack count and native coefficient to eligible living recipients including the original target, merges within that carrier's cap, refreshes duration without resetting its next phase, and suppresses recursive spread. A1 additionally enables the named Reality/held/counter/enhanced-Skill producers. Shared Cycle/resource/contact channels remain deduplicated per causal direct packet, regardless of recipient count.

Hunt contributes 25% ordinary damage, replaced by 40% at A1; Delusion contributes 25% team DoT critical damage, replaced by 50% at A1. Without A1, the appropriate admitted form action activates the modifier, with the eight-second retained overlap on its configured form transition and cleanup on field exit. A1 makes both living-source modifiers permanent, including off field. A3 adds its Hunt resistance coefficient .5 and Delusion's periodic self-heal of 4% own Max HP per second. A5 applies its once-per-target/combat enhanced-entry Break with the source/summon and mode/boss gates, and supplies team Break damage +300%. Three selected nodes separately add talent levels and +20% Ultimate ratios; A6 independently affects only Skill3_2/Oblivion's final hit, at .12 per target DoT stack capped at 2.4. Six nodes separately grant refreshable +40% base-ATK scaling for twenty seconds on damage and the sixty-second Scorch-defeat enhancement. These source rules do not by themselves claim their runtime implementation is complete.

**Crimson Reverie recipient correction:** current `player_036_zankou/ZanKouLogicObj_0.PlayerAwakenBuffMap` binds Passive2 to Zankou's own `Buff_Zankou_Passive2`; that carrier adds MagBase=100 with no global/team component. The published description likewise specifies Zankou's CI. The selected recipient is therefore **SelfActor**, including off field. The old accepted team-aura model is superseded by the complete owning delta before changing runtime code. Independent recipient expectation: off-field Zankou no longer adds 100 CI to Blackbird; Twinflight T3 alone adds 108, so a 45000-base Nova gives **45000*(1+108/600)=53100**, while Zankou retains her own 100-point bonus. Entry Cycle remains a once-only set-to-100, not an additive grant or an Ultimate Energy refill.

## Consumed packet and resource bindings

The November 29 installed client export of `DT_SkillDamageData` matches all 51 [typed packet rows](../../../../crates/data/src/native_damage/zankou.rs), including exact talent arrays, categories, `ChargeAdd`, `HeterochromeAdd`, `UnbalValue` and fixed critical rates. The [owner profile](../../../../crates/content/src/characters/zankou/profile.rs) supplies the packet counts and timings. These are raw totals for one full action or chain, before Charge Efficiency, Break efficiency or any overflow.

| Action | Base Ultimate Energy | Esper Cycle | Break gauge loss per target |
| --- | ---: | ---: | ---: |
| Reality Normal chain | 20.898 | 34.800 | 6.299 |
| Illusion Normal chain | 16.599 | 27.701 | 3.301 |
| Reality / Illusion held | 7.301 / 7.099 | 12.100 / 11.901 | 2.250 / 1.399 |
| Ordinary / enhanced Sanguine Dash | 3.800 / 3.800 | 6.300 / 6.300 | 0.800 / 6.000 |
| Ordinary / enhanced Soulcross | 11.400 / 24.999 | 18.901 / 18.901 | 2.299 / 2.299 |
| Support (Stoked Flame) | 5.200 | 0 | 2.500 |
| Riposte / plunge | 2.500 / 2.100 | 4.200 / 3.400 | 2.500 / 0.400 |
| Inferno / free Inferno / Bloodfeast | 0 | 0 | 2.500 / 2.500 / 2.499 |
| Heartwrench / Vile Ash | 0 | 0 | 0 |
| A5 SkillForce impulse | 0 | 0 | 999999 |

The first positive HP-loss recipient of a direct causal packet admits its Ultimate Energy and Cycle grants once across the target set. Each connected target settles its own Break gauge. `DT_SkillTeamChargeRelationData` gives a 0.6 coefficient to every allied element for Incantation. The source receives 1.0, with individual Charge Efficiency, capacity, carry and overflow applied to each recipient. Qualifying switches spend the continuing 100-point Cycle gauge. B4 Crimson Reverie sets it to 100 once at scenario entry. Kindling is an integral A2 pool of zero or one. Heartwrench and Vile Ash are target DoT stacks. [DSL reference](../../../NTE_DSL.md)

## Current action timing contract

The executable rate-one profiles live in `zankou/profile.rs`, `forms.rs` and `burst.rs`. Native coordinates are rounded once to microseconds; the owner integrates only sourced positive contact pauses, once per causal packet across dummy recipients. Missing duration adds none. Cooldowns, form duration, DoTs and free Inferno expiry follow World time. Local hitlag leaves that clock and the relative DPS denominator running. Rejected inputs leave the predecessor clock and its permissions intact. Replacement/field exit/interrupt removes unborn montage contacts and notifies, preserving already applied DoTs and committed costs/cooldowns.

The retained November player `Zankou_Melee_001..004` and `Zankou_MagicMelee_001..003` montages name the next same-form section in `BP_JumpSection`. At the authored 60-frame convention, the window start plus `nFrame / 60` gives Reality continuation offsets 375551, 463278, 918620 and 880177 µs and Illusion offsets 280666, 880666 and 1130666 µs. The same calculation gives 1041554 µs for Reality `Branch1` into `Melee5` and 1392279 µs for Illusion `Branch2` into `MagicMelee3`. Contact pause projects these offsets to real time. Terminal stages use AnySkill recovery for a fresh Normal. A form change uses the ordinary recovery fallback instead of a previous form's section window. Entry into the held branch retains the existing completion model for its separate hold predicate.

The two ordinary `GA_Zankou_Evade` sections bind `Zankou_EvadeForward` and `Zankou_EvadeBack`. They both permit Skill at startup. Forward and back Jump open at 82544 and 164091 µs, and ordinary recovery is 383193 and 382595 µs. Earned Critical Dodge uses the distinct `GA_Zankou_PerfectEvade` sections and authorizes one Riposte. Another accepted input ends that permission. The cross-ability JumpSection entries for Dodge into Normal, Critical Dodge into Riposte, and Riposte into Normal include a trigger delay and native section predicates. Their exact input-to-start timing remains unresolved, so those paths use the existing completion policy. The Move markers retain their existing movement fallback role in the simulator. The saved assets do not establish an independent repeat-Dodge admission mechanism from those markers.

The three Ultimate Blueprints bind their pause component to `Common.EndAbilitySkill`. Inferno and free enhanced Inferno release at 5231242 µs and Bloodfeast at 5983210 µs. Next inputs wait for this release when it trails the cancel gate. Skill-to-Normal uses the existing AnySkill profiles. Soulcross requests cleanup of `UltraSkillTimeStop` actors at its own `Common.EndAbilitySkill`. The time-stop producer depends on a conditional inherited spawn, and its effect on the challenge timer is unresolved. The current model keeps its distinct action and switch deadlines.

Direct switch uses the end of the bound `BP_CantChangePlayerNS` interval for Soulcross, Support and Ultimate, with shared switch cooldown, incoming eligibility and cinematic release applied independently. Ordinary Normals, both held branches, Reality Skill, Dodge, Riposte and landed Plunge have no confirmed exact direct-switch window in the retained sources. Source timing provisionally uses Reality Skill's Jump opening on the caster clock, 764301 µs in the ordinary connected profile. Pending requests remain attached to that cast. The other unbound actions keep completion. A canceled owner action releases its montage switch lock while the shared switch cooldown continues. The plain `GA_Zankou_Appear` itself has a distinct conditional Normal transition outside the modeled qualified Support path.

| Input | Direct source progress | Base recovery / separate switch gate |
| --- | --- | --- |
| Reality Skill, ordinary/enhanced | 122519,226651,345053,453684,666135 | 998950; no additional montage switch lock |
| Illusion Skill, ordinary/enhanced | 90019,196616/196617,601651,722260,870492,1006986,1860000 | 2267783/2267928;2250017/2249976 |
| Inferno, ordinary/free enhanced | 3166667,3783333 | 4818122;4799427 |
| Bloodfeast | 2991323,3338388,3664250,4216667 | 5697196;5649767 |
| Support | 791367 | 1034234;1015890 |
| Critical Riposte | 166172 | 387993 |
| Plunge | landing+83928 | landing+281249 |

Both Reality Skill finishers add27000 µs lost progress; Support adds 320000 µs and Riposte297000 µs. Reality full-chain recoveries are 1084427,1157370,1117351,1978235,1474013 µs including their connected pauses, totaling6811396 µs. Illusion Normal2 adds 58800 µs lost progress; all exact packet-specific gates and other pauses are consumed in the profile. Movement, Skill, Jump and switch gates may differ from ordinary recovery. Forced interruption at a contact's timestamp occurs after that contact; an input admission at a notify timestamp precedes the notify. Explicit Skill commitment starts five World seconds of cooldown, with no cancellation surcharge. Paid Ultimate commitment costs 120 energy and starts twenty World seconds; a live earned free enhanced Inferno has its own zero-cost admission without replacing the paid deadline.

### Incoming damage

The [simulator ignores these client immunity windows](../../shared/incoming-damage-harness.md#scope-of-scripted-hits).

`GA_Zankou_Evade` and `GA_Zankou_PerfectEvade` use the shared [Dodge windows](../../shared/incoming-damage-harness.md#immunity-and-field-exit). Evade removes previous `Buff_ExtremeEvade_Property` protection. Early Skill preserves both short timers.

Riposte begins with `Zankou_PerfectEvadeAtk` event `Melee.2`, which grants `Buff_ExtremeEvade_Property_Long` for up to one World second. The Perfect Evade component removes it at `Common.EndAbilitySkill`, 651798 µs of progress. A connected hit moves that endpoint to 948798 µs. Support inherits `GA_QTEBase.HTGAComponent_AddOrRemoveGE_0` with no local override. It adds the infinite `Buff_UltraSkill_ImmuneDamage` at activation. Its removal tag matches `Common.EndAbilitySkill` at 1148501 µs, after the distinct `EndAbilitySkill1`. The connected endpoint is 1468501 µs including 320000 µs of pause. All three Ultimate components add the same carrier and remove it at the cinematic release notify above. These intervals exclude their endpoints. Replacing or interrupting the owning action ends its ability-bound protection.

## Relative combat timer binding

The selected Ultimate montage's `Common.EndAbilitySkill` releases cinematic time. Successful commitment opens a generation-owned pause and defeat clips it. Continuing buffs, fields and summons have independent clock policies. See [shared clocks](../../shared/clocks-and-action-timing.md).

## Recipient and continuing-cycle contract

Both Normal chains, held attacks, plunge, Skill, Support and the three Ultimates use the [default box limit](../../shared/dummy-targets.md#recipient-caps), including the A5 impulse and direct Heartwrench and Vile Ash applications. Riposte's sphere allows 12 targets. The model uses declaration order, retaining the admitted primary for Support, plunge and Riposte. Direct hits select at scheduling. Separate DoT and A5 requests select living targets at their notify. Heartwrench/Vile Ash retain independent source/target aggregates and the donor-specific spread rules below. No enemy geometry or summoned-target catalog is inferred.

The [live source checks](../../../../crates/content/src/simulation/tests/source_forms.rs) execute two full held-entry, Illusion, enhanced-Soulcross and paid/free Ultimate sequences, funding the later paid cast from intervening actual hits. They verify live readiness, consumed energy, form transitions and exact native replay. The curated [Insight source](../../../../presets/studio/zankou-insight.nte) adds actual Scorch handoffs, equipped supports and a bounded120-second tail; its measured result belongs to the current engine/source identity.

## Ordinary Normal chain and DoT scheduling

The chain loops after its final stage and resets on a different admitted ability or field exit. The two-second continuation allowance begins after recovery; exactly two seconds continues. Every contact retains its current finite owner clock and contact pause. Ordinary and enhanced Skills, Ultimates and secondary actions use the same scheduling boundary described above.

`character.zankou.vile_ash_dot_scheduling_v2` uses Bloodfeast-only five-stack application, independent capped source/target trains, phase-preserving live refresh and half-open expiry. Heartwrench uses Normal talent and Vile Ash uses Ultimate talent. The [coefficient card](vile-ash-dot-coefficient.md) records the native inputs and the resulting coefficients.

### Silent Sunset execution and causal replacement

Below B2, Scorch keeps its ordinary one-stack limit and allied DoT delivery does not invoke Silent Sunset. With a living B2 or higher Zankou, a qualified Scorch application installs the source's three-stack carrier rather than the ordinary cap-one carrier. Initial application is one stack; further qualified applications or connected ordinary DoT deliveries on that enhanced living target add one, cap at three, refresh 15 s and retain the original 0.99 s phase without immediate ticks. Scorch's own ticks cannot reenter the listener. Killing hits clear the target's status after defeat callbacks and create no replacement on the dead target. When Silent Sunset is unlocked, explicit Scorch tags without a bound runtime generation still reject the unsupported legacy fixture path.

Silent Sunset recaptures the Scorch payload from Zankou's level, live CI, Incantation element and ordinary plus DoT critical damage. It uses the shared Scorch base and fixed 50% crit. The one-stack refresh keeps the native 15-second duration and .99-second phase. An already armed snapshot can continue after Zankou's defeat.

For an [Adler Skill](../adler/action-damage.md#follow-up-inputs-and-direct-swap) at zero followed by a qualified switch to Lacrimosa, assume no pauses, a surviving target and a living B4 Zankou. Adler's DoT replaces Scorch ten times from 1.673512 to 10.583512 s at 0.99 s intervals. The last refresh expires at 25.583512 s. With a switch at ordinary recovery (0.851610 s), the first Scorch tick at 1.841610 s has two stacks. The second has three. The 24th tick at 24.611610 s lands, but the 25th at 25.601610 s misses expiry. A live redirect at 0.108602 s instead gives 25 ticks through 24.858602 s. Its first tick at 1.098602 s still uses the original one-stack switch payload.

After replacement, level 80 Zankou with CI 100, a 0.5 defense factor and zero resistance gives `2700 × (1 + 100/600) × 0.5 = 1575` noncritical damage per stack, or 3150 and 4725 for two and three stacks. A live Adler Temperance resistance reduction multiplies these values by 12/11. Adler's ATK does not enter the calculation. [ADR 0016](../../../decisions/0016-spread-replacement-causality.md) describes the causal link to the triggering hit.

### Current Heartwrench producers

Ordinary Sanguine Dash and ordinary Soulcross do not invent Heartwrench. Enhanced entry applies five stacks at 662055 µs; enhanced Soulcross applies five at 1860000 µs. Each configured Illusion Normal/held contact adds one. Native Normal talent owns the Heartwrench coefficient even when Skill or an owner-specific spread initiates it. The shared thirty-second, one-second, half-open, phase-preserving train uses the same coefficient composition as Vile Ash while retaining a separate cap and metadata. Resource grants count once across targets. Zero HP loss adds no hit pause.

## Configured form and removal ability grants

**Serialized source facts, not executable form transitions.** The compact effect table (effect_parameters.jsonl) retains the following ordered `AbilitiesGameplayEffectComponent.GrantAbilityConfigs` entries, each at `/4/Properties` of its named record:

| Carrier | Ability | Explicit level parameter | InputID | Removal-policy label |
| --- | --- | ---: | ---: | --- |
| `Buff_Zankou_GiveUltraForce` | `GA_Zankou_UltraSkillForce` | 0 | 3 | `RemoveAbilityOnEnd` |
| `Buff_Zankou_GiveUltraMagic` | `GA_Zankou_UltraSkillMagic` | 0 | 3 | `RemoveAbilityOnEnd` |
| `Buff_Zankou_GrantRemoveGSkill` | `GA_Zankou_RemoveGSkill` | 1 | 35 | `CancelAbilityImmediately` |
| `Buff_Zankou_MagicDur` | `GA_Zankou_MeleeMagic` | 0 | 0 | `RemoveAbilityOnEnd` |

Zero is the serialized `LevelScalableFloat.Value`, not an omitted multiplier, zero energy cost or demonstrated effective talent level. Native form prerequisites, grant/replace/removal ordering, action admission and packets remain in [unknown](#open-questions). These declarations do not bind the separate Vile Ash executor.

### Configured Force ability override

The compact record `Buff_Zankou_HideUltraForce`, `/2/Properties`, now also retains `AssignAbilityExtraInfoGEComponent.AbilityExtraInfo`: `AbilityClass=GA_Zankou_UltraSkillForce` and **`OverridePriority=-1`**. The cooldown-ignore field is omitted; do not copy Lacrimosa's explicit true value or synthesize false. This is a configured override, separate from the Force ability grant above. The asset's name does not prove native hiding, disablement or cancellation. Native priority arbitration, admission, lifetime and cleanup remain in [unknown](#open-questions). Original export SHA-256: `1230ee3ae43cca0e5d916ef5cd1e8e64aa1589305e2cd3800dbc3be2a827701c`.

## A1, Kindling and A4 lifecycle

A1 sets permanent Hunt to +40% for Zankou and Delusion to +50% DoT critical damage for the team. Both enhanced Skill spreading notifies require selected A1 (`GA_Zankou_Skill.OnReceiveEvent` object 6, offsets 528/579/715). Illusion Normal and held spreading are available at A0. A2 stores one Kindling from actual Scorch or Hexed participation. Without A4, Bloodfeast leaves that stack for the free Inferno. With A4, paid-ready Bloodfeast captures it and both that Bloodfeast and its associated free Inferno get +150% final damage, exactly 2.5 times their unboosted damage. Bloodfeast removes Illusion immediately. Free-cast timeout, combat transitions and defeat clear stored Kindling. Interruption and changing the active character discard captured permissions while preserving paid costs.

### Current A3 and A5 owner bindings

A3 Delusion heals only the living owner for four percent of live MaxHP each World second, through shared outgoing and incoming healing modifiers. `Buff_Zankou_MagicDotDamCritUp.Period.Value` is 1. The [healing gate](vile-ash-dot-coefficient.md#delusion-a3-healing-gate) requires A3 and Delusion. The model pauses this period with the World clock. An armed periodic phase survives action refresh; inactive Delusion at the tick, field cleanup without A1, or actual defeat stops healing. MaxHP10000 gives 400 base,600 with 50% healing bonus; the off-field A1+A3 owner receives 1800 over three seconds while an injured ally receives zero.

`Calc_ZanKouLv3SuperArmor` returns .5 with Hunt+A3, otherwise1. The native armor pool/regen is not recovered. `zankou.combat_passives_v1` therefore exposes **explicit native fixtures** using `interrupt_events[].armor_damage`: one normalized armor unit per admitted action, incoming pressure multiplied by the live coefficient, and cancellation at accumulated1. Two unit contacts cancel A3 Hunt on the second, whereas no A3 cancels on the first. Omission retains unconditional forced cancellation. No rotation infers incoming attacks; the DSL gains no armor syntax. This finite model does not claim native armor capacity or regeneration.

A5 enhanced entry schedules a separate zero-HP SkillForce impulse at 657891 microseconds of montage progress. The Chinese client description and the target marker bind the first enhanced-entry hit per breakable target in each battle. The AoE range can reach multiple declared dummies. The `DT_SkillDamageData.GE_Player_Zankou_SkillForce_Damage` row also has a 0.0001 ATK ratio at every coordinate. Native HP settlement and secondary triggers for this very small coefficient are unresolved. The simulator retains its gauge-only policy. The impulse passes 999999 through the shared gauge and Break settlement, and explicit combat transitions reset its target marker. The ordinary simulation includes bosses with a declared Break profile. Native Character Balance Mode excludes bosses and is outside this simulation. A declared Break profile supplies the gauge. Living A5 grants the team +300% Break damage, including Zankou, and the effect ends on source defeat.

### Current resonance and live-query bindings

Three selected nodes grant +1 Normal, Skill and Ultimate talent and apply a multiplicative +20% `CoefModify` ratio bonus (`* 1.20`) to direct Ultimate packets. Six selected nodes grant +40% ATK for 20 World seconds after damage. The native damage cue requests one refresh on the next tick for a batch of recipients. The simulator applies it after the damage at the same timestamp, so all targets of the triggering packet see the same pre-trigger ATK. The 60-second Scorch enhancement uses the damage owner for the player-scoped slay subscription. Native callback routing is unobserved. While active, Heartwrench or Vile Ash application fills an existing Scorch to three stacks and retains its attribution and tick phase. The cue's fresh-target branch creates one stack directly. A subsequent application can fill it. Standalone Scorch retains the DoT producer's command attribution, and regular Cycle continues to use its switch attribution.

A6 binds **Skill3_2**, enhanced Soulcross's final contact, and no preceding/ordinary-return packet. It adds .12 per live target DoT stack, capped at 20 stacks/2.40. Heartwrench/Vile Ash and Scorch use their actual tagged statuses; attached Nightmare uses its original owner's lazy one-stack decay and Adler uses its live per-target deadline. Living-source checks prevent counting defeated foreign owners. Two real AoE enhanced returns with only node6 versus no nodes reproduce the final-contact multiplier 49/25: `(1+.25 Hunt+10*.12)/(1+.25 Hunt)`, with every other contact unchanged. Independent target fixtures retain differing counts and the cap.

The public queries are documented in `docs/NTE_DSL.md`: Reality/Illusion, remaining Illusion, enhanced entry/Soulcross, Bloodfeast, free Inferno and its remaining real time. A4 Bloodfeast availability includes real paid readiness; free expiry and readiness agree at the exact microsecond. Readiness selects with current combat time rather than descriptor timestamp0, and its read-only resource check has no fabricated authored command. Admitted native commands still require canonical Skill2/Ultimate1 identities and real costs/cooldowns; variants are selected by the owner. Source/native replay covers two complete held-entry, late-return and paid/free pairs, without script-owned form flags.

## Ordinary-hit Ultimate Energy

Each delivered packet uses its own `ChargeAdd` independently of Cycle. Apply the [shared hit rules](../../shared/energy-and-gauges.md#energy-recipients-and-packet-eligibility) on positive HP loss, including off-field hits.

Receipt: [`fadia-zankou-ordinary-hits.json`](../../../../reviews/q10-energy-ledger/fadia-zankou-ordinary-hits.json).

## Boundary checks

| Boundary | Expected result |
| --- | --- |
| [DoT carriers](../../../../crates/content/src/simulation/tests/zankou_skill/periodic.rs) | Heartwrench and Vile Ash each cap at ten stacks. Five Vile Ash stacks can coexist with ten Heartwrench stacks and spread to ten without resetting the tick phase. |
| [Scorch](../../../../crates/content/src/simulation/tests/zankou_scorch.rs) | A Scorch tick cannot add a stack or extend its own deadline. |
| [Form and passives](../../../../crates/content/src/simulation/tests/zankou_passives.rs) | Field entry never repeats the initial Cycle fill. A5 tracks forced Break separately for each target in combat. |
| [Form inputs](../../../../crates/content/src/simulation/tests/zankou_skill/inputs.rs) | A counter or enhanced plunge requires its earned permission. Waiting alone grants neither. |
| [Vile Ash](../../../../crates/content/src/simulation/tests/zankou_dot.rs) | At an equal-time recast the old tick settles first. Refresh keeps the tick phase and replaces the snapshot. |

## Implementation boundary

Consumed EffectFigure parameters remain typed in [parameters.rs](../../../../crates/content/src/characters/zankou/parameters.rs); raw inputs and generated acquisition receipts remain cache-only. The existing `zankou_*` owner tests independently cover direct packet trains, both DoTs, spreading, exact expiry, interruption, target/source defeat, foreign carriers, all six selected nodes, resonance and continuing resource conservation. [Nest Bird cycles](../../../../crates/content/src/simulation/tests/nest_bird_cycles.rs) exercise two actually funded Bloodfeasts, off-field ticks and all five equipment refinements.

The combat adapter does not model overworld invisibility, enemy AI, geometry or native armor capacities. Explicit armor-pressure fixtures use the declared normalized model in the [client evidence](evidence.md). Source facts retained in the historical investigation sections explain acquisition and conflicts; they do not override the current executable contract.

## Open questions

Native protected executor bodies, exact native armor capacities and live-client playback traces remain unavailable. Current consumed coordinates, recovered Blueprint requests and explicit scheduling/stack/recipient policies support the bounded combat model above. The optional armor fixture declares pressure rather than inventing enemy attacks. Overworld invisibility, non-player/summoned actor logic and geometry remain outside the simulator's stationary-dummy scope.

## Related mechanics

- [vile-ash-dot-coefficient](vile-ash-dot-coefficient.md#unknown-execution-policies) contains the findings and questions for that distinct subsystem.

## Frozen player Skill audit, November 14, 2026

The executable Normal adapter now consumes the current five-stage Reality chain (2/1/3/5/6 direct contacts) and four-stage Illusion chain (1/3/4/3), preserving native A talent and Incantation scaling. Illusion Normal/held contacts carry the current `Ability.Player.Nanally.XieTongDamage` Follow-up tag and each schedules one Heartwrench application. Reality and Illusion held branches contain four and five direct contacts respectively. Author `zankou attack[hold=200ms]; zankou skill;` for an earned Reality held-enhanced entry. A hold of at least 200 ms starts the next Normal from the current form's chain and branches from its recovery gate. Normal1 and Normal2 are eligible. Both phases share one source input and keep their separate recovery and contact timings.

The finite owner clock retains sourced contact spacing, explicit positive contact pause and distinct follow-up gates. Local hitlag removes progress once per causal packet across all recipients. World form, cooldown and DoT deadlines continue through local hitlag and freeze during cinematic and active-stop pauses. A maximum two-second idle gap after ordinary recovery resets the Normal chain. Independent level-one direct sums at ATK 1000/DEF 0 are 6259 for all seventeen Reality contacts and 4990 for all eleven Illusion contacts. Illusion Normal Cycle is 27.701 before the 6.3 entry contribution.

- `dash` requires declared stamina and costs 15. Front and back use their own gates. A successful Critical Dodge replaces the next `attack` with Riposte (contact 166172 µs, base recovery 387993 µs, contact pause 297000 µs). Research can declare `dash[critical=true]`.
- `jump; plunge[airtime=500ms,height_bonus%=1/2];` requires a fresh Jump. Contact follows landing by 83928 µs and recovery by 281249 µs. Height in [0, 1] multiplies the ATK coefficient by `1 + height`.
- Only a qualified switch triggers Support. Contact is at 791367 µs, the switch gate at 1015890 µs and base recovery at 1034234 µs. Contact adds 320000 µs of lost progress.
