# Hotori

`character:1052` · Cosmos · Present Replay and Time Stop

[Damage](#damage-and-resources) · [Timing](#action-timing-and-targeting) · [Cinematic pause](#relative-combat-timer-binding) · [Limits](#unmodeled-actions)

[Hotori Energy and replay](time-stop-resource-and-cooldown.md)

## Damage and resources

Hotori's own attacks deal Cosmos damage and scale with live ATK. The table gives level 8 coefficient totals against one eligible target. Cycle and packet energy are credited once per connected damage packet. Break settles on each eligible target's gauge. [Energy, replay and progression](time-stop-resource-and-cooldown.md)

| Action | Packets | ATK coefficient | Raw ChargeAdd | Esper Cycle | Break |
| --- | ---: | ---: | ---: | ---: | ---: |
| Five ordinary Normal stages | 1 / 4 / 5 / 3 / 2 | 6.121 | 22.299 | 37.203 | 4.499 |
| Present Replay | 7 | 5.146 | 7.101 | 11.802 | 1.400 |
| World's Tide opening | 10 | 13.704 | 0 | 0 | 1.499 |
| Five Katana stages | 1 / 2 / 4 / 4 / 2 | 9.426 | 0 | 0 | 0 |
| Katana finisher | 1 | 5.141, or 10.283 at B4 | 0 | 0 | 0 |
| Plunge in either form | 1 | 0.823 × (1 + height bonus) | 3.0 | 5.0 | 0.6 |
| Support Skill | 1 | 3.428 | 9.5 | 0 | 2.5 |

The Global client export of `DT_SkillDamageData` supplies the packet values. Normal, Skill, Support and plunge share their raw ChargeAdd with eligible living allies at 0.6 times each ally's Charge Efficiency. Hotori gains no Energy from hit packets. The game-side caller eligibility for ally sharing remains inferred. [Typed damage data](../../../../crates/data/src/native_damage/jin.rs)

## Action timing and targeting

- **Normal** uses five stage inputs, looping after stage five. The `Jin_Melee_001..004` `BP_JumpSection` markers and frame thresholds project consecutive Normal input at 298451, 1048201, 765060 and 1130530 µs. Stage five uses ordinary completion. Field exit, another admitted ability, Dash, Jump or an idle gap greater than 2 seconds resets the ordinary chain. Multihit stages use coincident impacts while their native actor-spawn timing remains unresolved.
- **Present Replay** hits at 0.181953, 0.337641, 0.410283, 0.483224, 0.585734, 0.670257 and 0.955666 seconds from input. The first six hits use 0.686 ATK each at level 8 and the last uses 1.030. The `Jin_Skill` `AnySkill` marker plus local contact pauses gives the model's 1.408661-second general recovery. [Skill schedule](../../../../crates/content/src/characters/hotori/skill.rs)
- **World's Tide** delivers opening hits from 2.316080 to 4.002235 seconds. The five-stage Katana chain then uses source count markers and queued attack windows. After ten markers, the next legal Normal input selects the finisher. The finisher ends Time Stop on its hit. Each cast keeps its finite animation recovery. [Katana schedule](../../../../crates/content/src/characters/hotori/katana.rs)
- A held attack during Time Stop uses the same next Katana step with the declared hold as a minimum interval before the next input. Plunge selects the airborne packet for the form at admission. Its hit occurs 32.851 ms after the authored landing, using the Normal talent and the declared height bonus. Recovery after landing is modeled as 340.649 ms normally and 343.912 ms in Time Stop. Plunge preserves the Katana count and adds no stack.
- Each Normal, plunge, Present Replay, World's Tide, Katana and Support damage request uses the [primary-first box limit](../../shared/dummy-targets.md#recipient-caps). Replayed actions use their original owner's recipient rules.

Present Replay's final sphere has the same limit as the boxes. With eleven surviving targets, the seven requests therefore give 70 hits and 11.802 Cycle at level 8. Stage four of the ordinary chain selects a spawn target for each of three actors. Their separate `DamageRange_Jin_Melee5` boxes can each hit ten dummies. `DamageTriggerActorDataTable.PlayerJinMelee5_1` and `_2` limit each actor to one trigger, with a 0.2 s period and `TriggerOnSpawn = false`. The time of the first check remains uncertain.

Both plunge rows have native category X. The damage GEs' `InheritableGameplayEffectTags.CombinedTags` pair `State.Damage.Branch.AirAttack` with `State.Damage.Melee` for the regular plunge and `State.Damage.UltraSkill` for the Time Stop plunge. These tags determine eligibility for matching weapon bonuses.

## Incoming damage

The [simulator ignores these client immunity windows](../../shared/incoming-damage-harness.md#scope-of-scripted-hits).

The `GA_Jin_*` activation components and montage event maps give the following windows. Durations use [World time](../../shared/clocks-and-action-timing.md) and exclude the endpoint.

- Dash grants 350 ms from `Buff_CommonEvade_Property`. A declared Critical Dodge uses the 800 ms `Buff_ExtremeEvade_Property` window. Both end on field exit. The separate counterattack's one-second `_Long` buff starts on its own `Melee.2` event and can end on ability cleanup. A Critical Dodge alone does not start it.
- Ordinary Normal stage four sends `Display.1` at 100 ms. `Buff_Jin_MeleeImmune` lasts 470 ms, through the interval [100, 570) ms.
- Present Replay sends `Common.Display` at 831004 µs of montage time. Two connected `Skill.3` pauses each add 46000 µs. The linear `JinSkillDamage_Curve1` advances 2.5 ms over the first 10 ms and 3.5 ms over 45–52 ms, losing 46 ms by the final knot. This puts `Buff_Jin_SkillImmune` at [923004, 1043004) µs. The last impact pauses local animation while the 120 ms buff continues.
- World's Tide applies `Buff_UltraSkill_ImmuneDamage` at commitment. Its duration policy is infinite. The opening ability removes it at `Common.EndAbilitySkill` (+4682988 µs on its own clock) or earlier replacement or cancellation. The separate Time Stop pause already suspends incoming dummy schedules.
- `GA_Jin_QTE` inherits an activation grant from `GA_QTEBase` and specifies activation removal of that same immunity on the inherited component. The order remains unresolved.

## Follow-up inputs and direct switching

The model projects `GA_Jin_*` montage notifies through reached local pauses to input admission. Native input buffering, late expiry and exact hotfix precedence remain unresolved.

- **Redirect and Jump.** The first three ordinary Normal sections bind Redirect at 455659, 1100204 and 850609 µs after the corresponding action begins. `Melee1` also binds Jump at 322190 µs after its only damage request and contact pause. `Melee2`, `Melee3` and `Melee5` open Jump while further montage requests are pending. Applying those early gates requires separate live contacts in the ordinary damage schedule. `Melee4` spawns damage actors whose delivered hit and pause timing is unresolved, so its early Jump and Redirect gates remain unbound.
- **Skill, Burst and landings.** Present Replay opens Jump at 1193047 µs, after all seven modeled hits and the recording commitment. The recording window continues on its own clock. The World's Tide opening shares its 4604238 µs modeled gate among its supported follow-ups, with the replay dispatch already reached. `Jin_AirAttackEnd` opens Jump 208606 µs after landing including contact pause. `Jin_UltraAirAttackEnd` shares its projected 343912 µs Jump and general gate. An incoming plunge retains the existing recovery-based admission until an airborne transition is bound.
- **Katana and Support.** The five Katana attacks and their finisher bind Jump separately from queued Katana and general recovery. The Jump gates follow the last modeled damage request and the corresponding count marker, so Jump keeps the earned count. A hold still sets the minimum interval before the next input. `Jin_QTE` shares its `AnySkill` gate with Jump. The connected QTE contact adds a 320000 µs source pause.
- **Direct switching.** `Jin_QTE` has an explicit initial change lock in addition to the QTE parent's section limit. `Jin_UltraSkill` has its own opening change lock, followed by the modeled Time Stop field commitment. The finisher's `Jin_UltraMelee_006` change lock lasts 2160101 µs including contact pause, and a longer declared hold extends that deadline. The shared switch cooldown still applies. Ordinary Normal, landings and Dodge use completion where the assets lack an independent change deadline. Source timing provisionally uses Present Replay's Jump opening at 1193047 µs on the modeled Skill clock. Its remaining work continues after an eligible switch. The `AnySkill` markers describe ability input. The ordinary `Melee4` damage actors and their eventual off-field delivery need a separate native lifetime binding before any earlier switch can change their timing.

## Relative combat timer binding

World's Tide pauses relative combat time from commitment through cinematic setup and active Time Stop. `EnterTimeStop` releases the opening cinematic pause component and hands timing to the active mode. The opening `Common.EndAbilitySkill` marker handles ability cleanup. The finisher hit, expiry, defeat or forced cancellation ends the modeled mode pause. The [shared clock matrix](../../shared/clocks-and-action-timing.md) defines which timers, effects and deployed objects advance.

## Unmodeled actions

Outside Time Stop, the held Normal wave and time-control branch have no public Hotori binding. The distance-selected `MeleePre` and `UltraMelee1Pre`, `Jin_Appear` and its parry branch, and the `GA_Jin_PerfectEvade` counterattack have no owner-specific authored path. Ordinary Dash uses shared recovery. Its `GA_Jin_Evade` front and back sections have distinct windows, and `GA_Jin_PerfectEvade` selects direction and an `Atk` follow-up, so the shared Dash cannot stand in for those paths. Remaining cross-ability cancels use the existing admission fallback where native routing or action clocks are unresolved. Frozen Snow Ritual is an out-of-combat action. The authored dummy model has no incoming time-control debuff to cleanse or ignore.
