# Zankou — client evidence

[Combat reference](action-damage.md) · [Evidence and version limits](../../shared/evidence-applicability.md)

## Provenance

- Model and checks: [`reviews/q10-game-action-binding/zankou-action-binding-model.json`](../../../../reviews/q10-game-action-binding/zankou-action-binding-model.json).
- Owner supplements: [`zankou-dot-producer-model.json`](../../../../reviews/q10-game-action-binding/zankou-dot-producer-model.json), [owning Rust checks](../../../../crates/content/src/simulation/tests/zankou_actions.rs), [`zankou-normal-chain.json`](../../../../reviews/q10-game-action-binding/zankou-normal-chain.json).
- Frozen inputs: `data/extracted/neverness_zankou.json`, `DT_SkillDamageData` (cache-only source; [consumed Zankou damage rows](../../../../crates/data/src/native_damage/zankou.rs)), `DT_GameplayAbilityTipsData` (cache-only source; [consumed action titles](../../../../crates/data/src/ability_titles.rs)), `1036AwakenEffect` (cache-only awakening source).

## Client assets and event bindings

Full extraction across client asset data, ability blueprints, and combat tables establishes Zankou's complete native damage packet inventory, passives, and awakening modifiers:

### Serialized damage-row inventory (reachability unverified)

| Ability ID | Gameplay Effect Class | Cat | Base Ratio (Lv 1/8/9) | ChargeAdd | Hetero | Unbalance | Description / Inferred Role |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `GA_Zankou_Melee` | `GE_Player_Zankou_Melee1_Damage` | A | 0.158 / 0.271 / 0.292 | 0.529 | 0.881 | 0.159 | Normal 1 hit 1 |
| `GA_Zankou_Melee` | `GE_Player_Zankou_Melee1_1_Damage` | A | 0.274 / 0.470 / 0.507 | 0.915 | 1.524 | 0.276 | Normal 1 hit 2 |
| `GA_Zankou_Melee` | `GE_Player_Zankou_Melee2_Damage` | A | 0.352 / 0.603 / 0.652 | 1.176 | 1.958 | 0.355 | Normal 2 hit |
| `GA_Zankou_Melee` | `GE_Player_Zankou_Melee3_Damage` | A | 0.578 / 0.991 / 1.070 | 1.930 | 3.214 | 0.582 | Normal 3 main strike |
| `GA_Zankou_Melee` | `GE_Player_Zankou_Melee3_1_Damage` | A | 0.183 / 0.314 / 0.339 | 0.611 | 1.018 | 0.184 | Normal 3 sub-hit 1 |
| `GA_Zankou_Melee` | `GE_Player_Zankou_Melee3_2_Damage` | A | 0.353 / 0.605 / 0.653 | 1.178 | 1.961 | 0.355 | Normal 3 sub-hit 2 |
| `GA_Zankou_Melee` | `GE_Player_Zankou_Melee4_Damage` | A | 0.682 / 1.169 / 1.262 | 2.276 | 3.789 | 0.686 | Normal 4 main strike |
| `GA_Zankou_Melee` | `GE_Player_Zankou_Melee4_1_Damage` | A | 0.247 / 0.423 / 0.457 | 0.824 | 1.372 | 0.248 | Normal 4 flurry hit 1 |
| `GA_Zankou_Melee` | `GE_Player_Zankou_Melee4_2_Damage` | A | 0.228 / 0.391 / 0.422 | 0.760 | 1.266 | 0.229 | Normal 4 flurry hit 2 |
| `GA_Zankou_Melee` | `GE_Player_Zankou_Melee4_3_Damage` | A | 0.522 / 0.895 / 0.966 | 1.743 | 2.903 | 0.526 | Normal 4 flurry hit 3 |
| `GA_Zankou_Melee` | `GE_Player_Zankou_Melee4_4_Damage` | A | 0.103 / 0.177 / 0.191 | 0.345 | 0.575 | 0.104 | Normal 4 flurry hit 4 |
| `GA_Zankou_Melee` | `GE_Player_Zankou_Melee5_Damage` | A | 0.364 / 0.624 / 0.674 | 1.215 | 2.023 | 0.366 | Normal 5 start hit |
| `GA_Zankou_Melee` | `GE_Player_Zankou_Melee5_1_Damage` | A | 0.126 / 0.216 / 0.233 | 0.421 | 0.701 | 0.127 | Normal 5 intermediate flurry |
| `GA_Zankou_Melee` | `GE_Player_Zankou_Melee5_2_Damage` | A | 0.965 / 1.654 / 1.786 | 3.222 | 5.365 | 0.971 | Normal 5 heavy slash |
| `GA_Zankou_Melee` | `GE_Player_Zankou_Melee6_Damage` | A | 0.634 / 1.087 / 1.173 | 2.117 | 3.526 | 0.638 | Normal finisher slash |
| `GA_Zankou_PerfectEvade` | `GE_Player_Zankou_PerfectEvadeAttack_Damage` | Z | 1.750 / 2.999 / 3.239 | 2.500 | 4.200 | 2.500 | Perfect Evade counter |
| `GA_Zankou_QTE` | `GE_Player_Zankou_QTE_Damage` | H | 2.000 / 3.428 / 3.702 | 5.200 | 0.000 | 2.500 | Switch-in QTE attack |
| `GA_Zankou_Skill` | `GE_Player_Zankou_Skill1_Damage` | E | 0.263 / 0.451 / 0.487 | 0.570 | 0.945 | 0.900 | Skill variant 1 hit 1 |
| `GA_Zankou_Skill` | `GE_Player_Zankou_Skill1_1_Damage` | E | 0.700 / 1.200 / 1.296 | 1.520 | 2.520 | 2.400 | Skill variant 1 hit 2 |
| `GA_Zankou_Skill` | `GE_Player_Zankou_Skill2_Damage` | E | 0.225 / 0.386 / 0.416 | 0.570 | 0.945 | 0.120 | Skill variant 2 hit 1 |
| `GA_Zankou_Skill` | `GE_Player_Zankou_Skill2_1_Damage` | E | 0.600 / 1.028 / 1.111 | 1.520 | 2.520 | 0.320 | Skill variant 2 hit 2 |
| `GA_Zankou_Skill` | `GE_Player_Zankou_Skill3_Damage` | E | 0.198 / 0.339 / 0.366 | 1.101 | 0.833 | 0.101 | Sanguine Dash / Skill 3 rapid hit |
| `GA_Zankou_Skill` | `GE_Player_Zankou_Skill3_1_Damage` | E | 0.401 / 0.687 / 0.742 | 2.230 | 1.686 | 0.205 | Sanguine Dash / Skill 3 mid strike |
| `GA_Zankou_Skill` | `GE_Player_Zankou_Skill3_2_Damage` | E | 2.498 / 4.281 / 4.624 | 13.877 | 10.491 | 1.277 | Sanguine Dash finisher slash |
| `GA_Zankou_Skill` | `GE_Player_Zankou_Skill4_Damage` | E | 0.132 / 0.226 / 0.244 | 0.502 | 0.833 | 0.101 | Soulcross / Skill 4 early hit |
| `GA_Zankou_Skill` | `GE_Player_Zankou_Skill4_1_Damage` | E | 0.268 / 0.459 / 0.496 | 1.017 | 1.686 | 0.205 | Soulcross / Skill 4 mid hit |
| `GA_Zankou_Skill` | `GE_Player_Zankou_Skill4_2_Damage` | E | 1.665 / 2.854 / 3.082 | 6.328 | 10.491 | 1.277 | Soulcross finisher slash |
| `GA_Zankou_Skill` | `GE_Player_Zankou_SkillForce_Damage` | E | 0.000 / 0.000 / 0.000 | 0.000 | 0.000 | 999999.0 | Force stance unbalance/interrupt impulse |
| `GA_Zankou_UltraSkill` | `GE_Player_Zankou_UltraSkill1_Damage` | Q | 1.251 / 2.144 / 2.316 | 0.000 | 0.000 | 0.744 | Burst: Oblivion hit 1 |
| `GA_Zankou_UltraSkill` | `GE_Player_Zankou_UltraSkill2_Damage` | Q | 2.949 / 5.054 / 5.458 | 0.000 | 0.000 | 1.756 | Burst: Oblivion final blast |

### Passives, Awakenings, and Reactions

Source descriptions and selected IDs: `1036AwakenEffect#/rows/1036/AwakenEffectStructList`. These summaries describe configured effects; delivered trigger, recipient and clock rules require the consumers identified below.

- **Passives:**
  - `GA_Zankou_Passive1`: Binds `Buff_Zankou_Passive1_C` (`/Game/Blueprints/Abilities/Player/Ability_036_Zankou/PassiveEffect/Buff_Zankou_Passive1`).
  - `GA_Zankou_Passive2`: Binds `Buff_Zankou_Passive2_C` (`/Game/Blueprints/Abilities/Player/Ability_036_Zankou/PassiveEffect/Buff_Zankou_Passive2`).
- **Awakenings:**
  - A1 (`Effect1`): Wildfire, Flickering Shadow, Voidstep, enhanced Sanguine Dash, and enhanced Soulcross spread DoT effects upon Awakening. Grants permanent Hunt (+40% DMG) and Delusion (+50% DoT Crit DMG to whole team). Never removed on swap or form switch; removed only on death.
  - A2 (`Effect2`): Accumulates Kindling when participating in a Cycle triggering Scorch or Hexed, boosting Final DMG of next Inferno Flamenco by 150% (up to 1 stack).
  - A3 (`Effect3`): Hunt increases Interruption Resistance by +50%; Delusion regenerates 4% Max HP per second.
  - A4 (`Effect4`): Activates Bloodfeast Reverie immediately when Inferno Flamenco is ready. Shares Kindling bonus.
  - A5 (`Effect5`): Guarantees Break on first breakable target hit by enhanced Sanguine Dash (once per battle per target). Increases all allies' Break DMG by 300% while Zankou is on the team.
  - A6 (`Effect6`): Increases final hit of Oblivion by 12% per DoT stack on target, up to 240% (calculated independently per target).
  - Resonance 3 (`resonance_3`): +1 level to Wildfire, Nightmare Waltz, Sanguine Dash, Soulcross, Inferno Flamenco, and Bloodfeast Reverie; +20% DMG Ratios to Bloodfeast Reverie and Inferno Flamenco.
  - Resonance 6 (`resonance_6`): +40% ATK for 20 s after dealing damage. Defeating a target with Scorch grants a 60 s enhancement that maxes out target's Scorch stacks on hit and refreshes on further Scorch kills.
- **Attribute scaling:**
  - Scaled strictly via `AtkRateBaseArray` under Incantation element.
- **Reactions:**
  - Binds Reaction 5 (Scorch / Incantation) via `Buff_Reaction_5_new_1036_Add_C`.

### Force cleanup and per-target A6 magnitude

The initial bundle's `GA_Zankou_UltraSkillForce:ExecuteUbergraph_GA_Zankou_UltraSkillForce` (`#/2`) is entered from `K2_ActivateAbility` at statement 217: parent activation, successful avatar-player cast and authority check precede removal of `Buff_Zankou_GiveUltraForce` (382) and request of `Buff_Zankou_HideUltraForce` (429). `K2_OnEndAbility` enters at 576, calls the parent end callback, then reaches the authority-gated removal of HideUltraForce (165). The callback does not branch on its cancellation boolean before that cleanup. This establishes the requested activation/end lifecycle; native ability arbitration, delivery and in-flight packet survival remain open.

The separate warning-free **GA_Zankou_UltraSkillMagic#/3** enters `/2` at 264, calls the montage parent, and on a valid avatar-player/authority path immediately requests removal of **Buff_Zankou_GiveUltraMagic** and **Buff_Zankou_MagicDur**, both all stacks (-1), statements 165/212. Its reached OnReceiveEvent only calls the parent. This locates Magic's activation cleanup request rather than delaying both removals to Burst end or borrowing Force's Hide carrier. Native removal/grant arbitration, active MagicMelee cancellation and pending DoT survival remain open. The compact rendering is .

`Calc_ZanKouLv6DamUp:CustomCalculateBaseMagnitude` (`#/2`, statements 101..856) requires the owner's `Buff_Zankou_Level6`, obtains **HitActor** ASC, and asks for the total stacks of effects matching its configured tag container. It reads `ZankouPerStackDamUpLv6=0.12` and `ZankouDamUpMaxLv6=2.4` at coordinate zero and returns **clamp(target stack total * 0.12, 0, 2.4)** on that path. Five/twenty/twenty-one supplied stacks yield **0.6/2.4/2.4**. This is a per-target helper value, not a team stack pool or automatically a separate 1.6 multiplier. Native tag-query eligibility, read time and modifier destination remain necessary. The inspected functions have no decode warnings; source locations/lifecycle requests and algebra are no longer missing.

The actual tag literal at statement 399 is **State.Damage.Dot**. The initial `GE_Player_Zankou_Skill3_2_Damage#/2/Properties/CustomApplicationModifierInfos` binds this helper with multiplier 1 to additive **DamageUpGeneralBase**. The [frozen player Skill audit](action-damage.md#frozen-player-skill-audit-november-14-2026) identifies that packet as enhanced Soulcross's final direct hit, resolving the earlier apparent mismatch with Oblivion's final hit. This does not install A6 on every Skill or either Ultimate. Native capture/reachability and any further consumer remain open; the selected destination and tag are located.

The new inventory's first two Normal rows have been corrected against their exact `DT_SkillDamageData` identities, including ChargeAdd/HeterochromeAdd/UnbalValue. They are different packets, not two copies of an averaged ratio. Form reachability and remaining alternate rows are not established by that inventory.

### Located A5 Force impulse admission

The initial `GE_Player_Zankou_SkillForce_Damage#/2` requires `Con_Zankou_Lv5`. Its warning-free `#/2` function first requires a player SourceActor, active ZanKouLogicObj with **bIsSummonedBySkill=false**, and `Buff_Zankou_Level5`. The hybrid-server branch then explicitly returns true. Its other branch requires a valid ability-character target without `Buff_Zankou_Lv5TargetBeenUnbal` and a valid ASC; it rejects only the conjunction **IsStroyMonster() AND IsBossCharacter(target)** at the final classification check. Do not simplify this to rejecting every boss, and do not bypass the earlier owner/summon gates. Target marking/clearing, native impulse/Break settlement and callback mode remain open; the configured 999999 UnbalValue is not proof of unconditional live Break.

### Passive description coverage, reviewed October 18

Saved description source: `guide_zankou.json`, `skills[4..5]` (the saved extractor labels these passive records as Support Skill). These are description-level constraints, not recovered native callbacks.

Silent Sunset describes a three-stack Scorch limit, one Scorch grant when an ally applies a DoT to a Scorched target, replacement of prior damage/type/duration by the new effect, and recursion suppression. Crimson Reverie describes Cycle Energy set to 100 on combat entry, once per battle with a 30 s cooldown, plus 100 Cycle Intensity while on the team. A set-to-100 operation must not be modeled as adding 100, and native combat reset, stack replacement, trigger ownership and event recursion remain open.

### Crimson Reverie stat source

The initial `Buff_Zankou_Passive2#/1/Properties/Modifiers` supplies additive **MagBase**, multiplier 1, through `DT_ZankouEffectFigure:ZankouMagUpPas2=100`. This locates the stated Cycle Intensity contribution as 100 stat points, not a percent ATK or flat Cycle Energy grant. The Infinite, source-aggregated, limit-one carrier has NeverRefresh/NeverReset; it does not contain the separately described combat-entry set-to-100 Energy mutation or its 30-second/once-per-battle guard. Those operations remain with the native combat-entry consumer.

### Hunt damage bonus and repaired dynamic-armor source

The warning-free `ZankouRealDamUp:CustomCalculateBaseMagnitude` (`#/1`) validates instigator ASC, then returns **ZankouRealDamUpLv1=0.4** with `Buff_Zankou_Level1`, otherwise **ZankouRealDamUp=0.25**, at coordinate 0. `Buff_Zankou_RealDamUp#/2/Properties/CustomApplicationModifierInfos` binds it with multiplier 1 to additive **DamageUpGeneralBase**. This is a 25%/40% source selector, without adding both values. The original expansion export stopped on **DynamicSuperArmorCoefficient**; a targeted schema recovery now decodes that same raw asset through the remaining fields without an object-read warning. Prior recovered properties compare equal.

The separate warning-free `Calc_ZanKouLv3SuperArmor#/2` requires valid owner ASC, `Buff_Zankou_RealDamUp` and `Buff_Zankou_Level3`; it returns **ZankouSuperArmorLv3=0.5** on that path and explicit **1.0** otherwise. The repaired **DynamicSuperArmorCoefficient** explicitly selects this calculator as CustomCalculationClass, with bEnableDynamicSuperArmor=true. The now-visible tail declares **Infinite**, AggregateByTarget, limit **1**; serialized DurationMagnitude=120 is not a 120-second lifetime. This closes the binding and configured lifecycle fields. Native interpretation of the armor coefficient, actual Hunt activation/removal and callback clocks remain open; no game function or constructor was executed to recover these fields.

### Shadow-Skill form selectors and event forwarding

Initial warning-free **GA_Zankou_Shadow_Skill:K2_GetCustomStartSection#/4** requires a valid non-real-player AbilityCharacter, its active **ZanKouLogicObj**, a player leader and that leader's active logic. Its successful mapping reads **the shadow's bIsMagic**, but **the leader's bCanReleaseStrongSkill**:

| Shadow bIsMagic | Leader strong=false | Leader strong=true |
| --- | --- | --- |
| true | ShadowSkill1 | ShadowPowerSkill1 |
| false | ShadowSkill2 | ShadowPowerSkill2 |

The separate warning-free **MS_ZankouShadowSkill:K2_GetStartSectionName#/1**, selected by this ability's AdditionalStartSections (`#/6`), first requires the owning shadow logic's **bIsSummonedBySkill**. It then reads **the leader's bIsMagic**, mapping true to **ShadowSkill2/ShadowPowerSkill2**, false to **ShadowSkill1/ShadowPowerSkill1**, with the same leader strong flag. These are different state owners and opposite numbered mappings; they cannot be merged by assuming a shared bIsMagic. Native shadow-form initialization and precedence between custom/Additional selectors remain open. The reached CDO explicitly lists only ShadowSkill1/ShadowPowerSkill1 montage keys, so numbered section selection alone does not recover effective montage inheritance or every delivered packet.

The ability's activation (`#/3 → /2`) calls its montage parent, then requests **HideWithDuration(20,.1)** only for a valid avatar player with **IsRealPlayerCharacter=false**. Its **OnReceiveEvent#/5** similarly forwards to GA_MontageBase only for that non-real-player path. The real-player or failed-avatar branch returns without forwarding. The .1 hide input is not a damage delay, and this shadow override is not the ordinary real player's Skill dispatcher. The player Blueprint's OnCanReleaseStrongAbilityChanged merely refreshes ability extra info; no resource mutation is recovered there. Sources: `alternate-selector-bindings.txt` and `alternate-action-config.txt`. Actual shadow spawn/form admission, shared resource use, hit counts and DoT lifecycle remain native dependencies.

### Shadow Skill target fallback

Warning-free **LockRange_Zankou_ShadowSkill:GetTargets#/1**, bound by **GA_Zankou_Shadow_Skill#/6/Properties/LockTargetInfo/TargetType**, tries OwningActor as the player, gets its leader and the leader's GetAttackTarget. With those validity checks passing it returns **OutActors=[leader attack target]**, empty HitResults and TargetData. Failure of any check reaches the **native GATargetType:GetTargets** parent and forwards its outputs; it does not unconditionally return no target. This is a concrete preferred-target/fallback source route alongside the own-shadow and additional-MS packet selectors above. The native fallback's recipient rules, leader lifetime and effective damage ownership remain open. Source: ; caller references in `spawn-target-caller-refs.txt`.

### Summoned-player and invisible-Skill overrides

Warning-free **GA_Zankou_InvisibleSkill:K2_CanActivateAbility#/2** returns **NOT avatar-player.GetPlayerFightState()** on a successful cast, with empty RelevantTags; failed cast leaves its unassigned return. No external binding for this ability was found in the selected saved Properties/bytecode, so it does not establish ordinary in-combat Shadow admission. **SummonedZankou:BPOnBuildCharacterMeshFinish#/4 → /5** calls the native player's mesh-finish parent then **SetAutoCombat(false)**; BeginPlay calls player_036_zankou's parent implementation. Its four object-read warnings remain scoped. These functions supply neither a shared-resource constructor nor an autonomous attack scheduler; native Shadow initialization remains open. Source:  and `overlap-and-invisibility-callers.txt`.

### A2 conditional final-zone and source/summon predicates

Warning-free **Buff_Zankou_Lv2UltraDamUp#/1/CustomApplicationModifierInfos** binds additive **FinalDamageUp** to **ZankouFinalUltraDamUpLv2=1.5**, with required Source tag **State.Damage.UltraSkill** and condition **Con_ZanKouLv2_ApplyDamUp#/2**. That function accepts a valid GameplayEffect tagged **Ability.Player.Zankou.RealUltra**; a **MagicUltra** effect instead additionally needs valid SourceActor ASC with **individual Level 4**. Other/failure paths return an unassigned local. The carrier's own **#/2** requires **SourceActor Level 2 AND SourceHasAuthority**; the latter's complete function validates SourceActor then calls HasAuthority. Thus A2 carrier admission, Burst-tag eligibility and the extra A4 Magic-route gate are distinct predicates. The carrier is Infinite, target-cap 1; its duration magnitude 600 is not ten minutes of confirmed uptime. The A2 ReactionCnt carrier uses the same source/authority admission, but these declarations alone do not recover Kindling accumulation/consumption or either carrier's producer. Under the shared final-zone rule, isolated input 1.5 corresponds to a 2.5 multiplier, not adding 1.5 ATK coefficients or multiplying damage by 1.5.

**Con_SourceIsZankou#/2**, bound by **MagicDotDamCritUp#/3**, requires SourceActor player, active valid **ZanKouLogicObj**, and **NOT bIsSummonedBySkill**. This is the named marker/logic test, not a general character-ID or IsRealPlayerCharacter comparison. The carrier's conditional **CritDamageBase** contribution additionally requires **State.Damage.Dot**; its separate MaxHPRecoverHPExecution remains with the existing heal calculation. **Con_Zankou_Skill2Stop#/2**, bound by Skill2Stop#/2, simply returns that SourceActor logic's **bIsMagic**. Omitted DurationPolicy for Skill2Stop does not turn its 2.5 magnitude into a confirmed expiry rule.

The **LevelExtra** family also preserves different contexts: **LvExtraAtkUp** requires SourceActor player has LevelExtra; **LvExtra_Update** tests TargetActor player instead; **LvExtra** accepts IsHybridMode_Server(TargetActor), otherwise requires SourceActor player has LevelExtra. Their bound carriers are **LevelExtra_AtkUp#/2**, **LevelExtra_Update#/2** and **LevelExtra_Target#/2**. Configured ATK is additive **AtkUp 0.4 for 20**, while the target carrier's **DamageResistIncantationBase** row is **0**, not a nonzero inferred resistance shred; Update duration is 60. Target-side hybrid bypass is not a substitute for a selected resonance on every source. Native producers, refresh/recipient behavior and snapshot timing remain open. For the previously located A5 Force impulse, **Lv5TargetBeenUnbal#/1** is Infinite, target-cap 1/DeadRemove, with both ENTER_BATTLE and LEAVE_BATTLE self-removal requests; its actual mark producer remains unlocated, so the presence predicate alone does not enforce a complete once-per-battle ledger.

Sources: `zankou-shared-condition-callers.txt`, `zankou-shared-conditional-carriers.txt`, `zankou-source-authority-function.txt`, `zankou-conditional-carrier-producers.txt` and `DT_ZankouEffectFigure` named rows. All cited predicate/carrier exports are warning-free; live application is not established by a class name.

### Scorch passive and R6 refresh cue consumers

The shared supplement resolves the misleading names: **Buff_Zankou_Passive1#/1 → GameplayCue.Display.Reaction.3.1008X → GC_Reaction_ZhouAn_1033**, whose warning-free CDO **#/5** configures **In Character ID=1036**, AcceptCustomDilation=false and bDestroyAtEnd=false. This is a Zankou carrier/class join despite 1008X/1033 in those identifiers. **OnWhileActiveEvent#/4 → graph#/1:1312** casts MyTarget to player, validates its player state, caches it, then subscribes **AsyncTaskCharacterAttacked(player,player,true,true)**. The [native callback parameter metadata](../../shared/buffs-and-callbacks.md#client-evidence-from-october-18) now identifies these inputs as **bGlobal=true, bAutoEnd=true**; actual global scope and task lifetime remain native dependencies.

The damage callback **#/2 → 10** validates DamageGE and DamagedCharacter, requires the latter have **Buff_Reaction_5_new_1036**, requires DamageGE's asset tags contain **State.Damage.Dot**, and rejects **ObjectIsA(DamageGE, Buff_Reaction_5_new_1036)**. It then looks up party 1036 through the cached player state, calls **RefreshActiveGameplayEffectDuration** on the damaged actor's ASC for that Scorch class with literal argument **1** and party 1036 supplied in the three trailing actor slots, then requests **Buff_Reaction_5_new_server** on DamagedCharacter attributed to party 1036. No positive-DamageAmount, allied-instigator identity or source-filtered existing-Scorch test appears in this callback. OnRemove enters an empty branch; no explicit task EndTask/unsubscribe is present. The recovered [native parameter declarations](../../shared/action-timing.md#time-function-parameter-metadata) identify **AddStackCount=1, OptionalInstigator=null**, and **NewInstigator/NewEffectCauser/NewSourceObject=party 1036**. This is an explicit one-stack-add and attribution-replacement request; accepted stacks, snapshot replacement and native recursion suppression remain unresolved.

The server marker (`#/2`) is OnlyServer, HasDuration **Reaction_ZhouAn_BuffTime=15**, target cap 1 and grants **Ability.Player.Buff.Reaction.ZhouAn**; it has no explicit damage execution or stack-add payload. The separate Scorch carrier **Buff_Reaction_5_new_1036#/2** has **bApplyGEStackCount=true**, target cap **3**, duration input **15**, period input **0.99 × Reaction_ZhouAn_Period(1)=0.99**, no immediate periodic execution and NeverReset period. Its **ZhouAnReactionSixGEComp** has no recovered serialized body. The literal 1 is now bound to the integer AddStackCount parameter, not seconds; native cap/overflow, refresh and accepted mutation still require the implementation.

Both **GE_Player_Zankou_DotDamage / DotUltraDamage#/2** declare `GameplayCue.Display.Reaction.5.1036`, joining **GC_Reaction_5_New_1036**. **OnWhileActiveEvent#/2 → graph#/1:486** obtains incoming EffectContext **EffectCauser as player**, requires that player have **Buff_Zankou_LevelExtra_Update**, then resolves MyTarget as ability character. If the target already has Scorch1036, it requests **RefreshActiveGameplayEffectDuration** with literal **5** and four null trailing objects; otherwise it requests Scorch1036 there attributed to EffectCauser, level 1/stack 0. The parameter metadata binds this to **AddStackCount=5** with OptionalInstigator/NewInstigator/NewEffectCauser/NewSourceObject all null. Five requested stacks must remain distinct from the carrier cap 3 and actual accepted stacks; this does not prove every DoT tick reaches OnWhile. The update carrier (`#/1`) is HasDuration via its named curve, target cap 1 and requires **Con_Zankou_LvExtra_Update**; its own producer/admission and the refresh method remain separate. The parent LevelExtra FINISH requests removal of Update and AtkUp, independently of this cue's target branch.

Sources: `shared-reaction-cue-carriers.txt`, `zankou-scorch-update-carriers.txt`, `shared-cue-extraction.json` and `cue-supplemental-joins.json`. These warning-free requests narrow the open Scorch chain without replacing the separate Vile Ash coefficient owner or native Kindling/combat-entry questions.

### A2 activation and cleanup consumers

The repaired **Buff_Zankou_Level2#/1 → GameplayCue.Display.Zankou.Level 2 → GC_Zankou_Level2** join locates Kindling's consumption-side caller. OnWhile **#/7 → graph#/1:15** caches MyTarget as player and, after **HasAuthority**, binds that player's activation, ability-end and fight-state delegates, plus ASC OnRemoveAbilityDelegate. **OnActivateAbilityEvent#/3** requires PlayAbility cast with **Ability.UltraSkill**, active **ZanKouLogicObj**, and this exact class/marker expression:

```text
class == RealUltraSkillClass
OR (class == MagicUltraSkillClass AND player has Level4)
OR (class == ForceRealUltraSkillClass AND player lacks Level4)
```

After valid ASC, it reads **Lv2_ReactionCnt**; count >0 requests **Lv2UltraDamUp** on the cached player with nStackCount=count, then removes all ReactionCnt. This is ordered copy/removal, not a proved atomic reservation or native Cycle-generation route. ReactionCnt is Infinite, target cap 1 and DeadRemove; its duration magnitude 600 is not ten minutes of confirmed uptime. The already recovered 1.5 FinalDamageUp and packet-tag predicates remain separate from this ability-class gate.

**OnAbilityEndEvent#/2** removes all Lv2UltraDamUp only for an UltraSkill whose exact class equals **ForceRealUltraSkillClass OR RealUltraSkillClass**. It does not include the MagicUltraSkillClass arm of the activation expression or branch on cancellation in its reached body. **OnRemoveAbilityCallback#/5** instead resolves the ability from its spec and removes the bonus only for exact **ForceRealUltraSkillClass**, after the UltraSkill/logic checks. **OnFightStateChanged_Event#/4** ignores its bInFight value and removes both ReactionCnt and damage bonus on either delivered transition. OnRemove unbinds all four delegates on the authority path, removes both carriers and clears the player. Native class configuration, event order, effect settlement and the apparent Magic cleanup asymmetry remain explicit; no universal “consume on any Burst and expire on any Burst end” rule follows.

### A5 target marker and R6 damage/slay producers

**Buff_Zankou_Level5#/1 → GC_Zankou_Level5** installs AsyncTaskCharacterAttacked(self,player,false,true) after MyTarget's player cast and **IsAuthorityOrAutonomousHybridMode**. The callback requires valid DamageGE with exact class **GE_Player_Zankou_SkillForce_Damage**, InstigatorCharacter cast to player and an active ZanKouLogicObj on that instigator. If DamagedCharacter lacks **Lv5TargetBeenUnbal**, it requests that marker there attributed to the callback instigator; otherwise it only prints a recache diagnostic. No positive-DamageAmount or confirmed native Break-result check appears. OnRemove clears its player and ends a valid task. The marker (`#/1`) is Infinite, target cap 1, DeadRemove, and requests self-removal on **both ENTER_BATTLE and LEAVE_BATTLE**. Together with the previously recovered SkillForce admission predicate this locates target marking/reset requests, while successful Break, hybrid bypass, native battle-event delivery and multiple-source scope remain open.

**Buff_Zankou_LevelExtra#/1 → GC_Zankou_LevelExtra** installs damage and slay-to-actor tasks after the same player/mode gate. Native parameter declarations identify both this damage subscription and A5's as **bGlobal=false, bAutoEnd=true**; the slay factory has only WorldContextObject/InPlayer inputs, so its kill attribution cannot be inferred from an absent global boolean. The damage callback adds each valid DamagedCharacter to **Damaged CharacterSet**, creates **K2_SetTimerForNextTickDelegate(NextTickApplyTargetBuff)** only when its saved handle is invalid, and does not explicitly test DamageGE, damage amount or instigator identity. The next-tick callback iterates a local counter up to the set length without reading/applying to individual target objects; if the set is nonempty it makes **one LevelExtra_AtkUp request on the cached player**, then clears the set and timer handle. This is one request for the collected nonempty batch, not one ATK stack per target. Native task routing, re-entry and accepted stat-effect refresh remain separate from that coalescing graph.

The slay callback validates DeathCharacter and the cached player, then accepts **either Buff_Reaction_5_new_1036 OR ordinary Buff_Reaction_5_new on the dead character's ASC**, without a source filter. It requests **LevelExtra_Update on the cached player**. That carrier's constant duration input is **60**, target cap 1; **Con_Zankou_LvExtra_Update#/2** separately requires TargetActor be player and have **LevelExtra**, with no reached explicit false assignment on failed paths. This closes the missing request route to the [R6 Scorch refresh cue](#scorch-passive-and-r6-refresh-cue-consumers), while native kill attribution, application/refresh and refresh-method settlement remain open; the refresh argument names are now recovered above. OnRemove ends valid damage/slay tasks, clears the set/timer and cached player. The parent LevelExtra FINISH independently removes Update/AtkUp; these are distinct cleanup routes.

Sources: `zankou-awakening-cue-carriers.txt`, `zankou-extra-update-condition.txt`, `zankou-reaction-count-refs.txt`, `roster-cue-halo-extraction.json` and `cue-supplemental-joins.json`; all cited functions/carriers are warning-free. The selected owner-folder reference scan finds no additional serialized ReactionCnt producer, so native Cycle-generation remains open rather than inferred from consumption.

### Invisibility state-change removal request

The repaired **Buff_Zankou_Invisible#/2 → GC_Zankou_InvisibleSkill** join supplies a nonstandard native call missed by the broad gameplay-call name filter: **ZanKouLogicObj.ServerRemoveInvisibleGE**. OnWhile skips its own body on **IsHybridMode_Server**, rejects an already valid cached player, otherwise caches MyTarget player and applies mesh/material presentation; only **IsLocalClientRole** installs the character-state task. Entered-state callbacks call **ConditionallyRemoveInvisibleGE#/1**; broken-state callbacks have an empty reached branch.

That helper starts CanRemove=false and accepts state bytes **39/14/24/21**. State 17 instead sets it true but can clear it when the valid controller/context/dialogue-target chain resolves a target class derived from the configured **ShoopGoodBaseClass**. The execution-flow continuation then requires CanRemove and active ZanKouLogicObj before ServerRemoveInvisibleGE; it does not directly apply damage, consume Kindling or enforce a native invisibility duration. OnRemove restores presentation, ends a valid state task and clears the cache; world/dialogue presentation is not a combat recovery profile. Native state labels, server RPC admission, effect removal and current action arbitration remain separate. Sources: `roster-cue-halo-extraction.json` and `cue-supplemental-joins.json`; the cue and carrier are warning-free.

### ChangeState wrapper separated from form/resource grants

Warning-free **Buff_Zankou_ChangeState#/1 → GC_Zankou_ChangeState** is an Infinite presentation marker; the scalar 120 is not a 120-second form expiry. OnWhile **#/4 → graph#/1:3110** selects fashion material maps, reads native logic **InvisibleSkillValue** into material opacity and calls **UpdateEmissiveColor(ChangeState,configured color)**. OnRemove **#/3 → 3645** restores the selected materials, requests an appearance emitter, resets its ChangeState color entry and reapplies the native combined emissive color to the mesh/outline. The color/opacity reads and writes do not locate Kindling generation, a Force/Magic ability grant or a second damage packet. The reached wrapper has no explicit such operation; native logic and the already recovered form/grant consumers remain required. Sources: `form-wrapper-carriers.txt`, `roster-cue-halo-extraction.json` and `cue-supplemental-joins.json`; all cited reads are warning-free.
