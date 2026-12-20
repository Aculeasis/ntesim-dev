# Client evidence for Cycle reactions and Break

See [Cycle execution](cycles-and-break.md) for the selected rules and [target Break](content-break-model.md) for gauge settlement. The findings here describe the inspected data and graphs.

## Source inventory

| Source finding | Status and limit |
| --- | --- |
| Heartwrench serializes `AggregateBySource`, cap 10, duration 30 s, period 1 s, no immediate tick and `NeverReset` period | Decoded fields; native stack refresh/overflow/expiry and ownership remain unresolved |
| Matching local Scorch assets/reaction curve give period 0.99 s and duration 15 s | Serialized values; they do not prove native scheduler/clock cadence or application trigger |
| Pinned public calculator uses break cap divided by reset rate on its effective clock; `45/9=5s` supports a candidate recovery interval | External project model; under [ADR 0009](../../decisions/0009-anonymous-targets-and-typed-content.md), native monster catalogs are retired and [dummy targets](dummy-targets.md#break-and-incoming-damage) use an explicitly authored Break profile |

These facts do not authorize automatic reaction admission, universal fixture bases or arbitrary layer coefficients. Formula composition belongs to [damage/stat zones](damage-and-stat-zones.md); explicit fixture behavior belongs to [reaction/Break harness](reaction-and-break-harness.md). Missing decisions/conflicts belong to [cycle/Break questions](cycles-and-break.md).

The [shared reaction table](../../../crates/data/src/reaction_values.rs) stores unordered pairs and their default damage arrays. `Buff_Reaction_5_new_1036` shares the ordinary Scorch array. [Iroi's copied pistils](#copied-pistil-base-damage) use a separate row outside the shared JSON table.

## Reaction coefficients and effects

The six [reaction pairs](#reaction-result-classification) use `ReactionsEffectMaps`. English and Chinese `ST_ReactionDes` cover all six effects, Charge and Discord.

- `HTReactionEffectOne_0`, `Three_0` and `Four_0` give `ReactionCoeff_4 = 600` for Blossom, Scorch and Nova. Hexed and Stain have `ReactionCoeff_3 = 5` and `ReactionCoeff_4 = 900`. The ratio 900/5 agrees with the 180 in [the selected CI formula](damage-and-stat-zones.md#4-esper-cycle-effects). The fields alone leave the native equation and stat capture open.
- `HTReactionEffectOne_0.ChargeGEClass` selects `GE_Reaction_GuangLingXiang_Charge`. Its `ChargeExecution` overrides `PParameter1` with the 10-energy row. Duration is `1 × 0.8 s`, period is `1.5 × 0.8 s`, and the one-stack source aggregate has `NeverRefresh` and `NeverReset`. The separate `_ChargeCD` asset references Edgar's 30-second limit. Per-recipient cooldown and immediate grant remain [model choices](cycles-and-break.md#remora-and-charge).
- `HTReactionEffectSix_0` selects `Buff_Reaction_3_new`, a five-second control carrier with stack limit five. The English Remora description mentions shorter duration on repeated applications. Chinese describes faster recovery from the slow. Neither supplies a shorter Charge window, so the simulator refreshes a single eligibility deadline.
- Both Scorch and Nova configure `AnHunZhouConfigData.UnbalRatio = 0.15` alongside `ConfigUnbalValue = 1000` and coefficients 1, 0 and 10. These are Discord inputs with no verified native equation or mode selection. The [explicit target fraction](cycles-and-break.md#discord) still governs the gauge.

## Copied pistil base damage

`Buff_Reaction_1_New` requests `GA_Reaction_1_New`. Its `HTAbilitySpawnHTActor_0.SpawnActorsInfo.SpawnArray` entries 0 and 1 select `ActorReaction_1_Manager`. Entries 2 and 3 select `ActorReaction_1_Manager_1075` through conditions requiring Iroi's passive, alone or with Jiuyuan's. Their respective `DefaultDamageGE` fields select `GE_ActorReaction_1_Damage` and `GE_ActorReaction_1_1019_Damage`. Both have `State.Damage.Reaction` and zero `ChargeAdd`, `HeterochromeAdd` and `UnbalValue` in the associated damage rows. Mint's extension changes range only.

Use the copied effect's `DT_ReactionDamageData.ReactionDamageArray` with the parent snapshot. The English and Chinese `Oneiror_SkillDes.GA_Oneiroi_Passive_1_des` describe 37.5%. The row agrees exactly in 14 bands. At levels 16–20 it stores 112 where `300 × 3/8 = 112.5`. At levels 41–45 it stores 637 where `1700 × 3/8 = 637.5`. With CI 600 and neutral mitigation the copied hits therefore deal 224 and 1,274. At level 80 the base remains 3,375.

The managers have `ReadyToFireDelay` values of 0.2 and 3.2 seconds. The copy sets `TotalFireCount = 20` and `FireProjectileCoolDown = 0.49` seconds. These fields do not establish impact times. The copied components have spawn delays of 3.6–3.7 s. In one isolated activation, the second bud appeared three seconds after the reaction label. Its first visible trail followed roughly 0.72 s later. The first eight candidate copy numbers averaged 0.523–0.525 s apart. An [independent timing study](https://www.taptap.cn/moment/830531784549598665) reports roughly 3.7 s to the first shot and 0.522 s between shots. [Mirror Image](../characters/iroi/action-damage.md) uses a fixed approximation to these observations. Target motion, update cadence and label delay limit precision. The manager cooldown alone cannot predict projectile spacing.

## Hexed follow-up eligibility

The Hexed copy condition requires `Ability.Player.Buff.Reaction.LingZhou` on the target. It rejects incoming `State.Damage.Reaction` hits before checking their damage element. A base Blossom pistil carries that tag even when it deals Anima damage. Live projectile dispatch and Iroi's copy remain unverified. The Chinese 1.0 report and the Traditional Chinese 1.5.4 summary both describe the base-pistil exclusion. [666bj mirror, §2.4](https://m.sdwyzx.com/view/1311.html) · [Esper Cycles 1.5.4](https://yuanaruru.com/nte-wiki/zh-tw/systems/esper-cycles/)

## Hexed and Stain calculation helpers recovered, October 18

The expansion bundle contains warning-free Blueprint helper bodies, without requiring native execution. `Cau_Reaction2_new:CustomCalculateBaseMagnitude` (`#/2`, statements 131..958) evaluates `DT_ReactionEffectFigure:LingZhouCopyCoef` at coordinate **1**, giving saved base **b=0.2**. It obtains `e=GetLingZhouReactionExpendOneDamageRatio(ASC)`, `m=ASC.GetFinalReactionDamageUpCoefficient(2)`, and `f=ASC.GetFinalDamageUpFinalCoefficient(HitActor ASC)`. Its successful return expression is:

```text
((b + e) * m + clamp(m - 1, 0, 100)) * f
```

For supplied `e=0.13`, `m=1.2`, `f=1.1`, the expression is **0.6556**, not 0.4356 from omitting the separate clamped term. At m=f=1 it is 0.33. This does not prove that Linko's stored 0.13 is the actual native getter return, explain the public 30% wording, identify an accumulated damage base, or establish final packet/application/double-bonus policy. Invalid ASC and explicit failed-curve branches can return **1.0** in this helper; do not replace all missing paths with zero or use that fallback as successful gameplay evidence. The owner lookup also attempts `OwnerActor.GetOwner()` when direct ASC resolution fails.

`Cau_Reaction5_new_DamUp:CustomCalculateBaseMagnitude` (`#/2`, statements 0..744) checks the owner ASC's native execution-damage-type getter against values **5 or 6**. On its successful curve path it returns `(1 + Reaction_HunXiang_DamageUP + GetHunXiangReactionExpendOneDamageRatio(OwnerActor)) * GetFinalReactionDamageUpCoefficient(5)`; the saved base row is **0.2** at coordinate zero. Getter capture, ordinal meaning, application destination and clocks remain separate from this algebra. At supplied extension 0.1 and reaction coefficient 1.2, the expression is **1.56**. Asset suffixes and helper arguments are not interchangeable with the verified `EReactionResultType` mapping below.

Both formulas are source-expression findings. They do not supersede the existing [formula models](damage-and-stat-zones.md#4-esper-cycle-effects) without a selected native consumer and an explicit evidence/model comparison. Preserve reached getter outputs as dependencies rather than inventing them from table presence.

## Global Break-base curve source

`UnbaldamagePara` has 80 keys with constant interpolation and endpoints. Coordinates **1 / 20 / 40 / 60 / 80** contain **91 / 140 / 462 / 1,440 / 3,603**. The level-one sample agrees with the existing Break arithmetic example; agreement at that point does not validate a native consumer or lookup coordinate.

This is a source-bound base-curve candidate, not native Break admission, contributor capture, BI/efficiency settlement or a recovery rule. With an explicitly selected base 3,603, cap 45, BI/bonus zero, attacker level 80, DEF 1,080 and RES 0.20, the existing formula gives **21,618** for one declared contribution. This independent arithmetic remains conditional on those inputs and the formula model. Acquisition preserves the source; [native cycle/Break questions](cycles-and-break.md) retain its application boundaries. No new raw table or runtime reader is needed to access this already committed curve.

## Reaction-result classification

`EReactionResultType` defines seven non-sentinel results.

| Result | First element | Second element | Configured `DefaultDamageGE` |
| --- | --- | --- | --- |
| 1 | COSMOS | NATURE | `GE_ActorReaction_1_Damage` |
| 2 | NATURE | INCANTATION | `None` |
| 3 | INCANTATION | CHAOS | `Buff_Reaction_5_new` |
| 4 | CHAOS | PSYCHE | `Buff_Reaction_4_new` |
| 5 | PSYCHE | LAKSHANA | `None` |
| 6 | LAKSHANA | COSMOS | `None` |

The table exposes no result-0 row. Keep the serialized first/second element fields without inferring symmetry, application order, aura consumption or dispatch. `None` is not proof of no effect: some reactions have separate native consumers. Legacy asset numbering also differs from result numbering; `Buff_Reaction_5_new` is explicitly selected by result **3**, not result 5.

`Con_Equipment_Psyche_4` and `Con_Kite` each declare their getter result as a byte with `Enum=EReactionResultType`. Their exact target-tag/source-getter predicates belong to [Devil's Blood](../sets/devils-blood/passive.md) and [Watch Your Heads!](../weapons/kite/passive.md). Enum labels and table links resolve the numeric classification, not what the native getter captures or when modifiers evaluate. Cutoff applicability and those native consumers remain open.

## Nova period, expiry and refresh boundary

Result 4 (Nova) grants `Ability.Player.Buff.Reaction.AnHun`. The English tooltip describes a five-second state followed by Mental damage.

The CDO's `/3/Properties` retains two distinct scalable bindings:

| Field | Explicit scalar | Curve row | Coordinate-1 curve value | Independent literal product |
| --- | ---: | --- | ---: | ---: |
| `Period` | 1 | `Reaction_AnHun_BuffTime` | 5 | 5 |
| `DurationMagnitude/ScalableFloatMagnitude` | 1.02 | `Reaction_AnHun_BuffTime` | 5 | 5.1 |

`Reaction_AnHun_BuffTime` has one key and constant endpoints. The carrier declares `HasDuration`, `bExecutePeriodicEffectOnApplication=false`, target aggregation and limit 1, and `Executions[0].CalculationClass=DamageExecutionCalculation`. FINISH requests `buff_reaction_display4_end`. These fields do not support silently replacing the period with the duration, or treating a presentation-end request as the damage producer.

The server effect grants the same AnHun tag for 5.1 s, capped at one per source. It has no damage execution or period. Nova lists separate damage and server effects in `MultiTargetGEClass` and `ServerMultiTargetGEClass`. Runtime construction, effect context and source comparison remain unresolved.

**Observed combat.** In the Global 1.2 footage, consecutive applications attributed to Lacrimosa and Haniel show Mental damage of 39,600 and 29,773 on separate timers. Two applications attributed to Haniel with different incoming characters show the first packet of 42,000 during reapplication. The clip cuts before the second packet in that case. The CN 1.1 analysis explicitly names the calculation owner and distinguishes early damage from the last natural expiry. A May 21 player test also reports the second packet and Fadia's effect at the final expiry. These observations support the owner-scoped model independently of the carrier flags. [Global 1.2 footage](https://www.youtube.com/watch?v=1N8bmT5_by8&t=398s) · [CN 1.1 timing](https://www.bilibili.com/en/video/BV1E97868EJ7/?t=228) · [CN 1.1 final expiry](https://www.bilibili.com/en/video/BV1E97868EJ7/?t=372) · [Fadia test](https://forum.gamer.com.tw/C.php?bsn=80679&snA=2333)

**Independent threshold counterexample:** at elapsed 5.05, the configured period product has been reached but the duration product has not. This separates two possible deadlines under a model that consumes those products; it does not prove that a native packet is delivered at either one. The arithmetic uses saved JSON scalars, not a claim about native binary-float rounding. The literal 1.02 scalar is present and must not disappear merely because the text rounds to five seconds.

`AnHunReactionSeventhGEComp` at object 0 and `ExecuteOnRefreshAddGEComponent` at object 4 have no serialized Properties; they retain native execution/refresh decisions. Object 1's asset tags explicitly include `Event.Common.OnlyServer`. Native initial scheduling, refresh execution, snapshot/stack reset, damage delivery versus expiry, and progress/pause remain open. The cache acquisition preserves these objects, enum data and exact source pointers. Do not promote a one-tick-at-five-seconds or damage-only-on-expiry model to native fact without that consumer evidence.

## Recovered owner extension payloads

### Reaction3 removal tail and unbound Scorch-start candidate checked, October 18

The warning-free **Buff_Reaction_3_new#/2 → GC_Reaction_3_new** join has a reached **OnRemove#/1** body. After a successful MyTarget ability-character cast it clears material desaturation, then requests **buff_reaction_display3_end at statement 477**, before checking **GetIsDead at 619**. Death only skips the later audio path; it does not guard that already reached tail-carrier request. The tail (`#/1`) is HasDuration 1 and names **GameplayCue.Display.Reaction.3.end**; its reached Properties supply no explicit damage execution or resource mutation. WhileActive changes desaturation/overlay material and does not deliver a separate reaction packet. Native removal reason, cue lifetime, tail admission and the actual reaction executor remain open; the visual tail must not become an extra damage tick.

The separate warning-free **GC_Reaction_ZhouAn_Start** has tag **GameplayCue.Display.Reaction.3.Start**, but no configured carrier match in the saved combined join. Its **OnWhileActiveEvent#/2 → graph#/1:10** casts MyTarget to ability character and EffectContext.EffectCauser to player, then at 407 requests **ordinary Buff_Reaction_5_new** on MyTarget with that player in SourceObj, BufferData level 1/stack 0 and null pTriggerAbilityComp. It does not request the Zankou-specific 1036 class. The CDO's three Adler-class Target Array entries and Random Stream are unused by this reached body; do not infer a three-choice spawn or three Scorch applications. Until an actual producer/current-applicability edge is recovered, this remains an unbound candidate rather than the universal Scorch initialization route. The tag's legacy 3 does not repair the payload into Reaction3.

The [shared clock requests](action-timing.md#shared-dodge-reaction-and-parry-clock-requests) separately preserve the legacy reaction-display dilation consumer.

### Common Nova removal graph anomaly recovered, October 18

Both **Buff_Reaction_4_new#/3** and **Buff_Reaction_4_new_Display#/1** name `GameplayCue.Display.Reaction.4.new`, joining warning-free **GC_Reaction_4_new**. Its **OnRemoveEvent#/2 → graph#/1:778** caches incoming EffectCauser as player and attempts to obtain its player state; a valid state, or the separate IsSummonPlayerCharacter branch, enters an equipped-player loop. The loop compares **the integer array index to 10088**, not a player CharacterID or a party actor. A match sets **Has1008=true** and stops the loop. The subsequent Has1008 gate requests **Buff_Reaction_4_new_1004 on cue MyTarget attributed to the cached player**. The WhileActive override only returns its local result; BeginPlay only calls the Actor parent.

The 10088 index and 1004 payload are preserved as a source anomaly. With explicitly supplied initial Has1008=false and array length 4, visited indices 0..3 cannot set the flag and no request follows; length 10089 would make index 10088 reachable. Has1008 is omitted from this CDO and has no explicit false/reset in the reached loop, so constructor/reused-instance initialization remains open. Do not repair the index into Skia 1008 or Lacrimosa 1004, infer a confirmed owner passive from those names, or silently admit the conditional packet as every Nova's native output. The main Nova execution/period and owner-specific enhancement listeners remain separate. Native source/cue lifetime, event delivery and current applicability remain unresolved.

### Stain time-change cue consumer recovered, October 18

The shared supplement joins **Buff_Reaction_6_new#/2 → GameplayCue.Display.Reaction.6.display → GC_Reaction_6_new_display**. Its warning-free **OnWhileActiveEvent#/3 → graph#/1:403** requires **IsAuthorityRole(MyTarget)**, obtains incoming EffectContext **EffectCauser**, requires native **CanHunXiangReactionExpendOneExtend(EffectCauser)**, then caches that actor after its player cast. On valid MyTarget ASC and successful **Reaction_HunXiang1_Time_1042=8** lookup at coordinate0, it calls **K2_ModifyActiveEffectStartTime** for Buff_Reaction_6_new with arguments **8, null, -1, false**. The [native parameter declarations](action-timing.md#time-function-parameter-metadata) identify **StartTimeDiff=8, SourceAbilityComponent=null, LimitFinalDuration=-1, bLimitToEffectDuration=false**. Only afterward does it subscribe **AsyncTaskGameplayEffectTimeChangeEx** using the CDO query **EffectDefinition=Buff_Reaction_6_new** (no explicit source filter). CDO also declares AcceptCustomDilation=false and bSupportOnlyOwnGE=true; the native meaning of that latter field is not a recovered substitute for query filtering.

The time-change callback **#/2 → 10** casts the stored OnWhile MyTarget to ability character, requests removal of **all Buff_Reaction_6_new**, then requests that same class on it attributed to the cached player, level 1/stack 0. It does not inspect the changed effect's new duration/start-time values, rerun the extension-eligibility gate or explicitly limit itself to one refresh. No task handle/EndTask or OnRemove override is reached. Native time-change emission, cue reuse/destruction, event re-entry, source attribution and successful removal/reapplication must therefore determine recursion and final duration. Do not flatten this into a guaranteed one-time eight-second extension or infer a 20-second total from description and row arithmetic.

The reapplied carrier (`#/2`) binds the previously recovered **Cau_Reaction5_new_DamUp** to additive **HunXiangInitialDamageUp**; this is the located custom-modifier destination, not proof of how the executor consumes it. The native extension-eligibility predicate is not replaced by a direct Blackbird/1042 lookup merely because the row name contains 1042. The [Blackbird owner](../characters/blackbird/action-damage.md#recovered-stain-and-nova-extension-parameters) retains its specific extension inputs and description conflicts. No game code was executed.

The four-struct repair supplies a warning-free current read of `DT_ReactionExtendDataTable`. [Blackbird](../characters/blackbird/action-damage.md#recovered-stain-and-nova-extension-parameters), [Aurelia](../characters/aurelia/action-damage.md#recovered-nova-extension-source) and [Linko](../characters/linko/action-damage.md#recovered-hexed-extension-inputs) own the recovered parameters, predicates, source/description differences and remaining native consumers. Those source-location/layout gaps are resolved; native activation, settlement and clocks remain open. The candidate-only Akane row is not an additional released owner.

Provenance: portable [source provenance policy](../README.md#responsibility-and-authority), frozen `DT_ReactionData`/`DT_ReactionExtendDataTable`/figure and referenced local GE records; local acquisition applicability, [pinned calculator audit](../../DRIVE_CALCULATOR_RESEARCH.md). Selected graph fragments preserve their exact source identities; broad acquisition artifacts are not guaranteed present in this checkout.
