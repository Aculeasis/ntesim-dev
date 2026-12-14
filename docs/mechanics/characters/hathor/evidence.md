# Hathor — client evidence

[Combat reference](action-damage.md) · [Evidence and version limits](../../shared/evidence-applicability.md)

The original data comes from the Global snapshot of 2026-10-04.

## Provenance

- Model and checks: [`reviews/q10-game-action-binding/hathor-action-binding-model.json`](../../../../reviews/q10-game-action-binding/hathor-action-binding-model.json).
- Owner supplements: [owning Rust checks](../../../../crates/content/src/simulation/tests/hathor_actions.rs), [`hathor-normal-chain.json`](../../../../reviews/q10-game-action-binding/hathor-normal-chain.json), [`hathor-skill-burst-packets.json`](../../../../reviews/q10-game-action-binding/hathor-skill-burst-packets.json).
- Frozen inputs: `data/extracted/guide_hathor.json`, `data/extracted/neverness_hathor.json`, [consumed typed damage rows](../../../../crates/data/src/native_damage/hathor.rs) (original `DT_SkillDamageData` export is cache-only), `1025AwakenEffect` (cache-only awakening source), [`hathor/parameters.rs`](../../../../crates/content/src/characters/hathor/parameters.rs) (consumed typed parameters; original `DT_HathorEffectFigure` evidence is cache-only).

## Installed client audit

The 2026-11-30 extraction matched all 29 consumed Hathor `DT_SkillDamageData`
rows against the Rust talent arrays, ability bindings, elements, source
categories, `ChargeAdd`, `HeterochromeAdd`, `UnbalValue` and fixed crit values.
The installed cooldown and cost tables confirm Skill 16 s, Burst 15 s and 100
Ultimate Energy. `DT_SkillTeamChargeRelationData` gives the same 0.6 team
coefficient for every Lakshana recipient element, including Lakshana itself.
The shared Energy and Cycle models count a connected causal packet once.
The Break oracle checks each recipient's gauge independently in a multi-target
Normal chain.

`1025AwakenEffect` and `Hathor_SkillDes` confirm that Lost Wings applies to
the recipient of a hit. `Con_TargetNotBoss` negates the Boss check on
`TargetActor` and `DT_HathorEffectFigure` supplies the .15 magnitude. This
replaces the simulator's earlier bonus based on the number of living non-Boss
dummies. The same check now applies to caller-timed and clocked packets.

`DT_CharacterAbilityConfig` confirms Delay Warning at breakthrough 2,
Efficiency Boost at breakthrough 4, and Excellent Rating Lock as an intrinsic
trait. `DT_HathorEffectFigure` retains 5 Ultimate Energy per Power stack,
5-second Gaze and GazeEx, +15% base ATK per Power at Emergency entry,
+100% base DEF for Cyclone, +25 percentage points of CR for A4, +1% damage
per earned Power for A5, +30% CRIT DMG for A6 and 10% DEF ignore for R6.
The duration graph retains the 8-second nonhybrid branch and the 5-second
hybrid curve. Real action windows still depend on the selected clock model.

The installed montages retain the held Skill actor-spawn notify, the ten
PowerEnd damage notifies, the 7/3/2 Cyclone damage notifies and the first two
Cyclone stages' A4 request notifies. The Burst collision window retains its
0.4-second period, followed by the separate landing notify. These markers
support the packet bindings. The collision scheduler's first-tick convention,
the live cancel windows and A4's eligibility on a miss or zero-HP-loss contact
still need native observation. The simulator requires positive HP loss for A4
and then waits for the stage's success marker.

The installed client still ships the 1.5 ATK `GuangXiangFive_Damage` row.
Gaze and GazeEx each request `Buff_HathorAnger_Gaze_GuangXiang` on application.
Its gate checks for ordinary Remora on the target and Delay Warning on the
instigator. The reached carrier grants a tag. The audited chain establishes
neither a damage invocation nor a separate resource grant, so the simulator
does not schedule an extra packet from that row.

## Client assets and event bindings

Source notation below names an asset stem and JSON export ordinal (`#/N/Properties` or a named Function's `ScriptBytecode`). Installed source reports PC_140 / logic 566459. Description references: [Reference guide](https://neverness.app) and [Neverness](https://neverness.app/characters/hathor). Specific current-page comparisons are identified in the findings below.

### Alternate actions and packet inputs

The existing `DT_SkillDamageData` rows establish native coefficients at talent levels 1 / 8 / 9, categories, and resource channels for Hathor (`GA_Hathor_*`):

| Action / damage row (`GE_Player_Hathor_` prefix) | Native category | Coefficient at levels 1 / 8 / 9 | ChargeAdd / HeterochromeAdd / UnbalValue |
| --- | --- | --- | --- |
| Normal chain `Melee1_Damage` .. `Melee5_1_Damage` | A | 0.133–1.099 / 0.228–1.883 / 0.246–2.034 | 0.664–5.505 / 1.105–9.159 / 0.134–1.111 per hit |
| Branch `Branch_Damage` | A | 2.400 / 4.113 / 4.442 | 12.000 / 20.000 / 2.400 |
| Plunge `AirAttack_Damage` | X | 1.250 / 2.142 / 2.314 | 6.300 / 10.400 / 1.300 |
| Critical Riposte `PerfectEvadeAttack_Damage` | Z | 0.680 / 1.165 / 1.259 | 1.717 / 2.851 / 0.859 |
| Critical Riposte `PerfectEvadeAttack1_Damage` | Z | 1.300 / 2.228 / 2.406 | 3.283 / 5.449 / 1.641 |
| Support `QTE1_Damage` | H | 0.639 / 1.095 / 1.183 | 2.620 / 0.000 / 0.799 |
| Support `QTE2_Damage` | H | 1.361 / 2.333 / 2.519 | 5.580 / 0.000 / 1.701 |
| Skill unheld `Skill1_Damage` (x2) | E | 1.000 / 1.714 / 1.851 | 2.833 / 4.733 / 0.567 |
| Skill unheld `Skill11_Damage` (x1) | E | 1.000 / 1.714 / 1.851 | 2.833 / 4.733 / 0.567 |
| Skill variants `Skill1Power`, `Skill2`..`Skill4` | E | 0.102–1.225 / 0.175–2.099 / 0.189–2.267 | 0.250–2.995 / 0.416–4.995 / 0.050–0.596 per hit |
| Cyclone Strike / Skill2 `Skill5`..`Skill10_Damage` | E | 0.429–3.531 / 0.735–6.052 / 0.794–6.536 | 1.271–5.585 / 2.129–9.308 / 0.257–1.091 per hit |
| Burst `UltraSkill1_Damage` (x2) | Q | 0.962 / 1.649 / 1.781 | 0.000 / 0.000 / 0.206 |
| Burst `UltraSkill2_Damage` (x1) | Q | 5.076 / 8.699 / 9.395 | 0.000 / 0.000 / 1.088 |
| Special / Reaction `GuangXiangFive_Damage` | P | 1.500 / 1.500 / 1.500 | 0.000 / 0.000 / 0.000 |

Critical Riposte uses GAName `GA_Hathor_PerfectEvade`, Support QTE uses `GA_Hathor_QTE`. All damage rows deal LAKSHANA damage. Skill delivers 2x `Skill1_Damage` plus 1x `Skill11_Damage`. Burst delivers 2x `UltraSkill1_Damage` plus 1x `UltraSkill2_Damage` and activates Emergency Delivery (+15% ATK, 5 s). Cyclone Strike (`GA_Hathor_Skill2`) delivers multi-hit sequences (`Skill5` through `Skill10`) spending Express Delivery Power.

### Passives and reaction enhancements

- **Passive 1 (Breakthrough 2):** `GA_Hathor_Passive_1` binds `Buff_Hathor025_Passive1`. `DT_ReactionExtendDataTable` row 1025 binds `ReactionAbilityID=GA_Hathor_Passive_1` with `Buff_Reaction_3_new_1025` (Lakshana / Reaction 3 enhancement).
- **Passive 2 (Breakthrough 4):** `GA_Hathor_Passive_2` binds `Buff_Hathor025_Passive2`.

### Awakenings

Source descriptions and selected IDs: `1025AwakenEffect#/rows/1025/AwakenEffectStructList`. These summaries describe configured effects; delivered trigger, recipient and clock rules require the consumers identified below.

- **A1:** Holding the Redirect Skill button for the first time in battle grants 6 stacks of Express Delivery Power (`Buff_HathorAngerStack_SkillAddOnce`).
- **A2:** Grants Hathor Express Delivery Power when Excellent Rating Lock and Five-Star Tracking naturally expire (`Buff_HathorAngerStack_GazeEndAdd`, `Buff_HathorAngerStack_GazeExEndAdd`).
- **A3:** Hathor deals 15% increased damage to non-Boss targets.
- **A4:** Increases the Crit Chance of the next Cyclone Strike by 25% each time Cyclone Strike is successfully cast while in Emergency Delivery state. Cleared when state ends.
- **A5:** Increases damage against targets by 1% for every stack of Express Delivery Power gained (up to 15%); removed on combat exit.
- **A6:** Increases Crit DMG by 30% while in Emergency Delivery state.
- **Resonance 3:** Increases the skill level of Rapid Delivery (Normal), Aerial Command (Skill), and Rider Express (Burst) by +1.
- **Resonance 6:** Ignores 10% of target DEF (`TargetDefIgnore = 0.10`) while in Emergency Delivery state.

### Recovered Power predicates and stamina boundaries

The initial bundle's `JumpSection_Con_Hathor_Skill2_2_Check:CanApplyEffect` (`#/1/ScriptBytecode`, statements 121/203/277/311) reads the mesh owner's ASC and accepts **`Buff_HathorAngerStack` count >= 2 AND `Buff_HathorAngerActive` present**. `JumpSection_Con_Hathor_Skill2_3_Check` uses threshold **3**. The later caller pass locates them in the saved **Hathor_Skill2_1/2** notify objects (`#/18`); those animation exports retain unrelated notify-read errors. Native jump priority, consumption and ordering against the active carrier remain necessary for a complete Cyclone sequence. Source: `hathor-condition-callers.txt`.

`Calc_Hathor_AngerActiveAtkUp:CustomCalculateBaseMagnitude` (`#/2`, statements 0..379) evaluates `DT_HathorEffectFigure:Buff_HathorAngerActive_AtkUp` at coordinate zero and multiplies it by `max(owner ASC Buff_HathorAngerStack count, 0)` on successful curve lookup. The expansion's `Calc_Hathor_AddQEnergy` instead reads the **instigator's** `Buff_Hathor025_AddQEnergy_CheckStack` and multiplies by `Buff_Hathor025_AddQEnergy` at coordinate zero. Neither helper consumes stacks. Do not conflate their owners or invent read/consume ordering; failed paths are not inferred grants.

`JumpSection_Con_NoStrength:CanJumpSection` (`#/1`, statements 214/293) compares player-state Strength **<= 10**, with explicit true when player state is invalid. `GA_Hathor_Melee` references it from its two AirAttack-end checks (`#/18`, `#/19`). Separately, its `K2_CanActivateAbility` (`#/7`, statements 234..537) returns `NOT(IsFalling AND Strength <= 0)` on valid player state; invalid player state uses `IsSummonPlayerCharacter`. These are distinct stop/admission predicates, not a universal ten-point action cost. The selected [AirAttack model](transitions.md#airattack) binds cost/recovery and parent admission as disclosed policies; measured native timing remains native workflow. The cited objects have no decode warnings.

### A5 accumulated damage-bonus magnitude

`Buff_Hathor_DmgUpLevel5#/1/Properties/CustomApplicationModifierInfos` binds additive **DamageUpGeneralBase** to `Calc_Hathor_DmgUpLevel5`. Its warning-free function (`#/2`, statements 0..406) returns `max(instigator count of Buff_Hathor_DmgUpLevel5_CheckStack,0) * Buff_Hathor_DmgUpLevel5`, with the figure row constant **0.01** at coordinate 0. The count carrier (`#/1`) is Infinite, AggregateByTarget, **StackLimitCount=15**; `/2` requires `Con_IsServerOrStandalone`. Supplied counts 0/10/15 yield 0/0.10/0.15 additive damage bonus. The calculator has no separate clamp or stack mutation, so a hypothetical count 16 returns 0.16 even though the configured count carrier caps at 15. Native per-hit additions, reset/death/switch handling and modifier capture remain open; serialization does not itself prove all 15 stacks arrive in a rotation.

### Passive description coverage, reviewed October 18

Saved description source: `guide_hathor.json`, `skills[4..5]` (the saved extractor labels these passive records as Support Skill). These are description-level constraints, not recovered native callbacks.

Delay Warning describes Remora duration extended to 12 s and Crit Rate +10% against Remora targets. Efficiency Boost describes one Express Delivery Power stack after defeating a target. Native reaction refresh, target-condition evaluation, kill attribution, off-field generation and Power ledger are separate from the already located hold selectors and A5 magnitude.

### Kill-to-Power request and state gate

`Buff_Hathor025_Passive2#/1/Properties/BuffEventEffectData/0` requests `Buff_HathorAngerStack` on **KILL**, BySelf=true, TargetTrigger=false, with StackCount=-1. The count carrier (`#/2`) is Infinite, AggregateByTarget and capped at **6**; its BEGIN/FINISH request addition/removal of `Buff_Hathor_AddSkill2`. The serialized magnitude 10 does not make an Infinite carrier expire after ten seconds, and -1 does not by itself establish one settled stack.

Its `/3` requires `Con_Hathor_AngerStack` and `Con_IsServerOrStandalone`. The former's warning-free function (`#/2`) casts TargetActor to Character and returns **NOT Has(Buff_HathorAngerActive)** on that valid path. This is a located Emergency Delivery exclusion on the requested count carrier; a generic kill callback cannot automatically add Power during that state. Native count grant convention, cap overflow, kill attribution and delivery/reset ordering remain open.

### Emergency Delivery duration mode split

Initial `Buff_HathorAngerActive` and `Buff_HathorAngerActive_AtkUp`, both `#/1/Properties/DurationMagnitude`, select `Calc_Hathor_AngerActiveDuration`. Its warning-free `#/2` function asks **IsHybridMode(OwnerActor)**: true evaluates `Buff_HathorAngerActive_Duration=5` at coordinate 0; false explicitly returns **8**. These are distinct configured mode paths, not interchangeable five/eight-second measurements. Actual mode selection, clock and pending-state removal remain with the native lifecycle; no mode is selected for the simulator by this research.

### Cyclone spending and held-Normal lock requests

Initial warning-free **GA_Hathor_Skill2:K2_CanActivateAbility** (`#/5`) checks the owning player's ASC for **Buff_HathorAngerStack**. Its activation (`#/4` → `/3`, 572..627) calls the montage parent, then on server/standalone requests removal of **one stack**, with the owning ASC as source filter. Its **TriggerJumpSectionImpl** (`#/6` → `/3`, 548..567) calls the parent before the server/standalone branch requesting removal of **two stacks for Skill2_2** or **three for Skill2_3**, with null source filter for those later requests. Thus the source spending requests are 1 at activation and separate 2/3 at the named transitions; they are not each a one-Power cost. The threshold checks above are still evaluated against the native ledger, and reaching every transition is not established by summing these requests. Actual removal, refunds/interruption, source aggregation and callback order remain open.
**GA_Hathor_Melee#/9** → `/4`, 299..615 requests **Buff_CantUseSkillAndUltra** before the parent jump only for exact section **Branch**. **K2_OnEndAbility** (`#/8` → `/4`, 275..294 → 124..270) requests removal of all stacks after the parent end callback, without branching on cancellation. The carrier's `/2` is Infinite, target-aggregated, limit one, granting **State.Property.CantUseSkill** and **State.Property.CantUseUltSkill**. This locates the held-Normal lock and end-removal declaration. Native tag enforcement, child section exits, delivered cleanup and the earliest legal next Skill/Burst input are still missing; it does not establish a fixed cancel timestamp.

### Held-Skill timer, growth stages and end callback

Initial **DamageActor_HathorSkill1Power#/5 → ExecuteUbergraph#/2**, 1209..1318, validates its owner player and registers **AsyncTaskSetTimer(self,null,0.25,true,false,-1,true)**, binding its timer callback and the player's **OnAbilityEndEvent**. The timer callback (`#/4` → `/2`, 942 → 15) asks whether the player's **current montage contains a section named Power or PowerLoop**. It does not ask whether the current section is one of those names. If neither exists it requests actor destruction at 927. Crucially, both branches then pop to the previously pushed **225** continuation: the false branch does not simply return after destruction. The continuation selects **DamageRange_Hathor_Skill1Power1** at GetSpanLifeTimeSinceCreation(true) **<1.5**,**...Power 2** at **1.5≤age<3**, or**...Power 3** at **age≥3**. Exact boundary samples 1.5 and 3 therefore select stages 2 and 3; native destruction/application ordering determines whether the last request can settle.

Each reached callback obtains the owner's **GA_Hathor_Skill** level by CharacterItemNetID, constructs/applies a container using the selected range and CDO's **GE_Player_Hathor_Skill1Power_Damage, Buff_HathorAnger_GazeEx and Buff_HathorAnger_Gaze_Menu**. These locate the held-action requests feeding Gaze rather than relying only on the buff's completion events. The AbilityEnd callback (`#/3` → `/2`, 1366..1447) destroys the actor only when the ended ability's exact class equals **GA_Hathor_Skill**; ReceiveDestroyed ends the timer task. Native task clock/first callback, age scaling, per-target application, Gaze acceptance and pending-hit cleanup remain open. The named CDO fields are reached and functions decode completely; the actor CDO retains an inherited-field read warning. Source: `field-source-config.txt`.

### Damage-trigger caller joins

Read the configuration tuples using the [shared field order and scheduler limits](../../shared/action-timing.md#damage-trigger-actor-configuration-recovered-october-18).

| Caller subobject / event suffix | DamageTriggerConfigID | Configuration tuple | Selected damage effect class(es) |
| --- | --- | --- | --- |
| GA_Hathor_Skill#/10; Skill.6 | PlayerHathorSkill1Power | (0.0, 0.0, 0.5, 5.0, 0, true) | no explicit damage class |

Skill.6 binds PlayerHathorSkill1Power with Period=0.5, duration=5, MaxTriggerCount=0 and an empty target/GE payload. This does not add another 0.5-period damage train to the separately recovered held-Skill actor's manual 0.25 timer. The subclass callback and native actor scheduler are different source routes.

### Gaze consumption and Anger-generation predicates

The warning-free shared **Condition/Player/Hathor** graphs are **side-effecting application requirements**, not merely names for native resource calls. **Con_Hathor_GazeAddAnger#/2**, bound by **Buff_HathorAngerStack_GazeAdd#/2**, requires TargetActor and InstigatorActor ability-character casts, a valid **TargetActor.GetAttackTarget()**, and equality of that attack target's **GetHTPlayerState()** with the Instigator's player state. On this path it requests removal of **all Buff_HathorAnger_Gaze** from TargetActor, then **Instigator.K2_ActivateGameEffectsWithClass(self,Buff_HathorAngerStack,BufferData(...))**, and returns true. It does not compare the two character objects directly or query current damage instigator.

**Con_Hathor_GazeExAddAnger#/2** has the analogous attack-target/player-state gate, removes **GazeEx**, then passes **nStackCount=trunc(Hathor_GazeExAddAnger)=3** to the AngerStack request after a successful coordinate-zero curve lookup. **Con_Hathor_GazeExHitAddAnger#/2** instead checks **TargetActor ASC.LastDamageInstigator** for validity and equality of its player state with Instigator's; it removes GazeEx and requests the same three-stack input. These are distinct attack-initiation and last-damage source routes, not a single guarantee of Anger on every team hit. Failed casts/lookups leave their unassigned return paths; native context, request success, removal/completion ordering and concurrent callbacks still matter.

The already recorded **Gaze/GazeEx#/2** event entries actually name these Add/Hit requirement carriers: GazeAdd and GazeExAdd at **SKILL_BEGIN**, GazeExHitAdd at **SKILL_AFTER_HIT**, with **UseSourceObject=true**. GazeEx BEGIN removes Gaze and Gaze_Stack; Gaze BEGIN removes Gaze_Stack. Their separate A2 EndAdd/natural-completion chain above must not be merged with these successful attack/hit consumption paths. Native callback classification/deduplication still decides whether the requested Gaze removal invokes a completion reward.

The destination's already recorded no-AngerActive gate and cap apply independently: a located generation request is not proof that stacks increase during Emergency Delivery. **Con_Hathor_AddSkill2#/2** instead requires **both AngerActive and AngerStack** on TargetActor and gates the [configured Skill2 grant](action-damage.md#configured-alternate-skill-grant). AngerStack and AngerActive each request this grant carrier on BEGIN and remove it on FINISH; AngerActive additionally requests self-removal on CHANGE_ROLE_OUT. Native stack arithmetic, grant arbitration, effective level, in-progress Skill2 cleanup and resource clocks remain open.

### First-Skill, Riposte and Skill2 conditional consumers

The upstream A1 request is now located: **GA_Hathor_Skill#/9** requests the already documented **SkillAddOnce** carrier on owner at **Skill.6**, while **Skill.5** requests **Skill1ShortAdd**, whose BEGIN requests two Anger stacks. These are distinct source event/payload routes, not proof that every Skill input gives six stacks or of the native peace/battle classification and successful settlement. Source pointers are `EffectContainerMap/5` and `/4`, respectively.

Both **PerfectEvadeAttack_Damage** and **PerfectEvadeAttack1_Damage**, **#/2**, bind **Con_Hathor_EvadeAtkAddAnger#/2**. It requests **AngerStack_EvadeAtkAdd** on a successful Instigator character cast and explicitly returns true even on its failed-cast path. The intermediate carrier (`#/1`) has duration input **5**, target-cap 1, NeverRefresh/NeverReset and a BEGIN AngerStack request. This locates a requested Riposte reward and exclusion carrier; it is not evidence that querying the damage predicate always delivers another reward or that every proc settles before a subsequent hit.

The independently recovered **Con_Hathor_AngerActive_AtkUp_Del#/2**, bound at the like-named removal carrier's **#/2**, returns true without directly removing ATK only when Instigator's current montage resolves to a valid ability whose **class display name exactly equals GA_Hathor_Skill2_C**. Otherwise, after a successful character cast, it requests removal of all **AngerActive_AtkUp** and returns false. AngerActive FINISH requests this helper; the admitted helper's **#/1** has HasDuration **2** and requests ATK removal on **FINISH**, and separately on **MONTAGE_SKILL_FINISH** with **CheckTriggerObjectName=GA_Hathor_Skill2**. This locates conditional retention and two subsequent cleanup requests, not an unconditional lingering ATK buff or a proved two-second real-time extension. Native montage-instance lookup, event delivery and clock remain open.

**Skill2CritUp#/1** adds **CritBase=0.25** under **Limit_Hathor_Skill2CritUp#/1**, which checks the gameplay-effect **class's asset tags** for **Ability.Player.Hathor.Skill2**. Carrier admission separately requires Instigator **Level 4**, despite the helper's Skill2 name; **GA_Hathor_Skill2#/7/EffectContainerMap/6**, **Skill.1 → UseOwner**, supplies its actual request. The carrier's target cap **10** does not establish ten admitted bonus stacks. AngerActive's two conditional modifiers separately add **CritDamageBase=0.30** with Instigator Level 6 and **DefIgnore=0.10** with Instigator Level6_extra; these are different stat zones and markers.

The separate Normal Branch check (`GA_Hathor_Melee#/20 → JumpSection_Con_Hathor_Branch_Check#/1`) returns **NOT target.IsInFloatingEffect(0)** for a valid ability target, explicit true on failed target cast. This differs from the already recorded Skill2 stage-count checks and does not prove successful native jump priority, final spending or real cancel windows.

All cited effect/condition exports are warning-free; animation warnings are scoped above. Source projections: `hathor-gaze-end-functions.txt`, `hathor-condition-callers.txt`, `hathor-gaze-carriers.txt`, `hathor-gaze-consumer-carriers.txt`, `hathor-resource-producer-callers.txt` and `ninth-trigger-config.txt`; the scalar rows are in **DT_HathorEffectFigure**. The full roster/shared function catalog, rather than the earlier name-filtered survey, now supplies the remaining candidate list.

### Anger stack listeners and Gaze cleanup

The warning-free repaired **GC_Hathor_BasePas** is joined from **Buff_Hathor_BasePas#/1** by `GameplayCue.Display.Hathor.BasePas`. **OnWhileActiveEvent#/4 → graph#/1:1180** requires MyTarget to be a player and **IsServerOrStandalone**, caches that player and subscribes to **Buff_HathorAngerStack** stack changes. Callback **#/2 → 165** computes **delta = NewStackCount - OldStackCount** and acts only for delta > 0. It first requests **Buff_Hathor025_AddQEnergy_CheckStack** on the cached player with nStackCount=delta, then **Buff_Hathor025_AddQEnergy** on the same player with default BufferData (level 1/stack 0/strength1). No initial stack synchronization is present. OnRemove validates and ends its saved task.

The CheckStack carrier (`#/2`) has **HasDuration 1**, target cap **6**, OnlyServer and **BuffAddToAddQueue=false**. The energy carrier (`#/2`) names **ChargeExecution**, with Source/snapshot additive **PParameter1** from the previously recovered **Calc_Hathor_AddQEnergy**: instigator CheckStack count × **DT_HathorEffectFigure:Buff_Hathor025_AddQEnergy=5**. Thus a captured count of 2 supplies input **10**. The callback does not explicitly clear the earlier checker, so two closely spaced positive changes cannot be assumed to grant exactly five Charge per newly added Anger stack: native stacking/refresh, capture/context and successful Charge settlement remain necessary. Omitted DurationPolicy on the energy carrier is not inferred from its duration-magnitude field.

**GC_Hathor_Level5**, joined from **Buff_Hathor025_Level5#/1**, likewise subscribes on a server/standalone MyTarget player. Its positive-delta callback additionally requires that cached player currently have **Buff_Hathor_DmgUpLevel5**, then requests **DmgUpLevel5_CheckStack** with nStackCount=delta. This supplies the missing producer for the already recovered **max(count,0) × 0.01** general-damage modifier and target cap 15. It tracks positive Anger changes while that marker exists; the graph has no separate per-hit gate or initial synchronization. OnRemove calls the saved task's EndTask without a validity guard. Native stack settlement and re-entry remain open.

**GC_Hathor_GazeMenu**, joined from **Buff_HathorAnger_Gaze_Menu#/1**, subscribes to Gaze_Stack changes on MyTarget's ASC. NewStackCount <= 0 schedules **Delay 0.2**, then removes Gaze_Menu only if both Gaze and GazeEx are absent at that later check. Its separate death delegate is bound through **EffectContext instigator player's player state**. A death callback whose character is a player with **MainCharacterID=1025** requests removal of all Gaze, Gaze_Stack, GazeEx and Gaze_Menu on the cached target; no equality check to the original instigator is present. OnRemove ends a valid stack task, without an explicit death-delegate unsubscribe in the reached body. These are cleanup requests, not a recovered Power refund or clock rule.

Sources: `hathor-anger-energy-carriers.txt`, `roster-cue-halo-extraction.json` and `cue-carrier-joins.json`. The accepted Halo repair supplies the matching configured tags without the earlier inherited CDO warnings.
