# Shinku — client evidence

[Combat reference](action-damage.md) · [Evidence and version limits](../../shared/evidence-applicability.md)

## Provenance

- Model and checks: [`reviews/q10-game-action-binding/shinku-action-binding-model.json`](../../../../reviews/q10-game-action-binding/shinku-action-binding-model.json).
- Owner supplements: [owning Rust checks](../../../../crates/content/src/simulation/tests/shinku_actions.rs), [`shinku-normal-chain.json`](../../../../reviews/q10-game-action-binding/shinku-normal-chain.json).
- Frozen inputs: `data/extracted/guide_shinku.json`, `data/extracted/neverness_shinku.json`, [consumed typed damage rows](../../../../crates/data/src/native_damage/shinku.rs) (original `DT_SkillDamageData` export is cache-only), `1076AwakenEffect` (cache-only awakening source), `DT_GameplayAbilityTipsData` (cache-only source; [consumed action titles](../../../../crates/data/src/ability_titles.rs)), `DT_GameplayAbilityTipsData` (cache-only source; [consumed action titles](../../../../crates/data/src/ability_titles.rs)).

## Lone Stride

`DT_ReactionExtendDataTable` row 1076 binds `RangeDamageGE` to `Buff_Shinku_ReactionAOE`. Its duration is 0.5 s. The begin event applies `Buff_Shinku_Reaction_AtkUp`. The associated `GC_Shinku_ReactionAOE.OnRemoveEvent` builds and applies the effect container for `DamageRange_Shinku_ReactionAOE` and `GE_Player_Shinku_ReactionAOE_Damage`. The damage row has `ChargeAdd = 10`. The [implementation](../../../../crates/content/src/characters/shinku/passive.rs) assumes natural expiry on the World clock. Cinematics suspend the timer. A normal switch preserves the pending hit. Defeat cancels it even if Shinku revives before expiry. Other early removal and out-of-range misses remain unmodeled.

## Client assets and event bindings

See [Reference guide](https://neverness.app) and [Neverness](https://neverness.app/characters/shinku).

### Alternate actions and packet inputs

The [typed packet rows](../../../../crates/data/src/native_damage/shinku.rs) retain the consumed `DT_SkillDamageData` coefficients, categories and resource inputs. See the [packet bindings](action-damage.md) for action order and multiplicity.

The client rows below lack a simulator binding. Damage coefficients are for talent levels
1 / 8 / 9; resources are raw per packet.

| `GE_Player_Shinku_` suffix | Category | ATK | Charge / Cycle / Break |
| --- | --- | --- | --- |
| `PerfectEvadeAttack_Damage` | Z | 1.425 / 2.442 / 2.638 | 2.900 / 4.800 / 2.500 |
| `PerfectEvadeAttack_Rage_Damage` | Z | 1.675 / 2.871 / 3.100 | 3.400 / 5.600 / 2.500 |
| `AirAttack1_Damage` | X | 0.770 / 1.320 / 1.425 | 1.560 / 2.560 / 0.800 |
| `AirAttack_Rage_Damage` | X | 0.600 / 1.028 / 1.111 | 1.200 / 2.000 / 0.600 |

Critical Riposte uses GAName `GA_Shinku_Skill` (Normal) or `GA_Shinku_Melee` (Rage), Support QTE uses `GA_Shinku_QTE`. All damage rows deal COSMOS damage. Ordinary Burst `GA_Shinku_UltraSkill` enters Surging Crimson (13 s duration) granting +30% DMG bonus (+60% at three-selection resonance_3); ordinary `GA_Shinku_Skill` does not enter Surging Crimson. A6 adds +30% ratio to Scarlet Descent, Crimson Judgment, and Dragonflame Verdict packets during Surging Crimson.

### Passives and reaction enhancements

- **Passive 1 (Breakthrough 2):** `GA_Shinku_Passive_1` binds `Buff_Shinku076_Passive1`. `DT_ReactionExtendDataTable` row 1076 binds `ReactionAbilityID=GA_Shinku_Passive_1` with `Buff_Shinku_ReactionAOE` (Cosmos reaction 7 AoE damage).
- **Passive 2 (Breakthrough 4):** `GA_Shinku_Passive_2` binds `Buff_Shinku076_Passive2`.

### Awakenings

- **A1:** Shinku's damage ignores 12% of the target's DEF (`TargetDefIgnore = 0.12`).
- **A2:** Reduces the target's Cosmos Resistance by 10% for 20 s after the Ultimate hits.
- **A3:** Keeps Menacing Gaze active after switching characters and allows Shinku to gain Menacing Gaze stacks while off-field.
- **A4:** Increases the Menacing Gaze stack cap to 16. Enhances the triggered Instant Strike when Menacing Gaze reaches 16 stacks with forced knockback, stun, and +20% additional damage.
- **A5:** Increases Shinku's DEF by +50% and Interruption RES by +50% during Surging Crimson, and recovers HP equal to 300% Base ATK after casting Scarlet Descent.
- **A6:** Increases damage ratios for Scarlet Descent, Crimson Judgment, and Dragonflame Verdict by +30%, with vacuum pull.
- **Resonance 3:** Increases the skill level of Basic Attack, Redirect Skill, and Ultimate by +1; increases DMG dealt by an additional +30% while in Surging Crimson.
- **Resonance 6:** Increases Shinku's Crit Rate by +10% and causes her damage to ignore 15% of the target's DEF.

### Menacing Gaze requirement bodies

In seven recorded A0 switches the off-field portrait showed zero stacks. Six returns showed a first stack within a second of the portrait change. One showed no readable stack during the visit. The two visible second stacks followed about a second after the first. The HUD cannot establish when the game starts its timer.

The client sets `UnAttackDuration` to 2 s. The Watch effect has a 1 s period with no immediate periodic execution. Below A3, `Con_Shinku_Watch` requires control and leaving the field removes Watch. The `NeverReset` policy preserves the period when stacking an existing effect. It leaves the phase after removal and reapplication unresolved.

The initial bundle's `Con_Shinku_AddWatch:CanApplyGameplayEffectContent` (`#/2`) reads the **instigator ASC**. Presence of `Buff_Shinku076_Level4` explicitly returns true; otherwise successful lookup of `Shinku_Watch_Stack_L0=8` accepts only **current `Buff_Shinku_Watch` count < 8**. This locates the base add predicate; it does not prove the final A4 storage cap or the number of grants per tick.

`Con_Shinku_WatchEx#/2` accepts **IsUsingEvade OR `Buff_Shinku_ParryMark` present** on its first valid-character branch. Otherwise it requires both Level 4 marker and **Watch count >= `Shinku_WatchExStackL4=16`**. These are alternatives, not a requirement to accumulate 16 stacks for every enhanced Instant Strike. The expansion's `Calc_Shinku_WatchStack#/2` returns `max(instigator Watch count,0)` and does not consume it. Actual event frequency, off-field delivery, subsequent consumption/reset and Rage input cleanup remain open; a requirement query must not mutate the count merely to predict eligibility. All cited functions are warning-free.

Both `GE_Player_Shinku_Watch_Damage` and `GE_Player_Shinku_WatchEx_Damage` bind additive `CoefModify` to `Calc_Shinku_WatchStack` in `CustomApplicationModifierInfos`. Their respective `DT_ShinkuEffectFigure` curves, `Shinku_Watch_Coef` and `Shinku_WatchEx_Coef`, are constant at 1. Each stack therefore adds one copy of the corresponding packet's base coefficient.

On `GE_Player_Shinku_Watch_Damage`, additive `SumCosmosEfficiency` uses that calculator with `Shinku_Watch_SumCosmos` fixed at 1. Each stack adds one copy of the [native Cycle grant](../../../../crates/data/src/native_damage/shinku.rs). The recorded Support switch after two Skills is reachable from zero Cycle with this base grant included.

The same effect gives `UnbalAccrueEfficiencyAdd` a constant +1. The model applies it once per Instant Strike. Across the two opening Skill windows, the observed gauge loss was 43 pixels. The model predicts 44.30 pixels with the bonus and 33.22 without it. The windows include Skill hits, so they cannot isolate the proc. The exact timing of the later Break remains unresolved.

Individual Effect3 describes off-field Watch persistence. Three-selection resonance_3 describes an additional **30%** during Surging Crimson; the source below explains how eligible ordinary Rage packets reach **60% total**, rather than treating that as a single 60% resonance grant. This research does not change runtime awakening selection.

### Rage bonus class split

`Buff_Shinku_Rage#/2/Properties/CustomApplicationModifierInfos` binds additive DamageUpGeneralBase to `Calc_Shinku_RageDmgUp`, multiplier 1, gated by `Con_Shinku_IsRageDamage`. The warning-free calculator (`#/2`) explicitly treats class-display strings **GE_Player_Shinku_WatchEx_Damage_C**, **GE_Player_Shinku_Watch_Damage_C** and **GE_Player_Shinku_ReactionAOE_Damage_C** separately: they receive only `Shinku_Rage_DmgUpEx_L3=0.3` when the instigator has `Buff_Shinku076_Level3_extra`, otherwise initialized zero. Other packets receive `Shinku_Rage_DmgUp=0.3`, plus the same 0.3 resonance increment when present. Both figure rows are sampled at coordinate 0. Thus ordinary admitted Rage packets give **0.3/0.6**, but those three special classes give **0/0.3**, without/with resonance. A blanket 60% bonus on every Rage-associated packet would be wrong.

`Con_Shinku_IsRageDamage#/2` accepts the same three class strings directly; other effects must satisfy **AssetTagHasAllMatchingGameplayTags([Ability.Player.ShinkuRage])**. This locates packet admission and zone, but the native current-damage getter/capture, effect callback context and Rage state lifecycle remain open.

### Rage logic-object configuration

The expansion's `player_076_shinku#/28/Properties`, `ShinkuLogicObj`, sets **UnAttackDuration=2.0**, `ObservationStatusGE=Buff_Shinku_Watch`, and trigger event **Ability.Player.ShinkuWatchDamage**. It binds separate `UltraSkillCostValue`, `AwakeningUltraSkillCostValue` and `SkillCostValue` to **ShinkuUltraEnergyMax**, **ShinkuUltraEnergyMaxL1** and **ShinkuSkillEnergyMax**, each with explicit multiplier 1. Native admission must choose the applicable branch; no cost is inferred from the similarly named ordinary Ultimate Energy capacity.

Configured mesh-state events are `Ability.Player.Shinku.Rage` and `...RageMove`. `EnterStateBreakChangeMeshStates` lists Swimming, Dialogue, Sequence, LevelTransfer and DrivingWaterVehicle. Those declarations are not proof that every switch or two-second attack gap exits Rage. The player export has three warnings; its logic-object fields and warning-free Watch helpers above narrow the source boundary, while the native ShinkuLogicObj still controls resource mutation, callback clocks and input arbitration.

### Rage healing basis

`GE_Player_Shinku_Skill1_Rage_Recover#/1` selects `CustomReplyHealthExecution`, supplying a Source/snapshot SkillCoefficient custom magnitude from `Calc_Shinku_Recover`. The latter (`#/2`, warning-free) returns `instigator GetAtkBase * DT_ShinkuEffectFigure#/rows/Shinku_DmgRecoverHpL5`, evaluated at coordinate 0, whose value is **3**. With base ATK 1000 and final ATK 1500 the supplied heal magnitude is **3000**, before native healing modifiers/clamp; it is not 4500 and does not read recipient MaxHP. Native execution recipient, A5 event admission, actual application frequency and rounding remain open.

The second Scarlet Descent strike checks A5 on the attacker and grants a non-refreshing 0.3 s effect that requests a self-heal on entry. The simulator schedules one heal at that strike's impact time. Native application on a miss or repeated application across recipients remains uncertain.

`GE_Player_Shinku_Watch_Damage` has a separate `Con_Shinku_CheckAddWatchEx` path. On a valid target it checks `Buff_Shinku_WatchDamageCD` before requesting that 1.8 s carrier and the conditional bonus effect. The simulator consumes one stored stack count on contact. Native arbitration when the target already has the carrier remains unresolved.

### Located target-state selectors and Rage movement gate

`JumpSection_Con_Shinku_Melee5_Check:CanJumpSection` (`#/1`) explicitly returns true for invalid targets/failed ability-character casts or **IsBalancedingState()**; on its remaining valid path it returns **NOT SkillEffectComponent.IsInFloatingEffect(0)**. `JumpSection_Con_Shinku_UltraSkill_Check#/1` instead explicitly rejects invalid targets/casts and returns **NOT IsBossCharacter() AND LimitFloating_Floating==0**. These warning-free selectors make different failure and airborne decisions; their native callers/section precedence remain required before deriving a universal finisher policy.

The expansion's `Con_Shinku_CanBreakMoveRage#/2` returns the valid instigator player's **IsUsingAnyMontageAbility()** directly. `Buff_Shinku_RageMove#/2/Properties/BuffEventEffectData/0` uses it specifically to gate **removal of RageMove on SKILL_BEGIN**. Separate CHANGE_ROLE_OUT and INTERACTENTRY entries request removal without that requirement, and DeadRemove=true. This is not a gate on granting RageMove or a two-second timeout, and must not be transferred to the distinct Rage carrier. Actual callback delivery and native Rage logic remain open.

### Passive description coverage, reviewed October 18

Saved description source: `guide_shinku.json`, `skills[4..5]` (the saved extractor labels these passive records as Support Skill). These are description-level constraints, not recovered native callbacks.

Lone Stride describes off-field characters sharing the active characters Ultimate Energy gain during Charge. While Shinku is active in Charge, it also describes one area packet starting at 400% ATK, scaled by Normal talent, and self ATK +5% for 30 s up to ten stacks, with 1 s cooldown. Wrathscale describes Ultimate damage +50% against non-Bosses. Native recipient efficiency/carry, Charge event ownership, recursion, ICD capture and Boss classification remain open; these cannot be replaced by ordinary per-hit energy assumptions.

### Wrathscale damage zone and predicate

`Buff_Shinku_DmgUp_Pas2#/1/Properties/CustomApplicationModifierInfos` supplies additive **DamageUpGeneralBase**, multiplier 1, through `Shinku_DmgUp_Pas2=0.5`. `/2` requires `Con_Shinku_Passive2`, whose warning-free function checks the instigator's `Buff_Shinku076_Passive2`. The modifier's own `Con_Shinku_DmgUp_Pas2#/2` requires a valid effect cast, **AssetTagHasAllMatchingGameplayTags([State.Damage.UltraSkill])**, and **NOT IsBossCharacter(TargetActor)**. This is a located per-packet/non-Boss 50-point bonus in the ordinary damage zone. Existing 20% general plus this 50% gives a 1.70 bonus factor, not 1.80 from multiplying 1.2 by 1.5. Native Boss classification/capture remains open; the tag condition does not grant every Rage or Watch packet an Ultimate bonus.

### Rage duration mode split and A6 coefficient consumers

Initial `Buff_Shinku_Rage#/2/Properties/DurationMagnitude` selects `Calc_Shinku_RageDuration`. Its warning-free `#/2` function evaluates `Shinku_Rage_Duration=13` at coordinate 0 when **IsHybridMode(OwnerActor)** is true; otherwise it explicitly returns **22.2**. The current 13-second model corresponds to one source branch, without recovering mode classification or the live pause/expiry clock.

`Calc_Shinku_RageSkillDmgCoef#/2` tests instigator `Buff_Shinku076_Level6`, returns **Shinku_RageSkillDmgCoefL6=0.3** on the successful selected path and explicit zero without it. It is bound with multiplier 1 to **CoefModify** by `GE_Player_Shinku_Skill1_Rage_Damage#/2`, `Skill2_Rage_Damage#/3`, and `UltraSkill2_Rage_Damage`, `UltraSkillPre_Rage_Damage`, `UltraSkill_Rage_Damage`, each `#/2/Properties/CustomApplicationModifierInfos`. This locates A6 on five exact packet classes, including the pre-hit; it is not a universal extra 30% DamageUpGeneralBase or a change to the separately recovered healing basis. Native CoefModify composition and actual packet dispatch remain open.

### RageMove input-release and cleanup source

Initial warning-free **GA_Shinku_RageMove#/2** enters `/1` at 1253, calls GA_TriggerGEBase activation, then requests **Buff_Shinku_RageMove** on its avatar only on the authority path. A separate **WaitIntervalTick(self,0.1,0,false)** task is registered directly on the non-authority path, or after the grant path when **IsOnlyStandalone** is true. Thus the reached polling route is not exclusively standalone, and the 0.1 input is not evidence for a universal real-time cadence.

The tick callback (`#/5` → `/1`, 549..1252) reads local player-controller **CacheAbilityInputHistory[1]**, validates its nested AbilityInputHistory index **TailIdx**, and requests end when the selected record's **bPressOrRelease is false**. Invalid controller/history indices return without that end request; no elapsed-duration threshold is tested. The finished callback merely stores its elapsed value. **K2_OnEndAbility** (`#/3` → `/1`, 1344..1505) calls the parent and requests removal of all RageMove stacks after a valid avatar-player cast, without a cancellation branch. This locates a release-history gate and cleanup request, separate from the existing SKILL_BEGIN/role-out carrier events. Native history-slot meaning, event delivery, tick clock and movement/Rage state arbitration remain open; it does not establish a two-second timeout or an end of Rage itself.
The ordinary **GA_Shinku_Evade** supplies a separate entry route (warning-free initial export, `#/3` → `/2`, 746..761): after its montage parent it registers **WaitInputRelease(self,0.25,false)**. The [release-task parameter metadata](../../shared/action-timing.md#release-task-and-latent-delay-declarations) identifies these inputs as **AutoTriggerTime=0.25, bTestAlreadyReleased=false**. The OnRelease callback (`#/4` → `/2`, 29..574) requires **bAuto=true**, start section **FrontEvade**, a valid avatar player, **IsInCharacterState(4)=false** and absence of **Buff_FT_Shinku_CantQ**. Only that path requests **Buff_Shinku_RageMove** on the avatar and ends the Evade ability. TimeHeld is stored but not compared in this Blueprint, so the 0.25 task input must not be substituted for a second explicit elapsed-time test; the native task's automatic/release semantics and state-4 meaning remain open. This is not a grant on every ordinary dodge.
### Rage pre-action limit and Bean removal request

Initial warning-free **GA_Shinku_UltraSkill_Rage_Pre:K2_CanActivateAbility** (`#/8`) accepts the valid owning-player path only while the ASC count of **Buff_Shinku_UltraSkillPreRageLimit < 3**. Its **TriggerJumpSectionImpl** (`#/10` → `/6`, 10..455) requests that limit carrier, calls the montage parent for the requested section, rereads its count, and at **>=3** requests removal of all **Buff_Shinku_UltraRagePreBean** stacks. The carrier request is on section transitions, not in the reached activation override, which only calls the montage parent. Counts 2/3 distinguish admission; the limit reread is not proof of settled mutation before the subsequent check.

The limit carrier (`#/1`) is HasDuration **7**, AggregateByTarget, cap **4**, NeverRefresh/NeverReset, with server/standalone requirement. The separate Bean (`#/2`) is HasDuration **100**, cap **3**, DeadRemove=true, and requests **Buff_Shinku_UltraRage** on FINISH. Do not merge the two counters or infer three pre-action hits from their caps: native grant/stack conventions, whether deliberate removal delivers FINISH, clocks, refresh and already queued attack cleanup remain open.
### Damage-trigger caller joins

Read the configuration tuples using the [shared field order and scheduler limits](../../shared/action-timing.md#damage-trigger-actor-configuration-recovered-october-18).

| Caller subobject / event suffix | DamageTriggerConfigID | Configuration tuple | Selected damage effect class(es) |
| --- | --- | --- | --- |
| GA_Shinku_Skill_Rage#/10; Skill.3 | Shinku_RageGather | (0.0, 0.0, 0.0, 1.0, 1, true) | no explicit damage class |
| GA_Shinku_UltraSkill_Rage#/10; UltraSkill.1 | ShinkuUltraSkillRage | (0.0, 0.0, 0.1, 1.3, 10, true) | GE_Player_Shinku_UltraSkill_Rage_Damage |
| GA_Shinku_UltraSkill_Rage#/11; UltraSkill.2 | ShinkuUltraSkillRage1 | (0.0, 0.0, 0.0, 0.3, 1, true) | GE_Player_Shinku_UltraSkill2_Rage_Damage |
| GA_Shinku_UltraSkill_Rage_Pre#/13; UltraSkill.2 | Shinku_RageGather | (0.0, 0.0, 0.0, 1.0, 1, true) | no explicit damage class |
| GA_Shinku_UltraSkill_Rage_Pre#/14; UltraSkill.1 | ShinkuUltraSkillPreRage | (0.0, 0.0, 0.06, 0.4, 4, true) | GE_Player_Shinku_UltraSkillPre_Rage_Damage |

Rage Burst separates UltraSkillPre_Rage_Damage (period 0.06/cap 4), UltraSkill_Rage_Damage (period 0.1/cap 10), and a distinct single-count UltraSkill2_Rage_Damage follow-up. Gather entries have empty payloads and do not establish another damage packet. These are actor settings, not a proved full Rage rotation or measured hit schedule.

### Rage phase timers and removal cleanup

The repaired **Buff_Shinku_Rage#/2 → GameplayCue.Display.Shinku.Rage → GC_Shinku_Rage** join supplies the phase callers missing from the grant declarations. **OnWhileActiveEvent#/6 → graph#/1:622** caches MyTarget as player. Its **HasAuthority** branch creates two AsyncTaskSetTimer tasks; a separate **IsLocalClientRole** branch creates the attempted-Burst task. The graph explicitly assigns mode-specific inputs rather than relying on its CDO defaults:

| Task / role gate | IsHybridMode=true input | false input | Timer callback request |
| --- | ---: | ---: | --- |
| RageUltraPre / HasAuthority | 9 | 13 | UltraRagePre, then UltraRagePreBean on cached player |
| RageUltra / HasAuthority | 12 | 16 | UltraRage on cached player |
| TryRageUltra / IsLocalClientRole | 12.9 | 16.9 | If NOT player.IsInPeace, TryActivateAbilityByClass(GA_Shinku_UltraSkill_Rage) |

Each timer receives **(self,player,time,false,false,-1,true)** and is saved even after an invalid-task path. The [native callback parameter metadata](../../shared/buffs-and-callbacks.md#client-evidence-from-october-18) identifies **bLooping=false, bMaxOncePerFrame=false, InFirstDelay=-1, bInPauseTimerWhenGamePause=true**. This is an explicit game-pause request, while the native first-delay sentinel, pause domain/restoration and task clocks remain open. The callback bodies do not recheck Rage presence or the creation-time role/mode gate; the attempted-activation result is not tested. Thus these are three requested phases on native task clocks, not a guaranteed Rage rotation, a universal 13-second state or confirmed successful automatic Burst. The input difference between Ultra permission and local attempt is 0.9 in either mode; native pause/age/dispatch determine actual elapsed time.

OnRemove **#/2 → 3720** restores movement/animation state and ends valid **RageUltraPre/RageUltra** tasks, requests removal of **all UltraRagePre, then UltraRagePreBean, then UltraRage**, and ends a valid TryRageUltra task. No explicit authority gate encloses that cleanup. The previously recovered Bean FINISH→UltraRage request and UltraRage BEGIN→remove Pre/Bean remain separate; successful removal-event re-entry and ordering cannot be assumed atomic. The parent Rage carrier separately requests removal on CHANGE_ROLE_OUT and INTERACTENTRY; its native duration calculator, input arbitration and already active/queued attacks remain open.

### Charge AoE cue-removal request and hit-break animation

Removing the 0.5 s effect requests AoE damage at the player's Normal talent level. The player supplies both instigator and event target. There is no explicit role, positive damage or removal reason check. The [recipient policy](action-damage.md#recipients) caps the 1500-unit half-extent box at 30 targets in declaration order. The effect caps at one per target and cannot refresh or reset. Entry separately requests Reaction ATK Up on the server or in standalone play. The native trigger, removal delivery, recipient selection and damage or Energy settlement remain uncertain.

**WatchEvadeAtk_HitBroken#/2 → GC_Shinku_WatchEvadeAtk_HitBroken** instead rotates a MonsterCharacterBase target toward incoming EffectContext instigator and plays ArmorBrokenMontage at section Default. A native timer input 3 then tests **IsBalancedingState**: true ends the task; otherwise it plays **EndWeak** if montage section index 2 has that name, or stops the montage. OnRemove ends a valid task. This callback contains no explicit native balance/Break-resource write or GE removal. It is not evidence for a universal three-second Break duration, despite the Slomo tag/name.

### Evade-hit slow cue clock inputs

Warning-free **Buff_Shinku_EvadeAtk_slomo#/2 → GC_Shinku_EvadeAtk_Slomo** joins the target carrier to a separate timeline-driven dilation request. OnWhile **#/6 → graph#/2:235** casts MyTarget to Character and starts its timeline; Update **#/8 → 144** requests **SetCustomTimeDilation(curve output,3,false,true)**. Both serialized curve keys, at 0 and 0.083333, have value **0.66666**, while TimelineLength is **0.5**. The Finished callback **#/7 → 139** returns without restoring dilation; **OnRemoveEvent#/5 → 10** requests **1,3,false,true**. The carrier's HasDuration input is **0.066666**, distinct from either timeline coordinate. Type 3 is TimeDilationBuffEffect under the [native declarations](../../shared/action-timing.md#time-function-parameter-metadata); false/true name bReplicate/bUsedParticle. No role/authority predicate or Mint-specific timer-pause call appears in this body. Native cue delivery/removal, timeline scheduling, clock/dilation composition and restoration must establish actual slow time; do not replace all three source inputs with one assumed real-time deadline. Sources: `remaining-control-cue-carriers.txt`, `roster-cue-halo-extraction.json` and `cue-supplemental-joins.json`.

### RageMove wrapper's movement and visual cleanup

The warning-free **Buff_Shinku_RageMove#/2 → GC_Shinku_RageMove** join is separate from the Rage phase/timer cue. OnWhile **#/8 → graph#/5:81** caches MyTarget player, requests configured entry gaits **Running/Sprinting**, saves current movement/wall/vine settings, changes animation mode and overrides those movement inputs. It also changes the weapon's special unequip montage and subscribes camera-view transition presentation. OnRemove **#/6 → 4101** requests configured end gaits **Walking/Running/Sprinting**, restores the saved movement fields, clears that weapon montage and handles mesh/emitter presentation. Its **RemoveEntryStateHideMesh#/9** scans Dialogue/Sequence states and hides the rage mesh; it does not remove a gameplay state or spend a gauge despite the helper's name. These complete functions contain no explicit damage, charge, Rage grant/removal or forced ability activation. The linked carrier's Infinite policy still makes its serialized 200 magnitude/foreign Hathor duration row unsuitable as a RageMove deadline. Native movement/animation arbitration and the separately recovered release-history/end-ability carrier removal remain open; all-in-range combat does not turn traversal speeds or visual timeline lengths into damage timing. Sources: `form-wrapper-carriers.txt`, `roster-cue-halo-extraction.json` and `cue-supplemental-joins.json`.
