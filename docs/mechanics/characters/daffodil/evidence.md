# Daffodil — client evidence

[Combat reference](action-damage.md) · [Evidence and version limits](../../shared/evidence-applicability.md)

## Provenance

- Model and checks: [`reviews/q10-game-action-binding/daffodil-action-binding-model.json`](../../../../reviews/q10-game-action-binding/daffodil-action-binding-model.json).
- Owner supplements: [owning Rust checks](../../../../crates/content/src/simulation/tests/daffodil_actions.rs), [`daffodil-normal-chain.json`](../../../../reviews/q10-game-action-binding/daffodil-normal-chain.json), [`daffodil-skill-burst-packets.json`](../../../../reviews/q10-game-action-binding/daffodil-skill-burst-packets.json).
- Frozen inputs: `data/extracted/guide_daffodil.json`, `data/extracted/neverness_daffodill.json`, [consumed typed damage rows](../../../../crates/data/src/native_damage/daffodill.rs) (original `DT_SkillDamageData` export is cache-only), `1054AwakenEffect` (cache-only awakening source), [`daffodil/parameters.rs`](../../../../crates/content/src/characters/daffodil/parameters.rs) (consumed typed parameters; original `DT_DaffodillEffectFigure` evidence is cache-only).

## Client assets and event bindings

See [Reference guide](https://neverness.app) and [Neverness](https://neverness.app/characters/daffodil).

### Alternate actions and packet inputs

The existing `DT_SkillDamageData` rows establish native coefficients at talent levels 1 / 8 / 9, categories, and resource channels for Daffodil (`GA_Daffodill_*`):

| Action / damage row (`GE_Player_Daffodill_` prefix) | Native category | Coefficient at levels 1 / 8 / 9 | ChargeAdd / HeterochromeAdd / UnbalValue |
| --- | --- | --- | --- |
| Normal chain through Melee5, including Melee6 packets | A | [Per-packet coefficients](action-damage.md#damage-packets) | 19.902 total / 33.196 total / 4.001 total |
| Plunge `AirAttack_Damage` | X | 0.424 / 0.727 / 0.785 | 2.700 / 4.400 / 0.500 |
| Branch attacks `Branch1_Damage` .. `Branch7_Damage` | A | 0.096–0.389 / 0.165–0.667 / 0.178–0.720 | 0.594–2.420 / 0.998–4.065 / 0.122–0.496 per hit |
| Entry attacks `EntryAttack1_Damage` .. `EntryAttack3_Damage` | A | 0.553–0.681 / 0.948–1.167 / 1.024–1.260 | 0.470–0.579 / 0.782–0.962 / 0.097–0.119 per hit |
| Critical Riposte `PerfectEvadeAttack_Damage` | Z | 1.040 / 1.782 / 1.925 | 2.600 / 4.300 / 2.500 |
| Support `QTE_Damage` | H | 2.000 / 3.428 / 3.702 | 5.600 / 0.000 / 2.500 |
| Skill `Skill1_Damage` .. `Skill9_Damage` | E | 0.337–0.911 / 0.578–1.561 / 0.624–1.686 | 0.685–1.853 / 1.134–3.068 / 0.135–0.365 per hit |
| Burst `UltraSkill1_Damage` .. `UltraSkill6_Damage` | Q | 0.253–2.183 / 0.434–3.741 / 0.468–4.041 | 0.000 / 0.000 / 0.079–0.682 per hit |

Critical Riposte uses `GA_Daffodill_PerfectEvade` and Support uses `GA_Daffodill_QTE`. The [packet breakdown](action-damage.md#damage-packets) follows each montage event through its ability container. The shorter lists in `DT_GameplayAbilityTipsData` omit several distinct rows, including Skill6–9, UltraSkill3 and UltraSkill6.

### Passives and reaction enhancements

- **Passive 1 (Breakthrough 2):** `GA_Daffodill_Passive_1` binds `Buff_Daffodill054_Passive1`. `DT_ReactionExtendDataTable` row 1054 binds `ReactionAbilityID=GA_Daffodill_Passive_1`, providing Daffodil's Chaos reaction enhancement.
- **Passive 2 (Breakthrough 4):** `GA_Daffodill_Passive_2` binds `Buff_Daffodill054_Passive2`.

### Awakenings

- **A1:** Changes the described per-Support Resonance increments to 100% damage and 250% Break efficiency; the source selector below replaces the ordinary increments rather than adding both sets.
- **A2:** If Phantom Step fails to Parry Attack the target, its final attack deals high damage, generates Break and fully charges Finale.
- **A3:** Insight stops being removed except on target death or combat exit; repeated applications stack up to two. The `1054AwakenEffect` Chinese description specifies combat exit, not character switching.
- **A4:** When a target enters Break under Insight, Daffodil's Break DMG increases by 15% per Insight stack; this is a magnitude bonus, distinct from A5's additional packet.
- **A5:** If a target enters Break under Insight, deals one additional instance of Break Damage per Insight stack.
- **A6:** Ignores 15% of target DEF when dealing damage (`TargetDefIgnore = 0.15`).
- **Resonance 3:** +1 level to Still Waters (Normal), Resonance (Skill), and Witness This Finale (Burst).
- **Resonance 6:** When target is in Break, reduces target Chaos resistance by 15%.

### Insight-count magnitude and native logic configuration

The initial `Cau_Daffodill_UnbalDamUp_Lv4:CustomCalculateBaseMagnitude` (`#/2`, statements 72..426) obtains InstigatorActor ASC and counts **HitActor** `Buff_Daffodill_InsightTarget` using `GetGameplayEffectCount(class, instigator ASC, true)`. Its successful expression is `UnbalDamUpLv4(coordinate 0) * max(returned count,0)`. The CDO binds `DT_DaffodillEffectFigure:Daffodill_UnbalDamageUpLv4`; the serialized ClampValue=(0,5,0) is not an explicit clamp in this function. Native getter interpretation/capture and application destination remain open. This is not the number of living targets or a team-wide mark count.

`DaffodillLogicObj` links the Skill counter and damage bonus, extra Break, Ultimate debuff, entry counter and extra parry damage. Extra entries cover **AppearAttack, AppearAttackShift and AppearAttackParry**. The mark-count check and native callbacks still determine transitions, damage and Break admission.

### Passive description coverage, reviewed October 18

Saved description source: `guide_daffodil.json`, `skills[4..5]` (the saved extractor labels these passive records as Support Skill). These are description-level constraints, not recovered native callbacks.

Blade Draw describes Discord reducing the target Break cap by another 10% for 30 s, with restoration on combat exit. The model uses the effect's 20% cap despite the archived guide's 30% ceiling. Cicada Shell describes Phantom Step damage +80%.

### Cicada Shell eligibility

`DT_CharacterAbilityConfig` row 1054 lists `GA_Daffodill_Passive_2` under `PassiveAbilityList[1]`. Its level-zero cost requires `RequireTupoLevel=4` and `RequireAwakenLevel=0`. The model enables the passive at breakthrough 4 (level cap 60), including a level 50 character already promoted to that cap.

`DT_CharacterAbilityEffectConfig.GameplayEffectToActivate` selects `Buff_Daffodill054_Passive2`. Its infinite, one-stack `CustomApplicationModifierInfos` adds `DT_DaffodillEffectFigure.Daffodill_Pas2DamUp=0.8` to `DamageUpGeneralBase` and requires the source tag `Ability.Player.Daffodill.EntryDamage`. The English and Chinese `GA_daffodill_Passive_2_des` both give 80%. The combined asset tags on the EntryAttack damage effects include this tag, including the A2 event at `AppearAttack.3_1`. The separate `AppearAttack.5` event maps to `GE_Player_Daffodill_AppearSuccess_Damage`, whose combined tags contain only `State.Damage` and `State.Damage.Melee`. This also excludes the qualified Support parry finisher from Cicada Shell. The model uses the configured tags for the admitted Step and assumes no extra native tag injection.

With 1,000 ATK, a 0.5 DEF factor, no resistance, no crit and only Eyes active, talent 1 EntryAttack1 deals `681 × 0.5 × 1.10 = 374.55` before breakthrough 4 and `681 × 0.5 × 1.90 = 646.95` afterward. The talent 1 finisher deals `3000 × 0.5 × 1.10 = 1650` at either stage.

### Separate defensive carrier

The expansion's warning-free `Con_Daffodill_Pas2#/2` validates instigator ASC and returns presence of **Buff_Daffodill054_Passive2**. The selected `Buff_Daffodill054_Pas2DamUp#/1/Properties/Modifiers`, despite its name, supplies **DefUp** through row `Daffodill_Pas2DefUp`, not DamageUpGeneralBase through the saved **Daffodill_Pas2DamUp=0.8**. It also names `Daffodill_Pas2Dur` and SuperArmorCoefficient=0.5. The two former curve names are absent from the frozen figure table inspected here. Thus this carrier does not close the described Phantom Step +80% damage consumer or prove an extra defensive amount/duration. Keep the located marker predicate and separate offensive row without inventing a live binding from the asset name.

### Resonance increments and Insight duration selector

Initial `Cau_Daffodill_SkillCount_DamUp` and `_UnbalAccEff`, both warning-free `#/2`, validate instigator ASC and select a scalable based on **Buff_Daffodill_Level1**. Damage returns `Daffodill_SkilllDamageUp=0.5` without A1 or `...Lv1=1.0` with it; Break efficiency returns `Daffodill_SkillUnbalAccrueEfficiency=1.25` or `...Lv1=2.5`. Neither function counts or mutates Resonance stacks. `Buff_Daffodill_SkillDamUp#/1/Properties/CustomApplicationModifierInfos` binds them, multiplier 1, to additive **DamageUpGeneralBase** and **UnbalAccrueEfficiencyBase**, both requiring source tag **State.Damage.Skill**. The carrier is Infinite, AggregateByTarget, limit **2**; its serialized duration magnitude 500 is not an expiry. Native stack aggregation, Support delivery and enhanced-Skill consumption still need their consumers, but A1's replace-versus-add choice and zones are located.

`Buff_Daffodill_InsightTarget#/1` is HasDuration, AggregateBySource, limit **2**, with custom duration `Cau_Daffodill_InsightTargetDur`. That warning-free helper (`#/2`) selects **9999** with owner `Buff_Daffodill_Level3`, otherwise **45**, from `Daffodill_UltraInsightTargetDur3`/`...Dur` at coordinate 0. The copied CDO literals 3/10 and Mint target class are unused. A3 is represented by a long finite configured duration, not an Infinite policy. Native death/combat-exit removal and actual clock/refresh remain open; do not equate the long value to a proven permanent effect.

### Discord cap-reduction input and MMO override

Initial `GE_Reaction_AnHunZhou_1054#/2/Properties/Modifiers` binds additive **UnbalMaxUpTemp** to `Cau_AnHunZhou_Reduce`, multiplier 1. Its warning-free `#/2` function casts InstigatorActor to player: on **IsMMO_Server** it returns native **GetAnHunZhouUnbalReduceCoefficientByMMO**; the other mode and failed-player-cast branches read `Reaction_AnHunZhou1_UnbalMaxReduce_1054=-0.1` at coordinate 0. This is not unconditional use of that table row in every mode.

The carrier is HasDuration through **Reaction_AnHunZhou1_UnbalMaxReduce_BuffTime_1054=30**, AggregateByTarget, limit **2**, and requests its own removal on **LEAVE_BATTLE**. These locate signed stat, duration and cleanup declaration. The installed non-MMO description and carrier agree on a 20% cap. The native MMO getter remains outside this model.

### Insight reapplication removes one source stack without A3

Initial warning-free **GA_Daffodill_UltraSkill:OnReceiveEvent** (`#/5`) calls its parent and requests **ApplyInsightForTarget** only for **Event.Montage.Player.UltraSkill.Daffodill.Appear**. The reached body (`#/3`, 772..1819; ) requires avatar player and **IsAuthorityOrAutonomousHybridMode**, requests Buff_Daffodill_InsightEyes and Buff_Daffodill_AppearOK (the latter with nStackCount=100), then constructs an InsightTarget container using **DamageRange_Daffodill_UltraSkill1** and the supplied event data. The 100 is that separate self-carrier request, not a target Insight cap or damage count.

With **Buff_Daffodill_Level3**, it directly requests ApplyEffectContainerSpec. Without A3, it first iterates actors from the constructed target data and, for each valid ability character whose **GetGameplayEffectCount(InsightTarget, caster ASC,true) >= 1**, requests removal of **one stack** with the **caster ASC** filter; afterward the common flow requests the new application. This is replacement-before-application scoped to that source, rather than clearing every source's Insight, adding two stacks unconditionally or consuming all marks on Burst. Native getter semantics, application success, target-data duplication, clocks and death/combat-exit removal remain open, but the A3 skip-removal branch and ordinary one-stack removal request are now located.

### Damage-trigger caller joins

Read the configuration tuples using the [shared field order and scheduler limits](../../shared/action-timing.md#damage-trigger-actor-configuration-recovered-october-18).

| Caller subobject / event suffix | DamageTriggerConfigID | Configuration tuple | Selected damage effect class(es) |
| --- | --- | --- | --- |
| GA_Daffodill_Melee#/7; Melee.3_3 | PlayerDaffodillMelee3 | (0.0, 0.0, 1.0, 2.0, 1, true) | GE_Player_Daffodill_Melee3_3_Damage |
| GA_Daffodill_Melee#/8; Branch.5 | PlayerDaffodillMelee3 | (0.0, 0.0, 1.0, 2.0, 1, true) | GE_Player_Daffodill_Branch5_Damage |

Melee.3_3 and Branch.5 reuse PlayerDaffodillMelee3 but select different Melee3_3_Damage and Branch5_Damage containers. A shared range/configuration is not evidence that both actions use the same coefficient.

### Insight-enabled entry admission and section selector

Warning-free **DaffodillAppearCondition:K2_CustomPossessedCondition#/2** explicitly rejects invalid OwningCharacter or Ability; otherwise it returns **OwningCharacter.Has(Buff_Daffodill_AppearOK) OR IsHybridMode_Server(OwningCharacter)**. It is actually bound by **GA_Daffodill_Appear#/3/GAComponents/1**. The distinct **DaffodillSelectStartSection:K2_CustomCondition#/2** requires a player owner with that marker, without this explicit hybrid-server bypass. Its **K2_GetStartSectionName#/3** returns **AppearAttackShift** with valid **Ability.GetAbilityTarget()**, **Appear** otherwise. It is selected at **AdditionalStartSections/2** in that same ability. Component admission and section selection therefore have different predicates; the server branch is not evidence of an unconditional extra entry attack.

The marker's warning-free **#/1** declares HasDuration through **Daffodill_UltraInsightDur=30**, target aggregation and cap **2**, separately from the earlier Burst callback's explicit nStackCount=100 grant request. The caller does not establish 100 settled charges. The ability also retains Falling and two BeParryDuration selectors, including a separate marker-requiring **AppearAttackParry** option. Native selector arbitration, marker consumption, retargeting, section/notify timing and parry admission remain open; the marker alone does not select every attack or remove those other branches. Sources: `additional-form-and-appear-config.txt`, `additional-form-and-appear-callers.txt` and `additional-appear-marker-callers.txt`.

### Linko-linked extra-parry marker request

The repaired **Buff_Radio072_Daffodill#/1 → GameplayCue.Display.Radio.Daffodill → GC_Linko_Daffodill** join supplies an additional marker caller outside Daffodil's folder. OnWhile **#/2 → graph#/1:15** attempts incoming **EffectCauser as player**, otherwise **EffectCauser.GetOwner as player**, then checks the stored player's **GetCurrentDisplayCharacterID==1054** and **Buff_Daffodill_Level2**. It requests **ExtraParryDamOK on that stored player attributed to itself**, with cue SourceObject/default BufferData. The fallback failure path still pops into the stored-player check rather than explicitly clearing the cache; native cue lifetime/reuse and invalid-context handling remain relevant. There is no explicit damage, positive-hit or role gate in this cue.

The trigger carrier's HasDuration input is 0.3. **ExtraParryDamOK#/1** has HasDuration 10, target cap 1, and requests self-removal on **SKILL_AFTER_DAMAGE** under **Con_Daffodill_IsExtraParryDam**. This locates an additional A2 permission request and consumption declaration; it does not prove that a Linko trigger always admits the extra parry hit or settles Insight/Break. Sources: `linko-team-mark-cue-carriers.txt`, `roster-cue-halo-extraction.json` and `cue-supplemental-joins.json`. The cited cue and both carriers are warning-free.
