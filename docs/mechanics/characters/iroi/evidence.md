# Iroi — client evidence

[Combat reference](action-damage.md) · [Evidence and version limits](../../shared/evidence-applicability.md)

## Provenance

- Model and checks: [`reviews/q10-game-action-binding/iroi-action-binding-model.json`](../../../../reviews/q10-game-action-binding/iroi-action-binding-model.json).
- Owner supplements: [`iroi-child-coefficients.json`](../../../../reviews/q10-game-action-binding/iroi-child-coefficients.json), [owning Rust checks](../../../../crates/content/src/simulation/tests/iroi_actions.rs), [`iroi-skill-nine-hits.json`](../../../../reviews/q10-game-action-binding/iroi-skill-nine-hits.json).
- Frozen inputs: `data/extracted/guide_iroi.json`, `data/extracted/neverness_oneiroi.json`, [consumed Iroi damage rows](../../../../crates/data/src/native_damage/oneiroi.rs), `1075AwakenEffect` (cache-only awakening source), `DT_GameplayAbilityTipsData` (cache-only source; [consumed action titles](../../../../crates/data/src/ability_titles.rs)), [typed Rust healing parameters](../../../../crates/content/src/characters/iroi/parameters.rs) (original curve identity: `DT_OneiroiEffectFigure`).

## Client assets and event bindings

Source notation below names an asset stem and JSON export ordinal (`#/N/Properties` or a named Function's `ScriptBytecode`). Installed source reports PC_140 / logic 566459. Description references: [Reference guide](https://neverness.app) and [Neverness](https://neverness.app/characters/iroi). Specific current-page comparisons are identified in the findings below.

### Alternate actions and packet inputs

The existing `DT_SkillDamageData` rows establish native coefficients at talent levels 1 / 8 / 9, categories, and resource channels for Iroi (`GA_Oneiroi_*`):

| Action / damage row (`GE_` prefix) | Native category | Coefficient at levels 1 / 8 / 9 | ChargeAdd / HeterochromeAdd / UnbalValue |
| --- | --- | --- | --- |
| Normal chain `Player_Oneiroi_Melee1` .. `Melee5_Damage` | A | 0.103–0.760 / 0.177–1.303 / 0.191–1.407 | 0.642–5.525 / 1.069–9.200 / 0.128–1.100 per hit |
| Branch attacks `Player_Oneiroi_Branch1..5_Damage` | A | 0.237–0.884 / 0.406–1.515 / 0.439–1.636 | 0.533–3.300 / 0.200–2.700 / 0.100–0.700 per hit |
| Plunge `Player_Oneiroi_AirAttack_Damage` | X | 0.360 / 0.617 / 0.666 | 2.300 / 3.800 / 0.500 |
| Critical Riposte `Player_Oneiroi_PerfectEvadeAttack_Damage` | Z | 1.340 / 2.297 / 2.480 | 3.400 / 5.600 / 2.500 |
| Support `Player_Oneiroi_QTE_Damage` | H | 2.000 / 3.428 / 3.702 | 3.900 / 0.000 / 2.500 |
| Skill `Player_Oneiroi_Skill_Gun_Damage` | E | 1.500 / 2.571 / 2.776 | 0.300 / 0.500 / 0.100 |
| Skill `Player_Oneiroi_Skill_Syringe_Damage` | E | 0.179 / 0.307 / 0.331 | 0.614 / 1.014 / 0.129 |
| Skill `Player_Oneiroi_Skill_Trumpet_Damage` | E | 1.250 / 2.142 / 2.314 | 0.200 / 0.400 / 0.000 |
| Lamb AI Skills (`GunAI/SyringeAI/TrumpetAI_Skill1/2`) | E | 0.416–1.884 / 0.713–3.229 / 0.770–3.487 | 0.000 / 0.000 / 0.000 |
| Lamb AI QTEs (`GunAI/SyringeAI/TrumpetAI_QTE`) | H | 2.000 / 3.428 / 3.702 | 3.900 / 0.000 / 2.500 |
| A2 Lamb Assists (`sheep_gun/syringe/trumpet_awaken2`) | E | 0.286–2.000 / 0.286–2.000 / 0.286–2.000 | 0.000 / 0.000 / 0.000 |
| Burst direct `Player_Oneiroi_UltraSkill_Damage` | Q | 3.000 / 5.141 / 5.553 | 0.000 / 0.000 / 1.500 |
| Burst periodic `Player_Oneiroi_UltraSkill1_Damage` | Q | 0.250 / 0.428 / 0.463 | 0.000 / 0.000 / 0.125 |

Critical Riposte uses GAName `GA_Oneiroi_PerfectEvade`, Support QTE uses `GA_Oneiroi_QTE`. The listed direct damage rows use NATURE (Anima). Skill executes a 9-packet train (1x Gun, 7x Syringe, 1x Trumpet), heals the team once, and grants 5% team DEF ignore for 20 s and Base ATK-scaled team ATK (cap 500, self-excluded). Burst delivers direct `UltraSkill_Damage` and settles post-cast party heal (`Oneiroi_UltraSkill_Treat`).

### Passives and reaction enhancements

- **Passive 1 (Breakthrough 2):** `GA_Oneiroi_Passive_1` binds `Buff_Oneiroi075_Passive1`. `DT_ReactionExtendDataTable` row 1075 binds two entries with `AdditionalManagerCanExistNum=3`, one requiring this carrier and one additionally requiring `Buff_Kuhara055_Passive1`. Its Chinese description concerns a Vita Bud copy after the original expires, with no recursive copies: **Blossom**, not a "Cosmos reaction 7" inferred from legacy names. Whether overlapping entries select, replace or add their fields remains a native manager question; do not sum them to six or equate the value three to guaranteed simultaneous spawns.
- **Passive 2 (Breakthrough 4):** `GA_Oneiroi_Passive_2` binds `Buff_Oneiroi075_Passive2`.

### Awakenings

Source descriptions and selected IDs: `1075AwakenEffect#/rows/1075/AwakenEffectStructList`. These summaries describe configured effects; delivered trigger, recipient and clock rules require the consumers identified below.

- **A1:** Restores 3 Imagination per second while Iroi is off-field. Increases Imagination gain by +30% and grants Iroi maximum Imagination upon entering battle.
- **A2:** Summons Morpheus, Icelos, or Phantasos at random when any ally casts a skill, performing 1 assist attack that deals DMG equal to 200% of Iroi's ATK, and restores all team members' HP by 120% of Iroi's ATK (CD: 5 s).
- **A3:** Increases Iroi's healing effects by +36%.
- **A4:** Increases the ATK Ratio of lambs that replace allies in the Regression state by +30% (Sweet Dreams, Deep Slumber, Little Prick, Double Dose, Lullaby Time, Off-Key).
- **A5:** Additional Sympathetic Nerves Effect: Increases all team members' ATK by +15% of Iroi's Base ATK for 20 s.
- **A6:** Grants 100% HP, 50 Cycle Energy, and 50 Ultimate Energy to the character revived after Iroi casts 3.8-Billion-Year Mirage.
- **Resonance 3:** Increases the skill level of Collaboration (Normal), Future Self Continuity (Skill), and 3.8-Billion-Year Mirage (Burst) by +1; increases all team members' DEF by +30% while Iroi is on the team.
- **Resonance 6:** Increases all team members' Crit DMG by +25% while Iroi is on the team. Increases Iroi's DMG dealt by +15% and Crit Rate by +5% for each ally in the Regression state.

### Healing stat ownership and source-path conflict

The initial bundle's `Oneiroi_QTE_Treat`, `Oneiroi_Skill_Treat` and `Oneiroi_UltraSkill_Treat` (`CustomCalculateBaseMagnitude`, `#/1`) read the **instigator's current GetAtk**, not MaxHP or GetAtkBase. Each looks up its matching action level and the same-named `DT_OneiroiEffectFigure` curve, then returns `curve(level) * instigator GetAtk`; the explicit Level 3-marker branch multiplies by `1 + TreatUpLv3`. The expansion's `Oneiroi_UltraSkill_TreatPeriod` and `Oneiroi_Awaken2_Treat` use analogous expressions, with the latter using Skill level. Invalid instigator/curve paths do not establish a successful zero heal. These helper functions decode without warnings.

At level 1, GetAtk 1000 gives QTE magnitude **600**, Skill **943**, Burst **1413**, periodic Burst **314**, and awakening-2 **1200** before the selected Level 3 factor or native healing settlement. The saved Level 3 factor 0.36 would turn QTE 600 into **816** on the admitted marker branch; base ATK is not substituted. `Oneiroi_Level3_HealUP#/1` is a separate HitActor player-HP-ratio predicate with an inclusive comparison to `Oneiroi_Level3_LowHPPer` and returns `Oneiroi_Level3_HealUP` or explicit zero. The saved threshold curve is **1.0**, not an inferred low-health percentage from its field name.

The initial `Buff_Oneiroi_QTE_Treat`, `...Skill_Treat` and `...UltraSkill_Treat` bind their calculators through `/2/Properties/Executions/0` (`CustomReplyHealthExecution`). `Buff_Oneiroi_UltraSkill_RealTreat` binds `Oneiroi_UltraSkill_TreatPeriod`. The simulator uses live final ATK for the selected heal paths.

The separate initial `Buff_Oneiroi_UltraSkill_Treat_Period#/2` declares duration `Oneiroi_UltraSkill_TreatPeriod_Time=14`, period `...TimePeriod=1`, and **bExecutePeriodicEffectOnApplication=false**. It is not itself fourteen settled heals or proof of a fourteen-second dream; the source logic's configured depletion constraint and early-removal path must be reconciled with that carrier.

### Imagination and lamb configuration

The expansion's **Player_075_Oneiroi#/19/Properties**, `OneiroiLogicObj`, explicitly sets **MoonThresholdValue=30**, **MaxMoonValue=100**, **AddMoonByCharacterDead=20**, and **DrainMoonSpeedInDream=8**. Its `GEMoonMap` is a separate resource channel: ordinary Melee1/2/3/4/5 map to **2/1/0.375/4/2.67**, `Buff_Oneiroi_Skill_Treat` to **16**, Riposte **4**, AirAttack **2**, QTE **10**, and separate AI lamb packet IDs to their listed values. These are per-key configured inputs, not automatic grants per admitted player input or per dummy recipient. Preserve fractional 0.375 and native dispatch/duplicate suppression as dependencies.

The object names three ordinary AI lamb classes (gun, syringe, trumpet) separately from three Fantasy classes. `SkillLambMap` requests one/two/three Branch lamb entries at Branch.1/.2/.3; ordinary Skill.1/.2/.3 select gun/syringe/trumpet respectively. Awaken2 lists three candidate spawn classes; array length/order does not establish uniform RNG or three simultaneous attacks. It also configures **Awaken2CD=5**, **HPMult=0.1**, **Awaken1MoonMult=0.3**, **Awaken6Mul=1**, **Awaken6HeterochromeValue=50**, and **Awaken6ChargeValue=50**. Native admission/mutation/capture and revival handling remain open.

The player export has three parser warnings; these are scoped observed logic fields, not a complete actor decode. At nominal full resource and uninterrupted configured drain, **100/8=12.5** provides a useful depletion constraint, not proof of the real clock, initial spend, threshold comparison or paused recovery. The [current guide](https://neverness.app), checked October 18, independently describes that maximum window and ATK-based awakening-2 healing, and distinguishes Ultimate pulses from DoT; use it as a description-level cross-check while retaining native dispatch and timing limits.

### Flat ATK grants and caps

The initial bundle's `Buff_Oneiroi_Skill_AtkUP#/1` binds additive **AtkAdd** to `Calc_Oneiroi_Skill_AtkAdd`. Its warning-free function (`#/2`) returns zero for OwnerActor==HitActor; otherwise it reads **owner GetAtkBase**, multiplies `Oneiroi_Skill_AtkAdd=0.2` and takes min with `Oneiroi_Skill_AtkAddMax=500` (`DT_OneiroiEffectFigure#/rows`, coordinate 0). These are flat recipient ATK points, not 20% of recipient or final source ATK. Source base ATK 1000/3000 gives 200/500 to a distinct recipient. The carrier's bound duration row is 20.

`Buff_Oneiroi075_Passive2_LV4_DamUP#/1` separately binds additive AtkAdd to `Calc_Oneiroi_Passive2_AtkAddLV4` and duration `Calc_Oneiroi_Passive2_Time=20`; `/2` requires `Con_1075_LV5`. The calculator (`#/2`) tests instigator `Buff_Oneiroi075_Level5`, explicitly returns zero without it, and otherwise returns `min(instigator GetAtkBase * 0.15,500)` using `Calc_Oneiroi_Passive2_AtkAdd_LV4`/`AtkAddMax_LV4`. A5 identity follows the actual Level 5 marker, despite the asset's LV4 suffix. Base ATK 1000/4000 gives 150/500; unrelated CDO Chiz variables and ClampValue=(0,5,0) are unused. Source-recipient callbacks, refresh/stack interaction between the two carriers and effective clock remain open; these magnitudes do not prove their simultaneous uptime.

### Passive description coverage, reviewed October 18

Saved description source: `guide_iroi.json`, `skills[4..5]` (the saved extractor labels these passive records as Support Skill). These are description-level constraints, not recovered native callbacks.

Mirror Image describes one nonrecursive Vita Bud copy after three seconds, excluded from the normal Bud limit, firing 20 copied Pistils at 0.5-second intervals for 37.5% of the original Pistil damage. This conflicts with the saved extension-table description of copying after the original disappears; do not silently choose both triggers. Sympathetic Nerves describes healing granting the team 5% DEF Ignore for 20 s. The native manager must settle copy admission/limits/cadence and the healing callback must settle recipients/refresh; the separately recovered A5 flat-ATK carrier does not replace this base passive.

### Healing-to-team passive source chain

`Buff_Oneiroi075_Passive2#/1/Properties/BuffEventEffectData/0` requests both `Buff_Oneiroi075_Passive2_DamUP` (one stack) and its separate LV4-named A5 ATK child on **TREATMENT**, with TriggerStackCount=1, BySelf=true and TargetTrigger=false. Its FINISH entry requests removal of both. The base child (`#/1`) binds additive **DefIgnore** to `Calc_Oneiroi_Passive2_DefIgnore`, duration `Calc_Oneiroi_Passive2_Time=20`; `/2` has CheckSourceDeath=false. The warning-free calculator (`#/2`) validates instigator ASC and returns **0.05** from the bound coordinate-zero figure row. It does not use the copied Chiz CDO curve or ClampValue vector.

This resolves the healing event request, separate DEF Ignore/flat-ATK children, stat and amount. Native TREATMENT semantics for overheal/zero healing, TriggerStackCount admission, recipient delivery and refresh/finish propagation remain open. Neither this selected parent nor the base child explicitly filters recipient identity in its function; do not add the Skill ATK helper's OwnerActor==HitActor exclusion here.

### A4 lamb coefficient additions

All six expansion `Calc_{Gun,Syringe,Trumpet}AISheep_Skill{1,2}_AtkPerUP:CustomCalculateBaseMagnitude` functions (`#/2`, warning-free) cast **InstigatorActor to AICharacter**, obtain its **GetLeader()** as a player, require the leader's `Buff_Oneiroi075_Level4`, and evaluate the same-named curve at that leader's **GA_Oneiroi_Skill level**. Without A4 they explicitly return zero. CDO ClampValue vectors are not return clamps. Their matching `GE_Player_Oneiroi_{GunAI,SyringeAI,TrumpetAI}_Skill{1,2}_Damage#/3/Properties/CustomApplicationModifierInfos` bind them with multiplier 1 to **CoefAdd**, not a general damage-bonus zone.

At levels **1 / 8 / 9**, the located added coefficients are:

| Lamb / packet | Added ATK coefficient |
| --- | --- |
| Gun Skill1 | 0.1665 / 0.2853 / 0.3081 |
| Gun Skill2 | 0.1248 / 0.2139 / 0.2310 |
| Syringe Skill1 | 0.2676 / 0.4587 / 0.4953 |
| Syringe Skill2 | 0.5352 / 0.9171 / 0.9906 |
| Trumpet Skill1 | 0.2826 / 0.4842 / 0.5232 |
| Trumpet Skill2 | 0.5652 / 0.9687 / 1.0461 |

Each matches 30% of the corresponding saved base row, e.g. level-eight Gun Skill1 **0.951 * 0.3 = 0.2853**, conditionally giving coefficient 1.2363 after addition. This resolves A4's coefficient magnitude, source level and modifier identity; native leader stat inheritance, AI attack cadence/selection, summon lifetime and delivered CoefAdd composition remain separate. It does not grant the bonus to the distinct Fantasy/Awaken2 packets without a matching consumer.

### Sheep-count-named helpers do not recover summon counts

Initial `Calc_Oneiroi_Skill_SheepCount_{Gun,Syringe,Trumpet}`, each warning-free `CustomCalculateBaseMagnitude#/2`, contains only a return of ReturnValue and EndOfScript, with no count read, summoning request or assignment. They are bound to **CoefAdd** on `GE_Player_Oneiroi_Skill_{Gun,Syringe,Trumpet}_Damage#/2/Properties/CustomApplicationModifierInfos`, not the separate AI packet classes used by A4 above. Their names are not evidence of one/three simultaneous lambs, a native count function or exclusion of alternate dispatch. Preserve the reached native player logic and concrete spawn arrays instead of treating an unassigned Blueprint return as the whole summon mechanic.

### Summoned Gun projectile packet identity

The ProjectileBase/PrimitiveComponent repairs re-read nine saved Oneiroi actor exports, all now without object-read warnings and with raw identities unchanged. Source/file pairs are in ; exports are in that cache's `projectile-components/data/local_assets/`. Repaired CDO `/2/ProjectileFuncArray` binds these active ProjectileHitExplodeEffect containers:

| Actor | Container ordinal | Selected damage class (`GE_Player_Oneiroi_` prefix) |
| --- | ---: | --- |
| AISheep_Gun_QTE_Guang (`462eb05597aa9284.json`) | 8 | GunAI_QTE_Guang_Damage |
| AISheep_Gun_QTE_Zhou (`853d279e8211dc4d.json`) | 8 | GunAI_QTE_Zhou_Damage |
| AISheep_Gun_Skill1 (`a55062f26bd3bc5e.json`) | 7 | GunAI_Skill1_Damage |
| SheepAI_GunSkill2 (`1679eff4505c555f.json`) | 12 | GunAI_Skill2_Damage |
| SheepAI_GunSkill3 (`1f9097f44de95bcc.json`) | 12 | **GunAI_Skill1_Damage** |
| SheepBranch (`18fed640ec318f5e.json`) | 12 | Branch1_Damage |
| Oneiroi_Branch5 (`e0da48d8fa093ffa.json`) | 12 | Branch5_Damage |

GunSkill3 explicitly reuses Skill1's packet and range rather than a similarly named Skill3 damage row. Each listed container also includes a separate hit-back effect. QTE_Guang and QTE_Zhou share DamageRange_SheepAI_Gun_QTE_Guang but select different damage classes; a shared range does not merge those packets. DefaultDisappearTime is 2 for the three AISheep entries, 0.5 for GunSkill2/3 and 0.75 for the two Branch entries. These fields do not establish summon attack cadence or real projectile lifetime. The other two reached actors, OneiroiMelee1/2, omit an explicit damage-function array; caller-supplied/inherited containers remain possible. Native leader/source attribution, summon dispatch, recipient deduplication, destruction and pending-delivery rules remain open.

### Branch Moon spending and lamb-event caller

Initial warning-free **GA_Oneiroi_Melee#/27/Properties/ConsumeSections** maps **Branch=20, Branch33=20, Branch5=10**. Its **TriggerJumpSectionImpl** (`#/26` → `/24`, 38..1161; ) sends unlisted sections directly to the montage parent. For a listed section it obtains the owning player's active OneiroiLogicObj. **IsInUltimateState()** bypasses this particular Moon check/write and requests the selected section; otherwise **MoonValue >= mapped cost** is required, then **AddMoonValue(-cost)** is requested before the parent jump. Insufficient Moon or failed logic lookup requests **Melee11** instead. A failed owning-player cast returns without that fallback. Exact equality is accepted: outside Ultimate, supplied Moon 20 admits Branch and requests -20, while 19 falls back; Branch5 with 10 requests -10. This resolves a per-section source request, separate from the 30-point Dream threshold, passive Moon gains and continuing Dream drain. Native setter/clamp, mutation success, section reentry and Ultimate clock remain open; a bypass here is not proof of globally cost-free Ultimate actions.

Its **OnReceiveEvent** (`#/25`) calls the montage parent, obtains the same active logic object from the owning player, converts ContainerTag to its name and calls **SpawnLambTriggerSkill(tag name,true)** on every reached valid path, without a Blueprint whitelist. This locates an actual lamb trigger caller; it is not a spawn on every admitted Normal input or proof that all tag names select an AI attack. Native tag routing, duplicate suppression, summon availability/attack cadence and recipient attribution remain with that named method.

The separate warning-free **GA_Oneiroi_Skill:TriggerJumpSectionImpl** (`#/18` → `/14`) first calls its montage parent, obtains the owning player's active OneiroiLogicObj, and only for exact section **Transform** requests **Buff_Oneiroi_Skill_CantChangePlayer** followed by **TransformPlayerIntoLamb()**. That carrier's `/1` is HasDuration **0.6**, target-aggregated, limit one, granting **State.Property.CantChangePlayer**. Skill OnReceiveEvent (`#/17`) has the same tag-name-to-SpawnLambTriggerSkill caller as Melee above. The reached Skill end only calls the parent; no explicit inverse transformation/removal is supplied by that override. This locates a transition and switch-lock request, not a measured 0.6-second lock or complete lamb restoration policy. Native transformation, tag enforcement/clock, parent cleanup and queued attacks remain open.
### Damage-trigger caller joins

Read the configuration tuples using the [shared field order and scheduler limits](../../shared/action-timing.md#damage-trigger-actor-configuration-recovered-october-18).

| Caller subobject / event suffix | DamageTriggerConfigID | Configuration tuple | Selected damage effect class(es) |
| --- | --- | --- | --- |
| GA_Oneiroi_Melee#/28; Branch.3 | PlayerOneiroiBranchSyringe | (0.0, 0.42, 0.0, 1.1, 1, true) | GE_Player_Oneiroi_Branch2_Damage |
| GA_Oneiroi_Melee#/28; Branch.3 | PlayerOneiroiBranchTrumpet | (0.0, 0.3, 0.0, 1.1, 1, true) | GE_Player_Oneiroi_Branch3_Damage |
| GA_Oneiroi_Melee#/29; Melee.3 | PlayerOneiroiMelee3 | (0.0, 0.2, 0.1, 1.1, 8, true) | GE_Player_Oneiroi_Melee3_Damage |
| GA_Oneiroi_Melee#/30; Branch.2 | PlayerOneiroiBranchSyringe | (0.0, 0.42, 0.0, 1.1, 1, true) | GE_Player_Oneiroi_Branch2_Damage |
| GA_Oneiroi_Skill#/20; Skill.1 | PlayerOneiroiSkill | (0.0, 0.0, 0.0, 1.0, 1, true) | GE_Player_Oneiroi_Skill_Damage |
| GA_Oneiroi_Skill#/21; Skill.4 | PlayerOneiroiSkillGunNew | (0.0, 1.2, 0.0, 1.5, 1, true) | GE_Player_Oneiroi_Skill_Gun_Damage |
| GA_Oneiroi_Skill#/22; Skill.2 | PlayerOneiroiSkillSyringe | (0.0, 0.0, 0.1, 1.1, 7, true) | GE_Player_Oneiroi_Skill_Syringe_Damage |
| GA_Oneiroi_Skill#/23; Skill.3 | PlayerOneiroiSkillTrumpet | (0.0, 0.0, 0.0, 1.1, 1, true) | GE_Player_Oneiroi_Skill_Trumpet_Damage |
| GA_TriggerSheep_Gun_Awaken2#/7; Branch.1 | PlayerOneiroiSkillGun | (0.0, 0.0, 0.0, 1.5, 1, true) | GE_Damage_sheep_gun_awaken2 |
| GA_TriggerSheep_Syringe_Awaken2#/7; Branch.1 | PlayerOneiroiSkillSyringe | (0.0, 0.0, 0.1, 1.1, 7, true) | GE_Damage_sheep_syringe_awaken2 |
| GA_TriggerSheep_Trumpet_Awaken2#/7; Branch.1 | PlayerOneiroiSkillTrumpet | (0.0, 0.0, 0.0, 1.1, 1, true) | GE_Damage_sheep_trumpet_awaken2 |

Branch.3 contains separate Syringe/Trumpet entries with delays 0.42/0.3; do not select both without the caller predicates. Skill Gun uses delay 1.2 with Skill_Gun_Damage and an Adler_Skill_Float control class. Syringe has period 0.1/cap 7. The three Awaken2 trigger abilities instead select GE_Damage_sheep_*_awaken2, so they must not be substituted for ordinary Skill packets merely because their actor configurations are shared.

### Lamb QTE subscription and extra-sheep carrier lifecycle

Saved expansion **BP_sheep_gun/syringe/trumpet** each has complete functions **#/3..6**. On BeginPlay they call Actor's parent, get a player leader and its active **OneiroiLogicObj**, and under **IsAuthorityRole(sheep)** subscribe their AutoGenFunc to **OnTriggerQTEAbility**. The callback checks **AICharacter == self**, looks up **QTEAbilities[ReactionCharacterElementType]**, and only on a successful lookup requests **self ASC.K2_GiveAbilityAndActivateOnce(selected class,0,-1)**. Located CDO prefixes map **COSMOS → GA_Sheep_{Gun,Syringe,Trumpet}_QTE_Guang** and **INCANTATION → ..._QTE_Zhou**. These are source enum identities, not a new mapping of legacy reaction names. The native event producer, element selection, effective granted level and actual attack/reaction admission remain open. All three actor files retain five unrelated object-read warnings; their inherited CDO tails are not accepted AI defaults.

BeginPlay separately checks the leader's **Buff_Oneiroi075_Level6_extra** and calls **leader.K2_ActivateGameEffectsWithClass(self, Buff_Oneiroi075_Level6_extra_sheep, BufferData(...))**. EndPlay calls **leader.K2_RemoveGameEffectsWithClass(extra_sheep,1,null)** and unregisters the QTE delegate from that leader's logic. There is no explicit authority predicate on these carrier add/remove branches. Preserve the receiver and self argument: the native activation API's recipient/source interpretation and whether that removal reverses the same grant are not recovered by assuming both calls act on one ASC.

The warning-free **extra_sheep#/1** is **Infinite**, AggregateByTarget, cap **3**, NeverRefresh/NeverReset, adding **DamageUpGeneralBase=0.15** and **CritBase=0.05** per the two matching figure rows, multiplier 1. The distinct **Level6_extra#/2** adds **CritDamageBase=0.25**, Infinite/target-cap 1, and on FINISH requests removal of extra_sheep with stack argument -1. These names concern the R6/Regression enhancement chain; they are not the separate ordinary A6 revival resource grant. Supplied one/three admitted stacks contribute **0.15/0.45** damage bonus and **0.05/0.15** crit chance within their respective additive zones, not a 1.15-per-stack independent multiplier. The three-stack cap does not prove three live lambs or a completed Regression lifecycle. Sources: `sheep-lifecycle-config.txt` and `DT_OneiroiEffectFigure`'s same-named rows.

### Lamb projectile target initialization and owner rewrite

The saved **BulletActor_AISheep_Gun_QTE_Guang/Zhou, BulletActor_SheepAI_GunSkill2/3, BulletActor_SheepBranch** and **BulletActor_Oneiroi_Branch5** each route **K2_CustomInitSpawnTrackActor#/4 → ExecuteUbergraph#/3**. An already valid GetTrackActor is retained. Otherwise they query **GetTargetsByTargetType(GetOwner(), Target Type, HitResults)** and, if the array is nonempty, select **HitResults[0].HitActor** for SetProjectileTrackActor. They do not explicitly choose nearest, randomize among targets or revalidate that selected actor. The event's supplied LockTarget, TrackTargetType and random/lock booleans are stored but are not used by this override's selection. CDO Target Type resolves **LockRange_Oneiroi_Skill** in the repaired exports; its warning-free range object supplies dimensions but no Blueprint recipient-selection implementation. The native query's ordering and fallback/empty behavior remain open.

For **GunSkill2/3, SheepBranch and Oneiroi_Branch5**, BeginPlay calls Actor's parent and tries GetOwner as an ability character. If that fails, it tries **GetOwner().GetOwner()**, and on success explicitly **SetOwner(that ability character)**. The reached path then assigns **ProjectileMovement.MaxSpeed=RandomFloatInRange(1200,2400)** and **InitialSpeed=MaxSpeed**. This recovers one owner rewrite and speed input, not guaranteed leader/instigator/stat inheritance or a travel duration. The [earlier projectile repair](#summoned-gun-projectile-packet-identity) left these function streams unchanged and resolved their original read errors. Recipient, source attribution and pending-delivery policy still require native consumers.

The warning-free **DamageRange_Sheep_FindTarget:K2_CheckCanSelectTarget#/2** is a separate, **unbound** candidate in the selected bundles: with a valid monster owner/player leader, an existing leader attack target restricts TargetingActor to that object; no valid attack target returns true. Failed casts leave its unassigned return path. No external caller was found, so this function is not substituted for LockRange_Oneiroi_Skill or treated as a proven rule for every lamb. Likewise **Con_Oneiroi_KillSelf#/2**, bound by **Buff_Oneiroi_KillSelf#/3**, explicitly accepts TargetActor cast to player, not every sheep by name; its copied Mint curve literal is unused. The carrier names **CurrentHPDamageExecution** with additive Source/snapshot SkillCoefficientMult=10. Its native execution, effective duration/default and actual producer remain unresolved; this does not prove a lamb death timer or revive rule.

### Branch/Awaken2 pre-delay and healing request

Warning-free **GA_Oneiroi_TriggerGEBase#/1..3** waits **FirstDelay > 0** before invoking the [shared trigger dispatcher](../../shared/action-timing.md#reached-trigger-ability-dispatcher-recovered-october-18); nonpositive FirstDelay invokes it directly. Actual children configure **Branch=0.25**, **Gun_Awaken2=1.2**, **Syringe_Awaken2=0.3**, **Trumpet_Awaken2=0.55**, with each separately declaring DelayExecContainer=0.5 and DelayEndAbility=0.1. They inherit the parent's explicit FirstExecute=true: the 0.5 loop wait is not another automatic pre-delay on the first tag. Native task clocks/admission and cancellation remain separate, so these sums are not measured combat timestamps.

Each Awaken2 child's **#/7** spawns **DamageActor_OneiroiAwaken2** with its own already joined Gun/Syringe/Trumpet damage container. That actor's **ReceiveBeginPlay#/3 → ExecuteUbergraph#/2**, 10..263, gets its owner as player and requests **owner.K2_ActivateGameEffectsWithClass(self, Buff_Oneiroi_Skill_Awaken2, BufferData(...))**. The warning-free carrier (`#/2`) binds **CustomReplyHealthExecution**, additive Source/snapshot **SkillCoefficient**, to the already recovered **Oneiroi_Awaken2_Treat** helper (current instigator ATK × Skill-level curve, with its Level 3 branch). It has HasDuration=0.1, Period=1 and target-cap 1. This locates a spawn-triggered healing request alongside the attack, not a successful-hit requirement, guaranteed same-recipient heal or a one-second healing cadence. Native executor/recipient propagation and immediate-period ordering remain open. The actor has one inherited read warning; the reached function is complete. Sources: `remaining-action-target-config.txt` and `remaining-action-target-callers.txt`.

### Dream periodic damage, healing and A1 cue consumers

Warning-free **Buff_Oneiroi_UltraSkill_Damage#/2** declares HasDuration **13**, period **1**, no immediate periodic execution, and **GameplayCue.Display.Oneiroi.UltraSkillDamage**. Newly read **GC_Oneiroi_UltraSkill_Damage:OnWhileActiveEvent#/5 → ExecuteUbergraph#/1** requires MyTarget player, **IsMMO_Server OR IsHybridMode_Client**, active OneiroiLogicObj and **IsInDreamState**; it binds **OnEndDreamState** and caches that player. **OnExecuteEvent#/3** repeats the target/mode/logic/Dream checks, then with valid cached player/mode calls GetTargetsByTargetType using **Target Type** and iterates its **HitResults**, not OutActors. For each HitActor castable to AbilityCharacter it queries the cached player's **GA_Oneiroi_UltraSkill** level and requests **GE_Player_Oneiroi_UltraSkill1_Damage on that actor attributed to the cached player**, stack 0/strength1. The derived CDO **#/6** supplies **DamageRange_Oneiroi_UltraSkill**, whose independently warning-free CDO **#/1** is SphereRadius 2000/MaxCount 20. No deduplication appears in the loop; a HitResults limit is not proof of twenty unique or actually hit targets. The native cue registration and periodic OnExecute dispatch still own actual ticks/clock, so duration 13/period 1 is not a confirmed thirteen-hit train.

OnExecute with a reached non-Dream state instead requests removal of all **UltraSkill_Damage** from MyTarget. The bound **GC_Oneiroi_UltraSkill_Damage_AutoGenFunc#/2** acts only when callback **bInDream=false**: it obtains the cached player's active logic, requests the same removal and unsubscribes from OnEndDreamState. **OnRemoveEvent#/4** itself reaches an empty branch; do not invent unconditional delegate cleanup on every removal reason. These located requests narrow Dream-end behavior without recovering native Dream/Moon transitions or pending-tick cancellation.

The already located **UltraSkill_Treat_Period#/2** names **GameplayCue.Display.Oneiroi.SkillTick**. **GC_Oneiroi_SkillTick:OnExecuteEvent#/2 → /1** requires MyTarget player, **IsHybridMode_Client OR IsMMO_Server**, and active logic. With **GetMoonValue()<=0** it requests **UltraSkill_Treat_Period removal twice**; both statements name the same class, not one heal carrier and one damage carrier. With positive Moon it instead requests **Buff_Oneiroi_UltraSkill_RealTreat on that player**, with the cue actor as source object argument. The native healing context/capture/recipient propagation remains separate from the already located current-ATK TreatPeriod calculator. This graph reads Moon without a visible deduction; it does not establish one resource spend per heal or team healing on every tick.

**Buff_Oneiroi075_Level1#/1** names GameplayCue.Display.Oneiroi.Level 1. **GC_Oneiroi_Level1:OnExecuteEvent#/2 → /1** requires a player MyTarget with **GetMainCharacterID()==1075 AND NOT GetIsControlledCharacter()**, then requests **Buff_Oneiroi075_Level1_Moon** on that same player. The graph has no numeric Moon mutation or additional marker test. The selected Moon carrier **#/2** is OnlyServer, HasDuration **0.45**, target-cap 1, NeverRefresh/NeverReset, with an GlobalGameplayEffectComponent, CheckSourceDeath=false. This is a located conditional carrier request, not a proved amount/recipient list or 0.45-second regeneration cadence. These cue graphs are complete; the subsequent HaloBuffActor recovery rereads all three CDOs without their initial tail warnings and confirms their exact matching configured cue tags. Sources: `cue-iroi-tag-callers.txt`, `iroi-a1-moon-carrier.txt` and `roster-cue-extraction.json`. Native clocks, live registration, resource settlement and cancellation return conditions remain open.
