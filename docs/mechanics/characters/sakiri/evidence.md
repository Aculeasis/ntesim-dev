# Sakiri — client evidence

[Combat reference](action-damage.md) · [Evidence and version limits](../../shared/evidence-applicability.md)

## Provenance

- Model and checks: [`reviews/q10-game-action-binding/sakiri-action-binding-model.json`](../../../../reviews/q10-game-action-binding/sakiri-action-binding-model.json).
- Owner supplements: [owning Rust checks](../../../../crates/content/src/simulation/tests/sakiri_actions.rs), [`sakiri-normal-chain.json`](../../../../reviews/q10-game-action-binding/sakiri-normal-chain.json), [`sakiri-skill-burst-packets.json`](../../../../reviews/q10-game-action-binding/sakiri-skill-burst-packets.json).
- Ordinary-hit energy scenario: [`sakiri-continuing-energy.json`](../../../../reviews/q10-energy-ledger/sakiri-continuing-energy.json).
- Frozen inputs: `data/extracted/guide_sakiri.json`, `data/extracted/neverness_sagiri.json`, [consumed native damage rows](../../../../crates/data/src/native_damage/sagiri.rs) (original `DT_SkillDamageData` evidence is cache-only), [`sakiri/parameters.rs`](../../../../crates/content/src/characters/sakiri/parameters.rs) (consumed typed parameters; original `DT_SagiriEffectFigure` evidence is cache-only), `1003AwakenEffect` (cache-only awakening source).

## Client assets and event bindings

Source notation below names an asset stem and JSON export ordinal (`#/N/Properties` or a named Function's `ScriptBytecode`). Installed source reports PC_140 / logic 566459. Description references: [Reference guide](https://neverness.app) and [Neverness](https://neverness.app/characters/sakiri). Specific current-page comparisons are identified in the findings below.

### Alternate actions and packet inputs

The existing `DT_SkillDamageData` rows establish native coefficients at talent levels 1 / 8 / 9, categories, and resource channels for Sakiri (`GA_Sagiri_*`):

| Action / damage row (`GE_Player_Sagiri_` prefix) | Native category | Coefficient at levels 1 / 8 / 9 | ChargeAdd / HeterochromeAdd / UnbalValue |
| --- | --- | --- | --- |
| Normal chain `Melee1_Damage` .. `Melee8_Damage` | A | 0.016–1.062 / 0.027–1.820 / 0.030–1.966 | 0.081–5.311 / 0.135–8.842 / 0.016–1.057 per hit |
| Plunge `AirAttack1_Damage` | X | 0.500 / 0.857 / 0.925 | 2.500 / 4.200 / 0.500 |
| Critical Riposte `PerfectEvadeAttack_Damage` | Z | 2.140 / 3.668 / 3.961 | 5.400 / 8.900 / 2.500 |
| Support `QTE1_Damage` | H | 2.000 / 3.428 / 3.702 | 10.900 / 0.000 / 2.500 |
| Skill `Skill1_Damage` | E | 1.678 / 2.876 / 3.106 | 3.902 / 6.546 / 0.797 |
| Skill `Skill2_Damage` | E | 2.322 / 3.979 / 4.298 | 5.398 / 9.054 / 1.103 |
| Skill variants `Skill3` .. `Skill5_Damage` | E | 0.903–1.909 / 1.548–3.272 / 1.671–3.533 | 3.161–6.681 / 5.283–11.166 / 0.632–1.336 per hit |
| Burst `UltraSkill1_Damage` | Q | 1.200 / 2.057 / 2.221 | 0.000 / 0.000 / 0.333 |
| Burst `UltraSkill2_Damage` | Q | 3.000 / 5.141 / 5.553 | 0.000 / 0.000 / 0.833 |
| Burst airborne bonus `UltraSkill_Damage_LV2` | Q | 0.030 / 0.030 / 0.030 | 0.000 / 0.000 / 0.000 |

Critical Riposte uses GAName `GA_Sagiri_ExtremEvadeAtk`, Support QTE uses `GA_Sagiri_QTE`. All damage rows deal INCANTATION damage. Normal delivers 10 hits across 5 inputs. Skill delivers 2 hits (`Skill1` + `Skill2`). Burst delivers 5x `UltraSkill1` + 1x `UltraSkill2`.

### Passives and reaction enhancements

- **Passive 1 (Breakthrough 2):** `GA_Sagiri_Passive_1` binds `Buff_Sagiri003_Passive2`. `DT_ReactionExtendDataTable` row 1003 binds `ReactionAbilityID=GA_Sagiri_Passive_1` with `Buff_Reaction_ZhouAn8_1003` (Reaction 5 extension).
- **Passive 2 (Breakthrough 4):** `GA_Sagiri_Passive_2` binds `Buff_Sagiri003_Passive1`.

### Awakenings

Source descriptions and selected IDs: `1003AwakenEffect#/rows/1003/AwakenEffectStructList`. These summaries describe configured effects; delivered trigger, recipient and clock rules require the consumers identified below.

- **A1:** Extends the immovable effect inflicted by Feast of Gluttony to 6 s.
- **A2:** Deals extra damage with Feast of Gluttony to airborne enemies, scaling with target's mass up to 600% ATK (`UltraSkill_Damage_LV2`).
- **A3:** Increases Devour Whole and Feast of Gluttony damage by +6% for each enemy defeated by the team over next 15 s (up to +60%).
- **A4:** Increases team ATK (excluding Sakiri) by +30% of Sakiri's Base ATK for 20 s after casting Feast of Gluttony.
- **A5:** Fully restores Feast of Gluttony's Ultimate Energy and resets its cooldown immediately when Devour Whole makes target airborne.
- **A6:** Allows Kiroumaru to devour and digest up to 3 enemies at a time in Eating Mode, with digestion time calculated independently.
- **Resonance 3:** Increases skill level of Kiroumaru Headbutt (Normal), Devour Whole (Skill), and Feast of Gluttony (Burst) by +1.
- **Resonance 6:** For each negative effect on target, Sakiri deals +3% increased damage to target, up to +12%.

### A2 traction-mass expression

In the initial bundle, `Cau_Sagiri_Lv2DamUp:CustomCalculateBaseMagnitude` (`#/2`, statements 130..825) initializes TargetMass/MassMult/MaxDamUp, reads `Sagiri_lv2_Max`, and on its valid monster branch obtains **HitActor ASC GetTractionMass**, with `Sagiri_lv2_FloatValue` as multiplier. Its returned successful magnitude is `clamp(TargetMass * MassMult, 0, MaxDamUp)`. The saved coordinate-zero rows are **1** for multiplier and **199** for cap. Native traction-mass units and the application modifier/executor are needed before calling this a percentage or final damage multiplier. A named floating-target requirement alone cannot replace that stat read with a boolean bonus.

The CDO's `Target Type Class=LockRange_Mint_Lv6` is not consumed by this inspected function; do not import Mint's target-count behavior. The helper has no decode warnings. Independent expression checks give 0/50/199 for supplied traction masses 0/50/250 with those configured inputs.

`Buff_Sagiri003_Level2#/1/Properties/CustomApplicationModifierInfos` locates the destination: additive **DamageUpGeneralAdd** with source tag **Ability.Player.Sagiri.UltraSkillExtra**, gated by `Con_Sagiri_Lv2_TargetFloating`. That warning-free requirement (`#/2`) explicitly returns true on `IsHybridMode_Server(TargetActor)`; on its other branch it casts TargetActor to a monster and returns `SkillEffectComponent.IsInFloatingEffect(0)`. The constructed Female/UltraSkill/State.Damage tag array is not used for that result. Do not erase this mode-dependent admission or conflate DamageUpGeneralAdd with DamageUpGeneralBase. The 0.03 extra row and capped helper 199 would yield 6.0 if the native executor uses `0.03*(1+199)`, matching the described 600% cap, but that composition remains a hypothesis until DamageExecutionCalculation is recovered. Target physics, native stat capture and eating costs remain open.

### Passive description coverage, reviewed October 18

Saved description source: `guide_sakiri.json`, `skills[4..5]` (the saved extractor labels these passive records as Support Skill). These are description-level constraints, not recovered native callbacks.

Can I Eat This describes Scorch increasing DoT taken by 25% per distinct DoT type, capped at 100%. Impish Trick describes target DEF -10% for 20 s after Sakiri inflicts Airborne or Suppress. Distinct type counting is not raw stack counting; native status admission, scope and DEF-shred refresh still require their consumers. This is separate from the A2 traction-mass calculation.

### Scorch enhancement counts effect handles

Initial `Cau_AnHunZhou8_1003:CustomCalculateBaseMagnitude` (`#/2`, warning-free) obtains **HitActor ASC** and counts the returned handles from two **GetActiveEffectsWithAllTags** calls: one container holds both **State.Damage.Dot.Blood and State.Damage.Dot.Spray**, the other holds **State.Damage.Dot**. On a positive summed count its successful expression is **clamp(0.25*(dot_handles + blood_and_spray_handles),0,1)**, using `Reaction_ZhouAn8_DotDamageUP_1003` and `...LimitDotDamageUP_1003` at coordinate 0. It neither sums per-effect stack counts nor explicitly deduplicates the two arrays. Supplied lengths 2 and 1 yield **0.75**, not 0.50 from omitting the second query. The public description's "distinct DoT types" cannot silently replace this located handle-count expression; native tag matching and what effects carry both special tags remain open.

`Buff_Reaction_ZhouAn8_1003#/2/Properties/CustomApplicationModifierInfos` binds it, multiplier 1, to additive **FinalDamageUp**, with **State.Damage.Dot** in both SourceTags and TargetTags requirements. The carrier is HasDuration, scalar 60, AggregateByTarget, limit 1, and requests its own removal on **LEAVE_BATTLE**. This locates zone, filters and a cleanup request, not a universal bonus to every owner's DoT, delivered reaction admission, refresh or actual clocks.

### A5 floating-effect callback and Burst carriers

Initial warning-free **GA_Sagiri_Skill#/5** enters `/4` at 475, calls the montage parent, and with valid avatar player, **IsAuthorityOrAutonomousHybridMode** and **Buff_Sagiri003_Level5** registers **WaitApplySkillEffect(self,2,true)**. Native enum verification identifies **2=floating**. Its OnApplyTo callback (`#/6` → `/4`, 256..302 → 10..251) stores TargetCharacter/SkillEffectType but does not test them again; it requests **Buff_Sagiri003_Level5_1 on the avatar**, after the valid-player cast. This locates an airborne-effect callback rather than an unconditional primary-damage or activation-time refund. Native task filtering, the true argument's behavior, control immunity and repeated target callbacks remain open.

That carrier's `/2` selects **ChargeExecution**, Source/snapshot additive **PParameter3=1**, and declares removal of effects whose owning tags match **CoolDown.Player.UltraSkill.Sagiri**; `/3` requires Con_IsServerOrStandalone and Con_Sagiri_Level5. These are concrete energy-mode and cooldown-removal inputs, not evidence for a one-point energy grant, settled full refill or a real cooldown origin. Preserve the described full-refill requirement and the native execution boundary separately from the existing primary-hit hypothesis.

Initial **GA_Sagiri_UltraSkill#/3** → `/2` calls the montage parent, then requests **Buff_Sagiri003_QDamUp** under **(IsHybridMode AND IsOnlyClient) OR (NOT IsHybridMode AND IsServerOrStandalone)**. The same mode expression gates a separate **Buff_Sagiri003_Level4_1** request when the avatar has Buff_Sagiri003_Level4. Both warning-free magnitude helpers, **Cau_Sagiri_QDamUp** and **Cau_Sagiri_Level4** (`#/2`), return explicit zero for **OwnerActor==HitActor**; on successful other-actor paths they return **owner GetAtkBase * 0.3**. Their separate carriers bind additive **AtkAdd** with configured duration **20**. Base ATK 1000 and final ATK 1500 therefore supply **300** from either helper, not 450 or a recipient-base percentage. These are two distinct conditional requests; native global propagation, coexistence, capture and mode selection are not recovered by simply adding both magnitudes.
### Impish Trick control-to-DEF source chain

The selected keys already map **GA_Sagiri_Passive_2 to Buff_Sagiri003_Passive1**, while the first public passive uses the internally Passive2-named carrier. Follow these bindings rather than matching public order to native suffixes. Initial warning-free **Buff_Sagiri003_Pas1_1#/1** supplies additive **DefUp** through **Sagiri_Pas1_DefUpAdd=-0.1**, duration **Sagiri_Pas1_DefUpAddDur=20**, AggregateByTarget, limit one; `/2` requires **Con_Sagiri_Pas1**. This is a negative contribution to the target's base-DEF percentage zone, not a separate 0.9 final-DEF multiplier. With base DEF 1000 and other DefUp=0.5 it changes 1500 to **1400**, not 1350. Refresh/expiry/capture remain native policies.

The warning-free condition (`#/2`) requires SourceActor ASC and **Buff_Sagiri003_Passive1** for its positive paths. **IsHybridMode_Server(TargetActor)** returns true directly after that source gate. The other positive path requires a valid target ability character and **GetActiveEffectList() containing either 2=floating or 10=suppress**, using the verified enum. Its copied Female/UltraSkill/State.Damage tag array is unused by the returned check. Thus an unrelated tag literal must not restrict this passive to Zero's Burst, nor should the local active-effect test be invented on the hybrid-server branch.

The located callers are **SagiriSkill1Float#/1** and **SagiriSuppressUltraSkill#/2**, both **GEsToApplyOnPlay** arrays naming the DEF child alongside a separate control-effect marker. Their GEsToRemoveOnEnd arrays name only those control markers, not the DEF child; these declarations do not request removal of the 20-duration debuff merely when control ends. **GE_Player_Sagiri_Skill4_Float#/2** and **GE_Player_Sagiri_UltraSkill_suppress#/2/SkillEffectParam** select those control objects at **SKILL_EVENT_AFTER_HIT** (verified native ordinal **8**, distinct from AFTER_DAMAGE=5). This closes source stat, magnitude, marker predicate and the selected control-to-debuff path. Actual control admission/immunity, application order, hybrid routing, deduplication and expiry remain open. Cache source projections:  and `sakiri-control-chain.txt`.

The suppress object's warning-free **K2_GetCustomDuration#/1** selects **DurationLevel1** with instigator Buff_Sagiri003_Level1, otherwise HitSuppressParams.Duration, including the failed-instigator-cast fallback. These bind **Sagiri_lv1_Suppress=6** and **Sagiri_Suppress=3**, respectively. The A1 duration selector is now located; actual control clocks and recipient immunity are separate. The targeted player-prefix repair also recovers selected ability declarations but remains partial at inherited parent/movement fields; this passive chain was recovered from saved warning-free effects/functions without relying on that invalid tail.

### R6 negative-effect count and modifier

Initial warning-free **Buff_Sagiri003_LevelExtra#/1** binds additive **DamageUpGeneralBase**, multiplier 1, to **Cau_Sagiri_LevelExtra** under **Con_Sagiri_LevelExtra**. The helper (`#/2`) queries **HitActor ASC GetActiveEffectsWithAllTags(State.Debuff)** and returns **min(Sagiri_lvExtra_DamupMax, array length × Sagiri_lvExtra_Damup)** after successful coordinate-5 curve lookups. The constant figure rows are **0.12** and **0.03**, so supplied handle counts 0/1/4/6 give **0/0.03/0.12/0.12**. This is the returned active-effect array's length; it does not explicitly deduplicate debuff types or sum each effect's stacks. The condition (`#/2`) validates SourceActor as player and requires **GetMainCharacterID=1003**, without a second selected-resonance test in that function. Native resonance admission, which effects carry State.Debuff and when the conditional magnitude updates remain open. Source: saved initial assets named above and .

### Suppress marker's own admission predicate

Initial warning-free **Con_Sagiri_Effect:CanApplyGameplayEffectContent#/2** casts **TargetActor** to ability character and tests **SkillEffectComponent.GetActiveEffectList contains 10=suppress**, using the verified enum. Its constructed Female/UltraSkill/State.Damage array is unused. It is bound by **GE_Sagiri_UltraSkillSuppress_Effect#/2/Properties/ApplicationRequirements**, a control marker with HasDuration input **Sagiri_lv1_Suppress=6**, target-cap 1 and State.AniState.Suppress tags. This is separate from Con_Sagiri_Pas1's passive-marker/hybrid routing above: the marker has its own active-control predicate. It does not prove that every control attempt succeeds or that the ordinary suppression lasts six real seconds; the actual suppress object's A1 duration selector and native control-before-marker ordering remain separate. Sources: `remaining-condition-callers.txt` and `remaining-condition-effects.txt`.

### Skill floating field overlap callbacks

Initial **GA_Sagiri_Skill#/8/SpawnActorsInfo/SpawnArray/0** requests **Actor_SagiriSkill_Floating**. Its BeginPlay (`#/7 → ExecuteUbergraph#/5`, 993..1007 → 15..263) calls Actor's parent, separately loads local-client visual assets, waits configured **0.2** and requests **PhysicsFloatingEffect.SetCollisionEnabled(1)**. The overlap event (`#/3 → /5`, 1037..1435) requires owner and OtherActor ability-character casts and **owner.CanAttackTarget(other,null)**, then calls **other.K2_ActivateGameEffectsWithClassByActor(self,owner,GE_Player_Sagiri_Skill4_Float,BufferData(...),null)**. This locates a source/target-aware application request feeding the already recovered Float→passive DEF-debuff chain.

EndOverlap (`#/4 → /5`, 1436..1565) only requires OtherActor's ability-character cast before requesting **OtherActor.SkillEffectComponent.BreakFloatingEffect()**; it does not repeat CanAttackTarget or an explicit source-class filter. EndPlay calls the Actor parent and stops local visual/audio effects, with no explicit all-target control-removal loop. Do not infer immunity success, per-source clearing, repeated damage on every overlap, a real 0.2-second delay or automatic DEF-child removal. The actor has two object-read warnings, while its function streams are complete; invalid inherited defaults are not used. Source: `overlap-and-invisibility-callers.txt`.

### A3 slay-listener routing

The repaired join is **Buff_Sagiri003_Level3#/2 → GameplayCue.Display.Sagiri.Lv3 → GC_Sagiri_Passive2**, despite the cue's Passive2 name. **OnWhileActiveEvent#/5 → graph#/1:31** caches MyTarget as player, refreshes its player-state binding and enables Tick. RefreshPlayerState compares that player's current player state to CachePlayerState, removes **OnSlay_Event** from the old valid state and binds it to the new valid state. Tick repeats that comparison; CDO **#/8** declares TickInterval 1, not a one-second buff producer.

**OnSlay_Event#/4 → 203** ignores its DeadCharacterName argument. It requires a valid cached player and **IsServerOrStandalone**, then requests **Buff_Sagiri003_Level3_1 on that player**, cue actor SourceObject, level 1/stack 0. No explicit killer-character, enemy-type, controlled-character or digestion check appears in this callback; the native player-state OnSlay event determines which kills reach it. The requested carrier (`#/1`) adds **DamageUpGeneralBase=0.06** only for source tag **Ability.Player.Sagiri.Skill**, with duration **Sagiri_Lv3_DamUpDur=15**, target cap 10 and server/standalone admission. A supplied settled count 2 would provide 0.12 in that additive zone if native per-stack evaluation applies; the graph does not prove two requests settle as two stacks or how expiry refreshes.

OnRemove **#/3 → 155** calls OnPlayerStateChange(null), disables Tick and clears player/state, explicitly removing the old slay delegate. This locates an A3 event/recipient/cleanup route, not a digestion-clock rule or complete kill attribution. Sources: `sakiri-shinku-cue-carriers.txt`, `roster-cue-halo-extraction.json`, `cue-supplemental-joins.json` and **DT_SagiriEffectFigure**. All cited reads are warning-free.

### Suppress marker cue removal body

The warning-free **GE_Sagiri_UltraSkillSuppress_Effect#/3 → GC_Sagiri_UltraSkillSuppress** join reaches a presentation-only Blueprint body: OnWhile **#/3 → graph#/1:310** returns, while OnRemove **#/2 → 10** casts MyTarget to ability character and spawns the configured Niagara at its rootSocket transform. It does not write the control ledger, remove the separately admitted DEF child, change native suppress duration or apply another Burst packet. The actual SkillEffect Suppress object's 3/6 duration selector and the marker's own active-suppress requirement remain the combat consumers; the displayed effect ending is not independent control-expiry evidence. Sources: `form-wrapper-carriers.txt`, `roster-cue-halo-extraction.json` and `cue-supplemental-joins.json`.

## Burst ATK grant source

The warning-free `GA_Sagiri_UltraSkill.ExecuteUbergraph_GA_Sagiri_UltraSkill` object2 contains two independent execution-flow branches. Offset125 checks `Buff_Sagiri003_Level4`;446 requests `Buff_Sagiri003_Level4_1` only on that branch. The separate flow at 589 reaches 826 and requests `Buff_Sagiri003_QDamUp` without an awakening predicate. Both run from K2_ActivateAbility after the parent. Their server/hybrid gates concern native authority, not a second combat prerequisite. No delivered-hit or damage gate appears.

`Cau_Sagiri_QDamUp` and `Cau_Sagiri_Level4`, each object2, return0 at 52 for OwnerActor==HitActor; otherwise they read their respective curve at 152, source `GetAtkBase` at 288, and multiply at 396. Current `DT_SagiriEffectFigure` rows `Sagiri_QDamUp_AtkAdd`/`Sagiri_lv4_AtkAdd` are both .30; both `AtkAddDur` rows are 20. The distinct carriers have HasDuration, AggregateByTarget and cap 1. The ordinary carrier binds additive AtkAdd, not AtkUp or recipient ATK.

**Demonstrated defect:** the previous adapter gated the ordinary QDamUp grant on A4 and never produced the separate Level 4 carrier. Correct behavior is ordinary 30% plus an additional 30% with exactly A4. Source base 1000 gives+300 without A4 and+600 with A4, an isolated+300 difference. Neither grants Sakiri herself ATK. Captured source base includes weapon base through shared build projection; console additions, live ATK-percent buffs and recipient base do not alter this basis.

The current `sakiri.burst_atk_v1` managed model applies each cap 1 snapshot at admitted Burst activation for 20 paused-world seconds to other living teammates, on or off field. Refresh replaces each source's carrier; failed admission emits neither. Existing snapshot lifetime survives source defeat, whereas dead recipients contribute nothing and receive no new grant. This is the selected party/lifetime interpretation of the global component, not a claim to reproduce multiplayer authority/routing. `.mods.team_atk` observes the ordinary carrier's actual deadline; A4 shares that deadline and is separately identifiable in native buff/trace receipts.
