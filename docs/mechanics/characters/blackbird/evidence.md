# Blackbird — client evidence

[Combat reference](action-damage.md) · [Evidence and version limits](../../shared/evidence-applicability.md)

## Malice, marks and form cooldowns

`Player_042_BlackBird.CustomLogicObjList` references `BlackbirdLogicObj_0`. Its `BuffPotentialDeltaMap` links the ordinary Skill marker `Buff_BlackBird_Skill_Add` to the 40 Malice curve `Buff_BlackBird_AddEnergy`. The finisher's `_Damage_checkLV1` and main damage entries both point to the −60 curve `Buff_BlackBird042_Evolve_UltraSkill_Cut_Level1` with multipliers 1 and 0 respectively. This supports a single conditional spend. The order of the resource write and the extra coefficient read remains inferred.

The same object binds `SkillTargetAddBuff`, `SkillTargetDamageBuff` and `RealSkillTargetDamageBuff` to the mark, bird carrier and SkillAssist damage GE. Its `SkillTargetDamageBuffInterval` reads the 2 s mark-period curve. `BackgroundPausedBuffs` lists both the transformation and finisher permission carriers. `ForceExitBuffs` lists the ordinary team ATK carrier and finisher permission. The native conditions for forced exit remain unknown.

`GA_BlackBird_Evolve_Skill.CooldownDuration` uses `CoolDwonCurveTable.GA_Female_051_Skill` at 0.0625 × 16 s = 1 s. The finishing Burst's `CooldownDuration` and `Buff_BlackBird042_Evolve_UltraSkill2_CD.DurationMagnitude` both specify 0.25 × 20 s = 5 s under the distinct `CoolDown.Player.UltraSkill.BlackBirdEvolve` tag. The base cost table also lists 100 Energy for both Burst IDs.

Repeated in-game checks confirm that Flammae in Unum costs no Ultimate Energy. In a separate cooldown check, Blackbird used Requies Animarum (U1), recovered full Energy off field, then used U2 → U1 → U2 back to back once U1 was ready. The first finisher preserved enough Energy for U1 and the second finisher was available immediately after re-entry. The [admission rule](action-damage.md#resources-and-admission) therefore applies no separate cost or cooldown to U2. The 20 s U1 cooldown still applies to U1.

## Packet values and resource costs

The 12 Malice extras use dynamic coefficients over native zero base arrays. The separate `_Damage_checkLV1` row has empty coefficient arrays and zero Charge, Cycle and Break. The cooldown table confirms 16 s for ordinary Skill and 20 s for transformation Burst. The team Charge table gives each eligible ally 0.6 of the raw packet amount before recipient efficiency. The `blackbird_base` row confirms 1280 HP, 84 ATK, 73 DEF, 100 Charge capacity, and base Charge and Break efficiencies of 1.

| Action | Raw Ultimate Charge | Raw Esper Cycle from hits | Raw Break per surviving target |
| --- | ---: | ---: | ---: |
| Ordinary Normal chain (17 packets) | 19.564 | 27.097 | 3.298 |
| Evolved Normal chain (20 primary packets) | 21.603 | 29.996 | 3.603 |
| Ordinary Skill (4 packets) | 7.56 | 10.4 | 1.3 |
| Evolved Skill (4 primary packets) | 5.04 | 7 | 0.8 |
| Ordinary / evolved Support | 7.56 / 6 | 0 | 2.5 |
| Coordinated bird | 2 | 3.34 | 0.4 |
| Transformation Burst / finisher | 0 | 0 | 2.502 / 2.499 |

The ordinary Skill also fills Esper Cycle on admission in the simulator, independently of the target and the four per-hit grants. The captured `Female051_SkillEnergy` curve supplies 100 to the gauge helper. Native callback timing and final gauge settlement remain inferred.

The saved owner assets confirm both breakthrough passives, six individually selected awakenings, and the separate R3/R6 records in `1042AwakenEffect`. The R6 carrier is infinite and declares `CheckSourceDeath=false`. Its +30 percentage points of team Crit DMG therefore remain after Blackbird is defeated. The finisher's effect map places the A1 Malice extra and eligibility check on `UltraSkill.1` only. In the positive-HP dummy model, a first packet with no applied HP loss leaves Malice available and the six subsequent `UltraSkill.2` packets deal only their main damage.

## Provenance

- Model and checks: [`reviews/q10-game-action-binding/blackbird-action-binding-model.json`](../../../../reviews/q10-game-action-binding/blackbird-action-binding-model.json).
- Owner supplements: [owning Rust checks](../../../../crates/content/src/simulation/tests/blackbird_actions.rs), [`blackbird-normal-chain.json`](../../../../reviews/q10-game-action-binding/blackbird-normal-chain.json), [`blackbird-skill-burst-packets.json`](../../../../reviews/q10-game-action-binding/blackbird-skill-burst-packets.json).
- Frozen inputs: `data/extracted/guide_blackbird.json`, `data/extracted/neverness_blackbird.json`, [consumed typed damage rows](../../../../crates/data/src/native_damage/blackbird.rs) (original `DT_SkillDamageData` export is cache-only), `1042AwakenEffect` (cache-only awakening source), [`blackbird/parameters.rs`](../../../../crates/content/src/characters/blackbird/parameters.rs) (consumed typed parameters; original `DT_BlackBirdEffectFigure` evidence is cache-only).

## Client assets and event bindings

See [Reference guide](https://neverness.app) and [Neverness](https://neverness.app/characters/blackbird).

### Alternate actions and packet inputs

The existing `DT_SkillDamageData` rows establish native coefficients at talent levels 1 / 8 / 9, categories, and resource channels for Blackbird (`GA_BlackBird_*`):

| Action / damage row (`GE_Player_BlackBird_` prefix) | Native category | Coefficient at levels 1 / 8 / 9 | ChargeAdd / HeterochromeAdd / UnbalValue |
| --- | --- | --- | --- |
| Normal chain `Melee1_Damage` .. `Melee5_Damage` | A | 0.237–0.487 / 0.406–0.835 / 0.439–0.901 | 19.564 total / 27.097 total / 3.298 total |
| Plunge `AirAttack_Damage` | X | 0.476 / 0.816 / 0.881 | 1.680 / 2.300 / 0.300 |
| Hold branch `Branch1_Damage` | A | 1.139 / 1.952 / 2.108 | 4.080 / 5.600 / 0.700 |
| Critical Riposte `PerfectEvade_Damage` | Z | 1.275 / 2.185 / 2.360 | 3.000 / 4.200 / 2.500 |
| Support `QTE_Damage` | H | 2.000 / 3.428 / 3.702 | 7.560 / 0.000 / 2.500 |
| Skill `Skill_Damage` (4 hits) | E | 1.000 / 1.714 / 1.851 | 1.890 / 2.600 / 0.325 per hit |
| Skill assist `SkillAssist_Damage` | E | 2.000 / 3.428 / 3.702 | 2.000 / 3.340 / 0.400 |
| Burst `UltraSkill_Damage` (9 hits) | Q | 0.467 / 0.800 / 0.864 | 0.000 / 0.000 / 0.278 per hit |
| Evolve Burst `Evolve_UltraSkill_Damage` | Q | 0.900 / 1.542 / 1.666 | 0.000 / 0.000 / 0.357 |

Critical Riposte uses GAName `GA_BlackBird_PerfectEvade`, while Support QTE uses `GA_BlackBird_QTE`. All damage rows deal PSYCHE damage. In Evolve state (`GA_BlackBird_Evolve_*`), distinct attack rows (`Evolve_Melee1..5`, `Evolve_Branch1..2`, `Evolve_AirAttack`, `Evolve_Skill`, `Evolve_UltraSkill`) apply separate coefficients and resource channels.

### Passives and reaction enhancements

- **Passive 1 (Breakthrough 2):** `GA_BlackBird_Passive_1` binds `Buff_BlackBird042_Passive1`. `DT_ReactionExtendDataTable` row 1042 supplies:
  1. `DamageUpRatio=0.10` under `Buff_BlackBird042_Passive1` (Stain bonus).
  2. `CumulativeDamageRatio=0.20`, `BaseAtkCapRatio=1000`, `GE_Reaction_4_new_1042_Damage` and reapplication class `Buff_Reaction_4_new` under `Buff_BlackBird042_Passive1`. This supports Blackbird's Nova reaction damage: 20% of accumulated damage during Nova capped at 1000 × base ATK.
- **Passive 2 (Breakthrough 4):** `GA_BlackBird_Passive_2` binds `Buff_BlackBird042_Passive2`.

### Awakenings

- **A1:** Consumes all Malice after Witch of Deliverance casts Flammae in Unum; increases Flames of Deliverance's DMG Ratio by 150%.
- **A2:** Netherplume Rite DMG Ratio +100%; Witch of Deliverance DEF +20%; successfully casting Flames of Deliverance restores HP equal to 400% Base ATK.
- **A3:** Increases DMG Ratio of attacks consuming Malice by +50%.
- **A4:** Extends team ATK bonus (Requies Animarum) to 25 s and grants +12% team damage bonus.
- **A5:** Reduces target Psyche, Lakshana and Chaos RES by 8% for 25 s after Blackbird hits and deals damage.
- **A6:** Casting Requies Animarum grants the caster +25% Psyche DMG for 25 s; Forsaken Bird coordinated attacks grant four Malice while Blackbird is outside Witch of Deliverance.
- **Resonance 3:** The modification list grants +1 to `GA_BlackBird_Melee`, `GA_BlackBird_Skill` and `GA_BlackBird_UltraSkill`, plus `Buff_BlackBird042_Level3_extra`. Its description additionally specifies Requies Animarum DMG Ratio +100%, Flammae in Unum +50%, and 20 Malice after Requies Animarum. Effective evolved-action level sharing remains a native binding question.
- **Resonance 6:** +30% entire team Crit DMG while Blackbird is on the team; the `1042AwakenEffect` description does not require being on field.

### Evolved-Skill healing basis and native resource boundary

The expansion's warning-free `Calc_BlackBird_Evolve_Skill_Treat:CustomCalculateBaseMagnitude` (`#/2`, statements 122..522) evaluates `DT_BlackBirdEffectFigure:Buff_BlackBird042_Evolve_Skill_Treat_Level2` at coordinate zero, requires **owner player `Buff_BlackBird042_Level2`**, and multiplies the row's **4.0** by that owner's **GetAtkBase**. It does not use final GetAtk, target MaxHP or the extra-damage coefficient. With base ATK 1000 and final ATK 1500 its successful magnitude is **4000**, not 6000. Native caller, recipient, healing modifiers/clamp and timing remain separate; unsupported failure paths are not successful zero heals.

The expansion's `Player_042_BlackBird#/0` is a `BlackbirdLogicObj` instance with **no serialized Properties**; the player export has five warnings. It supplies no newly recovered native Malice mutation, clamp or coordination body. Reuse the [existing Malice/source findings](malice-and-coordinated-damage.md) and their reached getters instead of interpreting that empty object or another export pass as a resource resolution. Remaining owner-specific capture/order and bird dispatch questions stay open.

### Passive description coverage, reviewed October 18

Saved description source: `guide_blackbird.json`, `skills[4..5]` (the saved extractor labels these passive records as Support Skill). These are description-level constraints, not recovered native callbacks.

Thrushsong describes Stain base bonus 30% for 20 s, and a Nova-end extra packet equal to 20% of damage accumulated during Nova, excluding the triggering Support and Nova itself, capped at 1000 times base ATK. It also describes one nonrecursive Nova reapplication and no further buff/debuff scaling of that extra packet. Ever Onward describes 20 Malice on Judgment Upon Me. These are the stated eligibility/cap rules; the linked native pending-damage accumulator, exclusions, delivered reapplication and Malice ledger remain separate unresolved consumers.

### Ordinary A2 and resonance coefficient consumers

Initial `GE_Player_BlackBird_Skill_Damage#/2/Properties/CustomApplicationModifierInfos` binds **CoefModify** to `Calc_BlackBird_Level2_SkillCofeAdd`; ordinary `GE_Player_BlackBird_UltraSkill_Damage#/2` binds the same stat to `Calc_BlackBird_Level3Extra_UltraSkillCofeAdd`, both multiplier 1. Their warning-free functions (`#/2`) cast OwnerActor to player, require **Buff_BlackBird042_Level2** or **Buff_BlackBird042_Level3_extra**, respectively, and return the matching coordinate-zero row (**1.0** for both), explicit zero without the marker. The latter is resonance, not individual A3. This locates the selected ordinary coefficient-modification inputs; the native CoefModify composition remains distinct from an additive general damage bonus or a direct +1 ATK coefficient. Existing evolved Malice helpers are already covered by the linked subsystem and were not replaced by these ordinary consumers.

### Evolved coefficients, DEF and mode-dependent duration

Expansion `GE_Player_BlackBird_Evolve_Skill_Damage#/2` binds **CoefModify** to `Calc_BlackBird_Level1_SkillEvolveCofe`, returning **1.5** with owner `Buff_BlackBird042_Level1`; evolved UltraSkill's `/2` binds it to `Calc_BlackBird_Level3Extra_UltraSkillEvolveCofeAdd`, returning **0.5** with `Buff_BlackBird042_Level3_extra`. Both helpers (`#/2`, warning-free) explicitly return zero without their selected marker. Ordinary A2/ordinary resonance inputs above remain distinct.

`Buff_BlackBird042_UltraSkill_Transform#/2/Properties/Modifiers` binds additive **DefUp** to `Calc_BlackBird_Level2_DefUP`: successful A2-marker path returns **0.2**, absent marker zero. The separate `...Transform_UltraSkill#/2` binds **CritDamageBase** to `Calc_BlackBird_Evolve_CritDamUP`, requiring the owner's passive2 and reading **Buff_BlackBird042_UltraSkill_Transform_CritDamUP=0**. That named calculator is not a hidden 30% critical-damage grant; the team resonance carrier is separate.

The main Transform carrier and its UI carrier use `Calc_BlackBird_Transform`; the separate Transform_UltraSkill carrier uses `Calc_BlackBird_Transform_UltraSkill`. Both warning-free `#/2` helpers read base **16** from `Buff_BlackBird042_UltraSkill_Transform` at coordinate 0. **IsHybridMode(OwnerActor)** selects 16 in both. The other branch adds **5.5** for main/UI (**21.5**) but **10** for the separate UltraSkill carrier (**26**). This locates three configured durations and their mode branch; UI duration is not interchangeable with every transformation timer. Native mode selection, state exit, Malice settlement and actual clocks remain open.

### Skill reset and Burst transformation callback

Initial warning-free **GA_BlackBird_Skill:K2_ActivateAbility** (`#/3` → `/2`, 10..281) obtains the owning player's active BlackbirdLogicObj, requests **ClearAssistPotentialCount()**, then calls the montage parent. Failed player/logic casts return without the reached parent call. This is a caller for the assist-potential counter, not evidence that every Skill clears all Malice. The named native method owns its ledger semantics.

Ordinary **GA_BlackBird_UltraSkill** (`#/2..4`; ) obtains/caches that logic object, sets **bWaitingForTransformMeshApplied=true**, binds **OnTransformMeshApplied**, requests **Transform(player_042_Blackbird_evolve_skin)**, then registers a **2.0 Delay** fallback. On the mesh-applied callback it acts only while waiting, clears that flag, and calls the montage parent only if **IsTransforming() is true**; otherwise it ends the ability. If the delayed callback instead finds the flag still true, it clears it, requests **RestoreTransform()** and ends. A later delayed callback after a successful mesh callback does nothing on this branch. This establishes a completion-gated start and timeout recovery request, not a universal two-second transform animation or immediate Burst damage. Native callback success, deadline clock, interruption cleanup and resource admission remain open.

After the successful callback reaches the parent, **Buff_BlackBird042_Level3_extra** gates coordinate-zero row **Buff_BlackBird042_Level3_Extra_Add=20** and request **AddOrRemovePotential(20,true)**. This matches the separately selected resonance_3 description's 20 Malice, not individual A3's 50% consuming-attack coefficient. Native grant/cap and current transform-state interaction remain with the method; this source does not move the grant to initial activation before the mesh callback.

### GSkill flight admission is separate from combat transformation

Initial warning-free **GA_BlackBird_GSkill:K2_CanActivateAbility** (`#/3`) uses ActorInfo.OwnerActor and on its valid player path requires **NOT GetPlayerFightState()**, absence of **State.Property.CantTransformFly**, and movement-mode predicate **mode==3 OR (mode==6 AND valid custom-submode==20)**. A failed gameplay-tag interface cast treats the forbidden-tag test as false; a failed player cast leaves the separate unassigned-return path. These are the reached predicate inputs, not a recovered implementation of fight-state classification or a combat Burst/form entry. Its activation/end graph requests LongEvade_SpeedUP addition/removal and interaction-UI tags; those movement/visual helpers do not establish Malice spending or combat damage. Native stamina/admission and live transition timing remain open.
### Damage-trigger caller joins

Read the configuration tuples using the [shared field order and scheduler limits](../../shared/action-timing.md#damage-trigger-actor-configuration-recovered-october-18).

| Caller subobject / event suffix | DamageTriggerConfigID | Configuration tuple | Selected damage effect class(es) |
| --- | --- | --- | --- |
| GA_BlackBird_Melee#/5; Branch.1 | BlackBirdBranch1 | (0.0, 0.0, 0.0, 2.0, 1, true) | GE_Player_BlackBird_Branch1_Damage |
| GA_BlackBird_Evolve_Melee#/5; Melee.5 | PlayerBlackBirdeEvolveMelee5 | (0.0, 0.0, 0.12, 1.0, 6, true) | GE_Player_BlackBird_Evolve_Melee5_Extra, GE_Player_BlackBird_Evolve_Melee5_Damage |

Evolved Melee.5 binds period 0.12, lifetime 1 and cap 6 to a container containing both Evolve_Melee5_Extra and Evolve_Melee5_Damage, plus control. Preserve the two effect classes and their native conditions; do not infer twelve hits from six triggers or an additional spawn hit. Ordinary Branch.1 separately carries its SpeedCut debuff.

### Evolved Skill permission, consumption event and entry selector

Warning-free **GA_BlackBird_Evolve_Skill:K2_CanActivateAbility#/2** checks avatar player's ASC for **Buff_BlackBird042_Evolve_Melee5_Skill**, returning that predicate with empty RelevantTags on a successful cast. The permission carrier (`#/2`) is HasDuration **30**, source-cap 1. Its actual producers are **Evolve_Melee#/4/EffectContainerMap/5**, **Melee.5_1 → UseOwner**, and **Buff_BlackBird042_UltraSkill_Transform#/2**, **PARRY_ATTACK → add**; the transform carrier's FINISH removes it. Thus completing the reached Normal event or a delivered parry callback requests permission; this is not an unconditional free evolved Skill.

The evolved Skill's **#/3/EffectContainerMap** requests separate Extra_Damage/direct Damage plus HitBack on **Skill.1**, then owner **Melee5_Skill_delete and Evolve_Skill_Treat** on **Skill.2**. The warning-free delete carrier (`#/2`) requests removal of all permission stacks on **BEGIN**, not on its configured 0.1 expiry. The Treat carrier (`#/1`) binds **CustomReplyHealthExecution** with additive Source/snapshot SkillCoefficient through **Calc_BlackBird_Evolve_Skill_Treat**, duration 0.1/period 0.25. Native notify delivery/cancel ordering, heal settlement and subsequent admission remain open; an interrupted cast before Skill.2 is not proven to consume the marker at activation. The separate CooldownDuration multiplier **0.0625** against **CoolDwonCurveTable:GA_Female_051_Skill** is not a second permission count or a universal zero-cost rule.

**GA_BlackBird_Appear:K2_GetTransformMontageSectionName#/1** queries the owning player's active **BlackbirdLogicObj.IsTransforming()**. True appends **_tran** to the supplied SectionName; false or failed player/logic casts returns the unchanged name. The separate ordinary **GA_BlackBird_Evade:K2_TriggerJumpSection#/5 → /2** first returns early while its avatar ASC has **Buff_BlackBird042_UltraSkill_Transform**. Otherwise its valid-player path requests **LongEvade_SpeedUP**, then long-evade section handling; exact LongFrontEvadeEndHasMoveInput starts sprint and ends, exact LongFrontEvadeEnd stops movement and ends. Its activation's CantTransformFly path only displays a HUD message. **Evolve_Evade** instead only forwards activation/end to the relevant parents in its reached overrides. These distinguish actual form/section routes without recovering the native Malice ledger or input arbitration. All cited assets are warning-free. Sources: `additional-evade-and-pan-functions.txt`, `additional-form-and-appear-config.txt`, `additional-form-marker-effects.txt`, `additional-form-and-appear-callers.txt` and `additional-appear-marker-callers.txt`.

### Burst buff alternatives and held-input requirement

Warning-free **GA_BlackBird_UltraSkill#/5/EffectContainerMap/2**, **UltraSkill.3 → UseOwner**, requests ordinary **Evolve_UltraSkill_AtkUP**, **AtkUP_Level4**, **Level6_DamUP**, the CD carrier and **DamUP_Level4**. Ordinary ATK's actual condition **Con_BlackBird1042_Level4_1:CanApplyGameplayEffectContent#/2** requires **SourceActor player lacks both Level 4 and AtkUP_Level4**; it is not a positive A4 test. The Level 4 ATK and damage carriers instead require **SourceActor player has Level 4**. Ordinary ATK is additive **AtkUp 0.2 for configured 15**; A4 ATK is **AtkUp 0.2 for configured 25**, and its BEGIN removes all ordinary ATK stacks. A4 damage separately gives additive **DamageUpGeneralBase 0.12 for configured 25**. All three aggregate by target, cap 1, and serialize an GlobalGameplayEffectComponent with CheckSourceDeath=false. Their source/recipient conditions, global component and removal request support alternative ordinary/A4 ATK carriers, not an unconditional combined 40% ATK bonus; actual global recipients, clock and native grant order remain open. Values: `DT_BlackBirdEffectFigure` matching AtkUP/Time and DamUP_Level4 rows.

Other warning-free **Con_BlackBird1042_*#/2** predicates preserve distinct actors and selected markers: **Level 1** tests TargetActor player (bound to **Evolve_UltraSkill_Cut#/3**), whereas **Level1_1** tests SourceActor player (bound to **GE_Player_BlackBird_Evolve_UltraSkill_Damage_checkLV1#/2**). **Level3Extra** tests SourceActor **Level3_extra**, and gates both misleadingly named **Level1_Add#/3** and **Level3_Extra_Add#/3**. Individual Level 3 in the Malice coefficient helper remains different. **Level 2**, **Level 6** and **Passive2** test their SourceActor markers and gate Skill_Bati, Level6_DamUP and QTE_Add, respectively. These admissions do not themselves implement the named Malice grants/cuts.

**NeedPressRequirement_BlackBird:CanApplyEffect#/1** gets the mesh owner's ASC, obtains its primary **GA_BlackBird_Evolve_Melee** instance, and returns **IsInputPressed()**. A failed owner-to-player cast explicitly returns true; there is no separate valid-ability-instance branch. Its actual caller is **Blackbird_Evolve_Skill#/20**, a BP_JumpSection application requirement; particle-notify read errors are scoped to other exports. This is a held evolved-Normal input query during a Skill montage, not a measured hold duration or unconditional input consumption. Sources: `blackbird-coefficient-condition-callers.txt`, `blackbird-selected-conditional-carriers.txt`, `blackbird-a4-carrier.txt`, `jiuyuan-and-blackbird-requirement-callers.txt` and `tenth-selected-carrier-callers.txt`.

### Transform-cue exit and Branch source-context paths

Newly read **GC_BlackBird_UltraSkill_Transform:OnRemoveEvent#/3 → ExecuteUbergraph#/1** uses MyTarget player; on its **IsAuthorityRole + active BlackbirdLogicObj** path it requests **RestoreTransform only if NOT IsPendingTransformMeshSwap()**. Separate branches restore weapon visibility/movement settings and remove all Transform_UI, without reusing that authority predicate. OnWhileActiveEvent#/4 instead removes all **Evolve_UltraSkill2_CD** and requests Transform_UI unless IsCloneScene(player state). These are concrete form cleanup/UI requests, not newly recovered Malice spending, restoration completion or one common timer for all form carriers. The main Transform carrier's warning-free #/2 names GameplayCue.Display.BlackBird.UltraSkillTransform; the subsequent HaloBuffActor recovery rereads that cue without its initial tail warning and confirms the matching configured class tag. Source: `cue-blackbird-haniel-tag-callers.txt`.

The matching **GC_BlackBird_Branch_SpeedCut:OnWhileActiveEvent#/2 → ExecuteUbergraph#/1** casts MyTarget to AICharacter, reads **EffectCauser from its instance Parameters variable**, casts that causer to player and requests **Branch_SpeedCut1 on the AI attributed to that player**. OnWhile stores the incoming arguments in **K2Node_Event_Parameters**, but the reached BreakGameplayCueParameters reads **Parameters**, not that event local; its recovered derived CDO #/3 has an empty EffectContext/default parameters. No explicit assignment from the incoming parameters to that instance variable appears in the function. Preserve this distinction and native initialization dependency instead of silently using SourceObject or InstigatorActor. **Buff_BlackBird042_Branch_SpeedCut#/2** supplies the BranchSpeedCut cue tag; the repaired cue now confirms that same tag without the initial inherited-tail warning. Source: `cue-blackbird-branch-functions.txt`, with the later `roster-cue-halo-extraction.json`. Bird count/Malice and OnCoopMechanismCleared cleanup are owned by [the updated subsystem](malice-and-coordinated-damage.md#bird-count-malice-requests-and-coordination-cleanup).

### Separate transformation-transition cue

The repaired **Buff_BlackBird042_UltraSkill_Transform_test#/1 → GameplayCue.Display.BlackBird.UltraTransformtest → GC_BlackBird_UltraSkill_Transform_test** join is present despite its test suffix. The carrier has HasDuration 10000, target cap 1; that number is not a proved natural form duration. OnWhile **#/4 → graph#/2:254** requires MyTarget player and IsAuthorityRole, then binds **OnBuildCharacterMeshFinish → Transform** and **OnActivateAbilityEvent → activeability**. It does not directly call Transform at entry. The mesh-finish callback obtains that event player's BlackbirdLogicObj, returns while IsTransforming, otherwise requests **Transform(player_042_Blackbird_evolve_skin)** and **Delay 0.1(true)** before pausing **ordinary Transform**, requesting **Transform_UltraSkill**, then pausing the latter; both timer-pause calls pass **true, selector 2**. The [latent-delay parameter metadata](../../shared/action-timing.md#release-task-and-latent-delay-declarations) identifies the preceding delay as **Duration=0.1, AcceptTimeDilation=true**, not a proven fixed real-time transition wait.

The first delivered activation callback resolves the ability's **ActorInfo.OwnerActor as player**, requires authority, unbinds that player's activation delegate and requests removal of Transform_test, without a Skill/Burst-class predicate. OnRemove **#/3 → 777** unbinds the mesh-finish delegate and requests both timers unpaused (**false,2**), but does not explicitly unbind the activation delegate there. The separate Transform_UltraSkill carrier grants **GA_BlackBird_Evolve_UltraSkill**, InputID 3, CancelAbilityImmediately and BuffCanBePausedByClient; its custom duration/crit modifier are separate consumers. The selected Ability_042 reference scan finds no additional serialized producer of Transform_test, so this is a bound transition-carrier route with unresolved admission/current applicability, not permission to add another automatic transformation to the kit. [Native parameter metadata](../../shared/action-timing.md#time-function-parameter-metadata) names the third input **PausedType=2**; its enum identity and arbitration remain open alongside mesh/event ordering, removal/re-entry and successful grants. Sources: `shared-transform-control-carriers.txt`, `blackbird-transform-test-producer-refs.txt`, `roster-cue-halo-extraction.json` and `cue-supplemental-joins.json`; the cited reads are warning-free.
