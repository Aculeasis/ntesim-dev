# Action timing and follow-up inputs

Use this page for the order of inputs and events. Look up a specific transition in the [character cards](../characters/README.md). [Clocks and pauses](clocks-and-action-timing.md) determines how long it takes to reach the selected window.

[Follow-up inputs](#follow-up-inputs) · [Redirect switches](#redirect-skill-swaps) · [Event order](#time-domain-rules-and-hit-cadence) · [Interruptions](#boundary-conditions-and-interruptions) · [Evidence](#timing-evidence-and-limits)

## Follow-up inputs

Automatically timed consecutive actions use the owner's transition for the next input. This includes immediate actions chosen by `if` or `while` using settled state at eligible gates. After the first press, `options swap_delay` offsets explicit and implicit switch presses, and `options input_delay` offsets other presses. Both default to zero. A local `delay()` adds to the next press. Delay elapses on the absolute combat clock after the applicable input window and cinematic release. During the interval, effects settle on their own clocks and admission uses the state at the press. Keep authored waits and observation-only checks at their own boundaries. When available evidence leaves a transition unresolved, use the existing completion policy and name the gap in the owner card.

While a follow-up window is open, a condition that reads `.ready` is checked again when a known cooldown, return lock or passive resource requirement can clear. A `.cd` check also sees the cooldown reach zero. For example, a Skill that becomes ready between two Normal attacks can start at that instant if its own gate is already open. The simulator checks the selected branch again before adding input delay. It does not continuously poll arbitrary expressions such as `.time > 5`.

The separate swap setting models a possible difference in input latency. Whether the client waits for server confirmation on a swap remains unverified in NTE.

Bind a playable ability and section to its montage, notify and input condition. Record the offset, clock and eligibility. Use separate values for contact, input buffering, transition, switch lock and cinematic release. The simulated deadline can be stored in exact microseconds even when its client binding is provisional. Treat video timings as approximate observations and include contact pause only where the model has already reached its cause.

A grounded Normal transition requires the corresponding next ground section. An authored plunge can share that Normal's ability ID and still has its own landing input. Its press uses ordinary recovery until an owner-specific transition into plunge is established.

### Grounded Normal after Riposte

The attack montage selected by Critical Dodge has its own `BP_JumpSection` for the next grounded Normal. These are the saved client markers in seconds for the armed or active form. The destination comes from the section name. A section may issue several distinct damage requests.

| Attack montage | LinkValue | nFrame | EndLink | Section |
| --- | ---: | ---: | ---: | --- |
| `Nanally_PerfectEvadeAtk` | 0.16690038 | 23 | 0.9942697 | Melee3 |
| `Mint_PerfectEvadeAtk` | 0.08145839 | 15 | 0.96183836 | Melee3 |
| `Daffodill_PerfectEvadeAtk` | 0.163402 | 20 | 0.8646001 | Melee3 |
| `Blackbird_PerfectEvadeAttack` | 0.084715 | 25 | 1.29346 | Melee2 |
| `Blackbird_Evolve_PerfectEvadeAtk` | 0.084715 | 20 | 1.0009954 | Melee3 |
| `char_m_PerfectEvadeAtk` | 0.29464 | 1 | 0.976638 | Melee1 |
| `char_f_skill_Extremevadeatk_Montage` | 0.29464 | 1 | 0.976638 | Melee2 |

For these transitions the simulator models opening at `LinkValue + nFrame / 60 + fDelayTriggerTime` with a 0.01 s trigger delay. Round each endpoint up to microseconds and exclude the end. Project both through reached owner pauses. The frame and delay interpretation is provisional. The exact first legal press has not been measured in game. After expiry use ordinary recovery and restart at Normal 1. Replacing the attack discards the window. Daffodil’s held Branch and Mint’s explicit approach attack use separate sections and wait for ordinary Riposte recovery.

### Protection and deliberate interruption

For ordinary same-owner attacks, Skills and Ultimates, protect remaining direct contacts and effect markers on the current action clock through ordinary completion. Recompute the transition after each settled event so hit pause applies only when caused. For example, Elyms' first Skill can accept a second at 818769 µs, while its last connected hit arrives at 821274 µs. Jump and Dodge use their native gates and can sacrifice hits. A held follow-up still needs to fit the owner's combo rules. Chiz buffers a paid Full Grain during a two-stock hold. Protect only the spawn of Chiz's fourth Normal and Blackbird's fifth evolved Normal. Their pulses continue after the next press.

An [exact press](../../NTE_DSL.md#input-windows) uses elapsed absolute time. In two 120 Hz recordings the Ultimate interrupted Lacrimosa's Tomato Devil and Daffodil Skills at approximately 492 ms and 275 ms, respectively. Neither recording establishes the earliest legal input. The modeled Tomato Devil has no contact before the cut. Daffodil's first contact at 196675 µs precedes the cut in the simulation. The recording shows no visible Break step before the Ultimate and cannot resolve individual small hits. Model an available same-owner Ultimate as able to interrupt from the start of an attack or Skill, subject to resource and owner restrictions. Player reports extend this to Elyms' second and third Skill pauses. End only the replaced pause. Linko's barrage uses this assumption without an independent recording. Her partner selection pause retains its release gate.

Only outstanding requests on the interrupted cast are discarded. Already reached effects, costs and cooldown starts remain. A packet modeled at the press itself settles before another button at the same timestamp. A committed independent producer continues on its own clock.

### Redirect Skill swaps

The simulator assumes an ordinary tap Skill allows switching at commitment. Sakiri switched before the Jump window with a press 267 ms after Skill input. Jiuyuan also switched before recovery. These observations leave the earliest legal press and native buffering unknown.

Apply explicit switch restrictions, cinematic release and required hold or release input before adding the independent switch delay. [Linko's barrage and selection](../characters/linko/action-damage.md#follow-up-and-direct-switch-windows), Chiz's committed afterimage and buffered Full Grain, and Iroi's held Transform follow their own input rules. Jump and Move windows govern their own inputs. An intervening `wait(0)` requests ordinary completion.

After an early switch, the outgoing Skill continues during allied cinematics and active Time Stop. Daffodil's late slashes overlap Elyms' second Skill and Ultimate. The model extends this observation to other Skills and Hotori's Time Stop. Pending attacks keep their owner, targets and contact pauses. Interruption and defeat still apply. The cast can reach a cooldown marker during a pause, but the cooldown itself uses World time. Fields, projectile travel and ongoing effects keep their own clocks.

A [copied Lacrimosa form](../characters/lacrimosa/action-damage.md) can extend the [personal return cooldown](#action-timing-specification) until the transformation ends. Ordinary cast recovery alone does not block entry.

## Caller-timed Normal chains

For research inputs using this convention, each stage delivers its packets in order at the caller's primary impact time. The chain loops after the last stage. A different admitted ability, field exit or more than two seconds between input starts resets it. A same-actor switch or a gap of exactly two seconds preserves it. This convention leaves native buffering, travel and packet spacing unresolved.

## Action timing specification

- **Single real combat-time axis**: Time in the simulation advances monotonically along a continuous timeline `[0, T]` (expressed in milliseconds or seconds). Discrete frame approximations are converted to exact decimal timestamps.
- **Action progression stages**: CastStart checks admission and reserves resources; HitDelivery settles each discrete packet and its callbacks; EarliestCancel opens the selected input gate; RecoveryEnd returns the finite action to idle. These timestamps stay absolute while the selected action context determines progression.
- **Switch lock and cooldown.** The client asset `Blueprints/Abilities/BP_HTAbilityDataAssetSet` sets `ChangePlayerOutCD = 0.9` and `ChangePlayerCD_Public = 0.0` seconds. A successful field transfer starts a 900000 µs absolute timer on the departing character. Observed returns after Ultimates and Hotori's Time Stop occurred with less than 900 ms of World time elapsed. The model counts all pauses toward re-entry, including Elyms' second and third Skills based on player reports. Other ready characters can enter immediately. A return is legal at the deadline. The engine checks the incoming character at the actual press after any input delay and rejects an early return without waiting. Idle swap footage supports individual cooldowns but cannot establish the exact threshold or rule out a short global restriction. Owner montage switch gates are separate finite action deadlines. Persistent constructs and periodic carriers use their declared World/activity/ObjectLifetime clocks under the shared pause policy.

## Time-domain rules and hit cadence

- **Event-driven advancement**: The simulation engine advances directly between causal events (hit delivery, buff expiration, resource tick, cooldown reset) rather than busy-polling.
- **Equal-timestamp causal ordering**: mode transitions; scheduled action admission; resource costs; buff ticks/expiry; hit delivery; reactions/Break; proc callbacks; settlement/death and endpoint teardown; observation. Source replay uses AfterSettledEvents admission so reached same-time causal work finishes before the next authored input. Sequence resolves remaining ties.
- **Hitstop modeling**: consume the reached owner's explicit source duration, dilation rate and overlap rule. Local hitstop changes finite action progress while World timers continue whenever no global timer pause is active. There is no universal added delay for every heavy hit.

## Boundary conditions and interruptions

- **Pre-hit interruption** cancels unissued finite work under the owner's actual cancellation policy and retains committed costs. At equal timestamps, a delivery preceding settlement/interrupt priority remains delivered.
- **Hotori Time Stop** freezes ordinary World timers and autonomous activity. [Continuing Skills](#redirect-skill-swaps) progress even during an overlapping cinematic. Permitted Hotori actions, replay and the living B2 Vita Bud attack exception remain subject to other cinematics. Deployed-object lifetime follows its separate declared policy.
- **Multi-target simultaneous hits** preserve deterministic dummy-index order and source-specific recipient caps.

## Timing evidence and limits

A montage offset alone cannot establish native playback speed, the time of a hit or the earliest legal switch. Coincident simulated hits may reflect missing timing data. The [Drive Calculator](../../DRIVE_CALCULATOR_RESEARCH.md) documents the limits of montage inference. Compare the owner’s packet receipts and source fields when choosing a fallback.

The notify index records coordinates, cancellation labels and field pointers. Native enums confirm the labels. Conditions remain in the original exports. Wrappers such as `BP_CanBreakSkill`, `BP_CantChangePlayerNS` and `BP_NanallyCatFuncNS` inherit native classes, leaving their implementation unresolved.

Cooldown and cancel curves establish configured values only. Countdown start, progress, modifiers and owner overrides need separate evidence. A legal rotation that distinguishes competing windows can test a proposed model. Preserve unresolved intervals explicitly. A missing duration cannot justify a zero-time transition.

## Reached shared montage caller

The October 17 Mint investigation follows the initial bundle's `GA_MeleeBase -> GA_MontageBase -> GA_HTAbilityBase` and `GA_SkillBase -> GA_MontageBase` chains. In `GA_MontageBase:ExecuteUbergraph_GA_MontageBase`, statement 1603 calls native `GetMontagePlayRate`; statement 1660 passes its result to `AbilityTask_PlayMontageAndWaitForEvent:PlayMontageAndWaitForEvent`. The separate literal 1.0 argument is not a replacement for that returned play rate. `OnReceiveEvent` forwards the received tag/data to `ApplyEffectContainer(..., -1)` and `K2_SpawnAbilityActorsEffect`; this binds the ability's event map to a reached caller without recovering native notify frequency or damage delivery. The OnInterrupted and OnBlendOut delegates reach `K2_EndAbility`; downstream cancellation, pending hits and cleanup still require the native task/ability consumers.

`BP_SendGamePlayEvent`, `BP_CanBreakSkill` and `BP_CantChangePlayerNS` wrap native `NotifyState_SendGamepPlayEvent`, `NotifyState_CanBreakCurSkill` and `NotifyState_CantChangePlayer`. Their intervals alone give no measured input or switch deadline. The hold/release path also uses native `CheckNeedUseReleaseTask`, `GetHoldTime`, `WaitInputReleaseTask` and `AbilityTask_JumpSection`. [Mint's event coordinates and stop conditions](../characters/mint/action-damage.md#action-timing)

## Damage-trigger actor configuration recovered, October 18

The saved expansion's warning-free **DamageTriggerActorDataTable#/0/Rows** contains **329** rows of **DamageTriggerActorStaticData**. A targeted join of actual roster **DamageTriggerConfigID** fields finds **82** serialized caller entries and **59** literal IDs; owner cards retain their event/container/config pairs. One caller spelling, `playerLacrimosaMelee3`, differs only in case from the table's `PlayerLacrimosaMelee3`; it is recorded as a lookup variant rather than silently inventing another row. A matching row name without an actual caller is not a bound action train.

The caller tables in the owner cards join saved ability or projectile subobjects to the configuration row and effect container. Source ordinals refer to the original bundle objects. Read each configuration tuple in this order.

`(DelaySpawnTime, DelayTriggerTime, Period, duration, MaxTriggerCount, TriggerOnSpawn)`

These serialized inputs establish neither measured hit times nor counts. Treat control and support effects separately from the damage projection. Preserve all six fields. `TriggerOnSpawn=true` is not automatically an extra `1 + MaxTriggerCount` hit, a positive duration is not recovery, and `Period=0/-1` or `MaxTriggerCount=0/-1` is not automatically zero damage, an infinite attack train or a chosen frequency. Native sentinel handling, cap scope, first/last tick, pauses, gameplay-scale propagation and pending cancellation remain open. Multiple spawn entries can have different admission conditions and must not be summed before those predicates are applied; HitBack/Float and empty effect lists are distinct from damage classes.

**BP_DamageTriggerActorBase** inherits native **DamageTriggerActor** and supplies no Blueprint function body for its scheduler. The reached common montage caller above binds event maps to spawning, but actual **AbilitySpawnDamageTriggerActor**, **ProjectileSpawnDamageActorsEffect** and DamageTriggerActor initialization/dispatch still own successful spawn, repeat, target and clock behavior. A manually registered timer in a subclass is a separate source route, not another copy of the table's periodic packet. The shared protected-native-body barrier remains; locating these inputs does not replace the real combat-time denominator with an asset clock.

## Reached trigger-ability dispatcher recovered, October 18

Warning-free initial **GA_TriggerGEBase:K2_ActivateAbility#/3 → ExecuteUbergraph#/2**, 1282..1409, calls the GameplayAbility parent and **K2_CommitAbility**; a failed commit skips the dispatch path. On success, **DelayExecContainer <= 0** iterates TriggerEventTags directly. With a positive value it instead uses a latent loop: **FirstExecute=true** dispatches the first tag immediately; false waits DelayExecContainer before that first tag. It then waits DelayExecContainer after **each** dispatched tag, including the last, before checking completion. Thus positive DelayExecContainer does not by itself delay the first packet, nor does DelayEndAbility alone describe the complete configured lifecycle. The CDO **#/5** supplies FirstExecute=true, Input_Pressed and ServerInitiated; a child override must be checked separately. These are source inputs, not proof of a particular authority/clock outcome.

Each tag reaches **CustomEvent#/1 → /2**, 2237..2271, calls native **K2_CanApplyAbilityEffect**, and only if allowed constructs event data with avatar as Instigator, null Target and empty target data. It requests **ApplyEffectContainer(tag,data,-1)** and **K2_SpawnAbilityActorsEffect(tag,data)**. A positive **DelayEndAbility** creates a WaitDelay then ends on its OnFinish callback; a nonpositive value ends directly. Native commit/cost settlement, CanApply predicate, latent cancellation, task clocks, actual application and actor initialization remain required. Same-tag direct and spawned containers are both reached requests, not automatically two independent delivered packets.

Actual inherited consumers in the saved sources include **GA_Nanally_TriggerSpawnProjectile** and **GA_MintActorWind_Skill**, plus **GA_Oneiroi_TriggerGEBase** and its Branch/Awaken2 children; class bindings are retained in `trigger-subclass-headers.txt`. The Oneiroi wrapper independently waits **FirstDelay > 0** before invoking this parent, otherwise invokes it directly. Its WaitDelay and the parent's DelayExecContainer/DelayEndAbility are separate layers, not duplicate or interchangeable first-hit offsets. Owner cards retain their literal values and packet identities.

## Time-function parameter metadata

Function **parameter declarations** establish input signatures independently of protected implementation bodies:

| Function | Ordered input declarations | Consequence for reached callers |
| --- | --- | --- |
| AbilitySystemBlueprintLibrary.RefreshActiveGameplayEffectDuration | TargetASC, GameplayEffectClass, **AddStackCount**, OptionalInstigator, NewInstigator, NewEffectCauser, NewSourceObject; separate ReturnValue | Zankou passes an integer stack-add request, rather than a seconds input. OptionalInstigator and replacement attribution slots are distinct. |
| AbilityCharacter.K2_SetGameplayEffectTimerPauseOrNot | GameplayEffect, bPause, **PausedType**; separate UnderlyingType descriptor | Mint/Blackbird pass pause type 2; no extra fourth runtime argument or recovered universal pause follows. |
| Four-input SetCustomTimeDilation overload | **NewDilation, DilationType, bReplicate, bUsedParticle** | The common player-tenacity cue requests 0.01/1 with type 5, false replication input and true particle input. The separate one-input overload declares only Dilation. |
| AbilitySystemComponent.K2_ModifyActiveEffectStartTime | GameplayEffect, **StartTimeDiff, SourceAbilityComponent, LimitFinalDuration, bLimitToEffectDuration** | Linko's 0, Aurelia's 2 and shared Stain's 8 are start-time-difference inputs. The -1/false arguments belong to duration limiting, rather than stack count or source replacement. |

The four-input dilation overload's DilationType enum corresponds to **Character.TemporaryCustomDilationMap_Key**; its type is **ECustomTimeDilationType**, binding **5=TimeDilationArmorBroken** (and 3=TimeDilationBuffEffect). The pause function's PausedType uses **EPausedGEType** (0=None, 2=Func, 4=SkiaUltraSkillActor); retain the call's numeric type 2 rather than asserting an unverified enum linkage.

This establishes parameter identity/order/type inputs, not successful mutation, selection of every matching effect, cap/overflow, null-source behavior, sign/limit arithmetic, snapshot replacement, clock advancement, nested-pause arbitration or timer restoration.

## Release-task and latent-delay declarations

The same read-only metadata method recovers **WaitInputRelease(OwningAbility, AutoTriggerTime, bTestAlreadyReleased)** with a separate task ReturnValue, and **Delay(WorldContextObject, Duration, AcceptTimeDilation, LatentInfo)**. These distinguish a task's automatic-trigger input from a Blueprint comparison of reported TimeHeld, and a requested dilation-aware latent delay from a generic fixed real-time wait. They do not recover the automatic/release callback arbitration, activation clock, cancellation, dilation composition or actual elapsed time.

The reached **GA_Shinku_Evade** passes **AutoTriggerTime=0.25, bTestAlreadyReleased=false**, then its callback explicitly requires bAuto=true before the already located FrontEvade/state/carrier checks. **GC_BlackBird_UltraSkill_Transform_test** instead passes **Duration=0.1, AcceptTimeDilation=true** before its paused transformation-carrier requests. Neither declaration establishes a .25/.1 real-second combat deadline. The selected Mint reference search finds only a separate Support dissolve helper and Dark Weapon candidate for this pair of functions, not a new ordinary Mint hold/release consumer; preserve the existing ordinary hold-task boundary.

The Shinku/Blackbird calls are warning-free; the separate Dark Weapon candidate has scoped read errors and is not ordinary-kit evidence. No protected native body was recovered or game code executed.

## Shared dodge, reaction and parry clock requests

Warning-free shared cue/carrier joins resolve four additional clock consumers. These are explicit actor-dilation requests, separate from the named Mint Skill-end timer pause and from natural resource/GE clocks. All calls below pass **bReplicate=false, bUsedParticle=true** after the type; no explicit authority predicate appears in these bodies.

| Carrier → cue | Reached request and cleanup | Distinct serialized timing inputs |
| --- | --- | --- |
| Buff_ExtremeAtk_TimeDilation#/2 → GC_CommonDisplay_ExtremeTime | OnWhile independently casts **MyTarget and EffectContext.EffectCauser** to ability characters and requests **0.1, type 3** on each; OnRemove requests **1,type 3** on each. The execution-flow continuation attempts EffectCauser even when MyTarget's cast fails. | Carrier HasDuration **0.27**. A separate Boss07 carrier shares this cue; that does not make its scene-specific admission ordinary-kit evidence. |
| buff_reaction_display6#/1 → GC_CommonDisplay_Reaction6 | OnWhile casts **MyTarget** and requests **0.12,type 3**; OnRemove requests **1,type 3**. BeginPlay adds no mutation. | Carrier HasDuration **0.36**. The legacy Six suffix alone does not identify a current reaction's causal producer. |
| Buff_Parry_Common_MonsterTimeDilation#/1 and _NoneDis#/1 → GC_Parry_MonsterTimeDilation | OnWhile casts MyTarget, waits **Kismet Delay 0.3**, then starts a timeline. Its Update requests **curve output,type 5**; Finished returns without a separate reset. OnRemove requests **1,type 5** after its own MyTarget cast. | Ordinary carrier HasDuration **0.8**, NoneDis **0.25**; timeline length **0.5**, cubic keys **(0,0.05),(0.5,1)**. These are not a flat .05 multiplier for .8 real seconds. |
| Buff_Parry_Common_PlayerTimeDilation#/1 and _NoneDis#/1 → GC_Parry_PlayerTimeDilation | OnWhile casts MyTarget and starts a timeline; Update requests **curve output,type 5**. Finished and a successful OnRemove cast both reach the reset **1,type 5** using the saved OnRemove-cast variable. | Ordinary carrier HasDuration **0.5**, NoneDis **0.25**; timeline length **0.65**, one serialized cubic key **(0,0.01)**. Do not invent the missing terminal curve key or infer a .65 real-second player freeze. |

Type 3 is **TimeDilationBuffEffect**, type 5 **TimeDilationArmorBroken**, under the native enum/type join above. The Player Finished path reaches the saved **K2Node_DynamicCast_AsAbility_Character_1** assigned on removal, rather than the OnWhile player variable; its successful receiver before OnRemove is not established by that callback alone. Neither parry OnRemove body explicitly stops the timeline or cancels the monster's latent Delay. The NoneDis monster carrier's .25 input is less than the .3 delay input, and the ordinary player carrier's .5 is less than its .65 timeline length: native duration domains, cue destruction/reuse and latent/tick cancellation must decide whether a pending slow request survives removal. Adding .3+.5 or rescaling a carrier by its dilation input does not recover that settlement. These exact differences matter to the real combat-time denominator and later legal input/cooldown/resource progression.

The eight actual carrier→cue edges in this selected six-cue pass include [Reaction3](cycle-source-findings.md#reaction3-removal-tail-and-unbound-scorch-start-candidate-checked-october-18) and the scene-specific Boss07 edge; **GC_Reaction_ZhouAn_Start has no saved carrier edge**. No global “all buffs pause” rule, parry reward or Hotori Time Stop timing is established by these requests.
