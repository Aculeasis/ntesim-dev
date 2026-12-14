# Daffodil

`character:1054` · Chaos · Phantom Step, Insight and Break

[Damage](#damage-packets) · [Timing](#action-timing) · [Effects](#combat-effects) · [Limits](#open-questions)

[Resonance, Insight and Break](effects.md) · [Client evidence](evidence.md) · [Checks and continuing rotations](checks.md)

The installed Global client was checked on 2026-11-29 against the original 2026-10-04 snapshot.

## Packet, timing and state rules

Source inputs include `1054AwakenEffect`, the ability, montage and actor exports, and the frozen public multipliers. [Typed damage rows](../../../../crates/data/src/native_damage/daffodill.rs) · [Owner parameters](../../../../crates/content/src/characters/daffodil/parameters.rs)

### Damage packets

**Mixed.** Direct packets use Chaos/ATK and live ordinary crit (FixedCritRate0=no override). Normal owns Melee/Branch/plunge/entry/riposte talent, Skill owns ordinary Resonance/Echoes, Burst owns Finale, Support owns QTE. R3 adds 1 to Normal/Skill/Burst including corresponding alternate rows, **not Support**. Preserve full 13-entry arrays; level 1/8/9 checks and per-packet channels below are portable values. The installed client matched all 45 modeled rows in damage type, category, ability ID, talent coefficients, fixed crit, Charge, Esper Cycle and Break gauge.

| Suffix after GE_Player_Daffodill_ | Count in its full action | Coefficient 1 /8 /9 | Charge / Cycle / Break |
| --- | ---: | --- | --- |
| Melee1_Damage | 1 | .167 /.286 /.309 | 1.041 /1.737 /.209 |
| Melee2_Damage; Melee2_1_Damage | 1 each | .153 /.262 /.283 | .957 /1.596 /.192 |
| Melee3_Damage | 2 | .132 /.226 /.244 | .824 /1.374 /.166 |
| Melee3_1_Damage | 2 | .062 /.106 /.115 | .389 /.648 /.078 |
| Melee3_2_Damage | 1 | .141 /.242 /.261 | .878 /1.465 /.177 |
| Melee3_3_Damage | 1 spawned actor impact | .263 /.451 /.487 | 1.638 /2.733 /.329 |
| Melee4_Damage | 1 | .524 /.898 /.970 | 3.271 /5.457 /.658 |
| Melee4_1_Damage | 1 | .193 /.331 /.357 | 1.205 /2.011 /.242 |
| Melee4_2_Damage | 1 | .127 /.218 /.235 | .793 /1.323 /.159 |
| Melee5_Damage; Melee6_Damage | 2;4 | .101 /.173 /.187 | .631 /1.052 /.127 |
| Melee5_1_Damage | 1 | .473 /.811 /.875 | 2.95 /4.922 /.593 |
| AirAttack_Damage | 1, landing | .424 /.727 /.785 | 2.7 /4.4 /.5 |
| Branch1_Damage | 1 | .116 /.199 /.215 | .722 /1.213 /.148 |
| Branch2_Damage | 1 | .096 /.165 /.178 | .594 /.998 /.122 |
| Branch3_Damage | 1, final | .389 /.667 /.720 | 2.42 /4.065 /.496 |
| Branch4_Damage | 1 | .113 /.194 /.209 | .702 /1.179 /.144 |
| Branch5_Damage | 1 spawned actor impact | .158 /.271 /.292 | .984 /1.653 /.202 |
| Branch6_Damage; Branch7_Damage | 2 each | .096 /.165 /.178 | .594 /.998 /.122 |
| EntryAttack1_Damage; EntryAttack1_1_Damage | 1, route aliases | .681 /1.167 /1.260 | .579 /.962 /.119 |
| EntryAttack2_Damage; EntryAttack2_1_Damage | 1 each | .553 /.948 /1.024 | .470 /.782 /.097 |
| EntryAttack3_Damage | 1 | .553 /.948 /1.024 | .470 /.782 /.097 |
| EntryAttack3_1_Damage | 1 with A2 notify condition | .553 /.948 /1.024 | .470 /.782 /.097 |
| EntryAttack4_Damage | 1 | 1.105 /1.894 /2.045 | .940 /1.561 /.193 |
| AppearSuccess_Damage | 1 conditional parry/A2 finisher | 3 /5.141 /5.553 | 0 /0 /2 |
| PerfectEvadeAttack_Damage | 1 | 1.040 /1.782 /1.925 | 2.6 /4.3 /2.5 |
| QTE_Damage | 1 | 2 /3.428 /3.702 | 5.6 /0 /2.5 |
| Skill1_Damage | 2 in ordinary Resonance | .409 /.701 /.757 | .831 /1.376 /.164 |
| Skill2_Damage; Skill6..9_Damage | 1 each, ordinary Resonance | .337 /.578 /.624 | .685 /1.134 /.135 |
| Skill5_Damage | 1, ordinary final | .498 /.853 /.922 | 1.012 /1.676 /.199 |
| Skill3_Damage | 6 in Echoes | .348 /.596 /.644 | .708 /1.172 /.139 |
| Skill4_Damage | 1, Echoes final | .911 /1.561 /1.686 | 1.853 /3.068 /.365 |
| UltraSkill1_Damage | 1 | .493 /.845 /.913 | 0 /0 /.154 |
| UltraSkill3_Damage | 2 | .493 /.845 /.913 | 0 /0 /.154 |
| UltraSkill2_Damage | 1 | .253 /.434 /.468 | 0 /0 /.079 |
| UltraSkill6_Damage | 2 | .254 /.435 /.470 | 0 /0 /.079 |
| UltraSkill4_Damage | 7 | .511 /.876 /.946 | 0 /0 /.160 |
| UltraSkill5_Damage | 1 | 2.183 /3.741 /4.041 | 0 /0 /.682 |

The client's display curves round several channel totals. `UltraInsight_Unbal_Show` displays 3 under Parry Attack Extra Break, while the finishing damage row specifies `UnbalValue=2`. The simulator uses the row for the finisher and settles the preceding entry hits separately. The UI value alone does not identify a second gauge producer.

Ordinary chain stage counts1,2,6,3,7 =**19 packets/5.463 ATK/19.902 charge/33.196 Cycle/4.001 Break** at 8; source-row sums replace the old22/36.8/4.4 summary. Stage 3 is twoMelee3, twoMelee3_1, oneMelee3_2 and its one actorMelee3_3; stage 5 twoMelee5, fourMelee6 thenMelee5_1. Shared actor configuration's one-count cap is not two seconds of repeated hits. Branch is **9 packets/2.156 ATK/7.798 charge/13.100 Cycle/1.600 Break**; Branch5 shares actor geometry with Normal3_3 but uses its own coefficient. No source Branch6/7 omission is permitted because the public short inventory skipped them.

Ordinary Resonance is 8 packets **5.145 ATK/6.099 charge/10.098 Cycle/1.202 Break**; the five equal-ratio intermediate hits are **five distinct mapped rows Skill2/6/7/8/9**, not five calls of a single row. Echoes at 2 Resonance stacks is 7 packets **5.137 ATK/6.101 charge/10.100 Cycle/1.199 Break** before its captured stack modifiers. Normal stack 0/1 uses ordinary route;2 replaces it with Echoes, not both trains. Finale is 14 packets **13.712 ATK/2.501 Break** with zero raw energy/Cycle. In particular UltraSkill6 is .435 at 8 versus UltraSkill2.434; collapsing them changes damage despite equal hit count. Plunge height multiplier 1+h uses declared0..1 scenario, paying airborne/landing time.

Phantom Step ordinary entry has **5 primary packets**: Entry1(or route-alias1_1),2,2_1,3,4; at 8 sum **5.905 ATK/2.929 charge/4.869 Cycle/.603 Break**. With A2, the explicit Entry3_1 conditional request adds one .948/.470/.782/.097 packet; never unconditionally append it at A0 merely because the notify retained a condition array. The final AppearSuccess5.141 is **one** separate packet when an authored successful parry occurs, or selected A2's failed-counter permission admits it; no success-plus-failure double finisher. These route predicates/one-entry charge and full-energy reward are finalized in forms/resources. Cicada Shell (passive 2, bond 4) adds .80 general damage to Phantom Step primary/conditional finisher packets only, not ordinary Normal, QTE or an extra .8 ATK coefficient. Categories of these rows remain native A; Break contribution packets below are separate.

**True Break and Insight.** Use the [shared Break formula](../../shared/cycles-and-break.md#break-base-values-needed-by-daffodils-open-handoff). The ordinary roster contribution includes Daffodil's intrinsic Light Prism bonus of .20. A live own Insight mark adds one Daffodil Break hit on the marked recipient. A5 sets the number of extra hits to the current stack count. A4 adds .15 per own stack to the Break-bonus zone of the extra hits. Capture both the stack count and damage inputs at the transition. Consume that source's mark on that target unless A3 is selected. The extra hits have zero Charge, Cycle and gauge gain, and use the same noncritical Break formula as the ordinary contribution.

The installed client's `Daffodill_DongCha_des` and tutorial both describe the base Insight hit. The player logic exports reference one extra-Break effect and separate A3 and A5 markers. The Chinese A4 text in `1054AwakenEffect` specifies that the bonus affects that additional damage. The model uses the original-capacity Break formula for `ExtraUnbalance_Damage`, which carries `State.Damage.Unbalance` and `State.Damage.OnceExtraUnbal` and also declares a 2.0 ATK coefficient. The formula binding and the A5 count interpretation are inferred from these declarations and were not observed in live combat. At level 80/BI 0/cap 30/DEF factor .5/RES 0, Daffodil contributes 21618 normally. Two Insight stacks with A4/A5 emit two extra hits of 27022.5, for 75663 total from Daffodil.

### Action timing

For a reaction entry with an earned Phantom Step, the observed QTE animation plays through before Step begins automatically. The checked model uses the guarded `GA_Daffodill_QTE` transition to `AppearAttack` at 1.150000 seconds of montage progress. The QTE hit's 0.349650-second connected pause moves this handoff to 1.499650 real seconds after entry. The 0.900691-second ordinary input gate belongs to the standalone QTE. The montage asset has a 5.5-second segment that includes its tail, while the charge-backed route explicitly selects `AppearAttack`. A successful QTE parry finishes first and Step uses a remaining charge. An interruption or defeat before the transition discards the pending Step.

Montage progress advances 1/s plus each connected packet's explicit owner pause `duration*(1-rate)`: Melee2_1 .0099 s; Normal3_3 actor .0576; Normal5_1 .0768; branch final .1188; Phantom Step Entry1 .0594/Entry4 .080; plunge.0396; riposte.297; QTE.34965; ordinary Skill final .0475; Echoes final .1188. Omitted duration in reached CDO adds 0, not another universal pause. Count once per causal packet, never per dummy. Local contact pauses affect the owner montage. Spawned actors keep their own clocks. Cooldowns, Insight and Phantom Step expiry follow the [World clock](../../shared/clocks-and-action-timing.md#clock-model). This is an explicit checked timing model from source Notifies/HitPauseData, not measured animation speed or a universal Time Stop of the whole party.

| Action | Primary hit progress / source event | AnySkill recovery |
| --- | --- | ---: |
| Normal1 | .18530756 | 1.0030121 |
| Normal2 | .12462029 row 2,.34545302 row2_1 | .70544714 |
| Normal3 | .186126,.22842233 row 3; .35535678,.39773178 row3_1; .56924194 row3_2; .907714 actor3_3 | 1.6077594 |
| Normal4 | .25233728 row 4,.4901387 row4_1,.6389153 row4_2 | 1.3798112 |
| Normal5 | .2501529/.4835633 row 5; .3000073,.42494434,.5344058,.59725183 row 6; .8003871 row5_1 | 1.1613348 |
| Mirror on Water | .10405359 actorBranch5; .40008837 Branch4; .40078044 Branch1; .78410625 Branch2; .83313024,.8927235 Branch6; .9350618,1.0077134 Branch7;1.2080154 Branch3 | 1.4333231 |
| Phantom Step | .2539521 Entry1,.610256 Entry2,.700212 Entry2_1,.789783 Entry3, A2-only .877311 Entry3_1,1.3173304 Entry4, conditional1.3176104 AppearSuccess | 1.5056272 |
| Plunge, after authored landing | .05378426 | .281249 |
| Close Call riposte | .22976089 | .874201 |
| QTE | .7450327 | .90069103 |
| Ordinary Resonance | .19667533/.33190313 Skill1; .67002934 Skill2,.7498901 Skill6,.8326246 Skill7,.9165188 Skill8,1.000193 Skill9;1.1055893 Skill5 | 1.2104917 |
| Echoes | .1189588,.19501123,.28375718,.39368528,.47179937,.5459915 Skill3; .78439486 Skill4 | .9886282 |
| Finale | 2.8493748 Ultra1;2.9060674/2.960202 Ultra3;3.04996 Ultra2;3.100386/3.1496067 Ultra6;3.7759802,3.8360596,3.891205,3.9523182,4.0195265,4.0979834,4.154141 Ultra4;4.657557 Ultra5 | 5.0889783 |

Derived full ordinary chain **6.00166464 s**, branch1.5521231, Phantom Step1.6450272 at A0 (including the .08 final primary pause), ordinary Skill1.2579917, Echoes1.1074282, riposte1.171201, standalone QTE1.25034103. A charge-backed QTE owns its guarded handoff at 1.499650 real seconds with a connected hit. A live eligible parry extends the handoff to the shifted final marker at 1.667260, including its .34965 pause. A late, dead-target or cancelled parry does not spend a charge on the finisher. Finale has no explicit positive-duration hitpause in these rows, so its general recovery is 5.0889783 before the separate cinematic release. Normal3_3 and Branch5 each spawn an immediate one-impact actor. Entry's conditional finisher follows Entry4's.08 pause. The target mark, self buff and charge reset event **UltraSkill.Daffodill.Appear is at 0**, before its first 2.849 s hit.

Earliest cancellation gates, before adding only already caused pause: ordinary Normal Jump stages 1..5 `.21649006,.16153404,.90169144,.29100367,.89238024`; Skill `.28317827,.4270513,1.1789385,.77037495,.98510677`; Move `.3834363,.6002742,1.8493471,1.5609148,1.4127365`. Branch Jump 1.2661986/Skill1.2999074/Move 1.7125585; Step Jump 1.3669974/Move 1.9989663/SkillAnySkill. Plunge Jump .149206/Move .750726/SkillAnySkill; riposte Jump/Skill0, MoveAnySkill. QTE JumpAnySkill/Move 1.2911102. Ordinary Skill Jump .2886063/Move 1.7130674/SkillAnySkill; Echoes Jump .20848411/Skill.86328506/Move 1.5994873. Finale Move 5.0848727/Jump 5.0862412/SkillAnySkill. Cancellation drops future montage requests but retains already spawned actor/captured proc entries; no refund of committed cost/stack/entry charge. Field exit follows this same packet rule, not an automatic whole-cast packet dump at first impact.

The switch model respects the explicit no-change locks and shared switch cooldown. The QTE and Finale assets explicitly prohibit switching through montage progress .86302876 and 5.087548 respectively. Finale also has the selected cinematic release at 5.099006. The current `Daffodill_Skill1` and `Daffodill_Skill2` confirm the Jump, Skill where present, and AnySkill markers for the selected Resonance and Echoes routes. No reached Skill asset or parent binds AnySkill to direct switching. Normal source timing provisionally uses the Jump opening on each reached montage clock, at 288606 µs for Resonance or 208484 µs for Echoes before applicable pause. The original cast continues issuing the pending Skill contacts after an eligible switch. Native timing and continuation remain unverified. The other actions also use their completion fallback where the direct window is unknown. A legal switch preserves committed costs, cooldowns and independent effects.

`GA_Daffodill_Evade` uses `Daffodill_EvadeForward` and `Daffodill_EvadeBack` for the neutral ordinary directions. They open Skill at 0, Jump at .082544 or .164091, and AnySkill at .383193 or .382595, respectively. Their separate Critical Dodge routes use `GA_Daffodill_PerfectEvade`. Critical front opens Jump at .082544, Skill at .333754 and AnySkill at 1.014541. Critical back opens Jump at 0, Skill at .494283, Move at .836966 and AnySkill at 1.007068. The reached common dodge property effects grant neutral damage immunity for .35 and .8 World seconds respectively and remove it on field exit. This immunity can outlast an admitted Skill or Jump. The Riposte-specific long immunity effect has a separate source path whose complete execution is unresolved.

The selected Displaced Edge model still uses the live Normal's Jump gate, pays dodge15 and suspends the unfinished Normal for 1.014541 seconds. It keeps the earlier hits and returns to the saved stage. Its own modeled immunity ends at suspension end or cancellation. A dodge after ordinary Normal recovery uses the neutral route. The client also names `AttackEvade` during Melee and has a conditional section map back to the combo. The interrupted Normal's native continuation and packet lifetime across this transition remain unverified.

`AppearMelee` and `MeleePre` share the Normal1 damage row with their own source hit and recovery timings (.18592605 hit, .9994027 and .9976763 recovery). They do not have a distinct modeled native prefix. The selected `AppearAttack` Step profile opens voluntary Jump at 1.366997 progress. The fresh `AppearAttackShift` export has a distinct train and Jump marker. The generic charged-entry model still shares the `AppearAttack` profile, so its results do not establish native Shift timing. The precise grounded follow-ups for these prefixes, Branch, ordinary and Critical Dodge, and Riposte require their frame/delay and section selection to be resolved together. The `GA_Daffodill_Melee` hold selectors list a .2-second trigger on Melee1, Melee2, Melee4 and MeleePre with an additional break-type predicate. The simulator still uses its authored held input and existing Jump-based admission model while native press timing and predicate application are unresolved.

Skill16 s cooldown begins at its actual notify: ordinary .18229023, Echoes.11032817 from cast progress, before their first hit. Interruption before the notify applies native cancel curve **3 s from interruption**; after it, retain the already started 16 s deadline, no recovery-time duplicate. Ordinary invalid input does not itself interrupt. Burst cooldown 20 s starts accepted commit; full 120-energy parry reward does not clear it. Normal/branch/plunge/riposte/Step have only their stated admission/recovery/cost limits; QTE is one qualified-switch consequence. Successful explicit Critical Dodge authorizes one next-Normal Close Call, consumed by use/another non-Normal action or field exit; no guessed native one-second authorization is imported.

### Resources and admission

**Mixed.** Native DT_GameplayAbilityCostData gives Finale **120 energy**; DT_PlayerPackData gives owner cap 120. Initial 0 unless a legal preload is declared; spend 120 at accepted commit, retain fractional carry/overflow. Ordinary/alternate Normal, ordinary/echo Skill, plunge/riposte/Step have no additional energy tax in reached rows; ordinary/special dodge costs **15 stamina** and requires the [scenario stamina profile](../../shared/energy-and-gauges.md). No free failed dodge/parry is assumed. Use shared positive applied-HP per-packet energy/Cycle grants. Energy uses the source's full share and the ally .60 relation, with each receiving actor's efficiency, exact carry and cap accounted for independently. For both resources, fatal positive HP qualifies, zero/miss/dead target does not. No per-target resource multiplication and no auto reset after waits, field changes or reporting periods. True Break/A5 packets grant 0 raw energy/gauge.

**Resonance stacks:** one persistent owner pool0..2, starts 0, no timer (native SkillDamUp Infinite/limit2). Each successfully admitted **actual party Support/QTE cast**, including her own, grants 1 once regardless of hit/miss/target count; direct fake API packet inputs or ordinary switches do not. Preserve stacks off field. At Skill admission snapshot/consume current n (0/1 ordinary Resonance;2 Echoes), capturing `n*(.50 or A1?1.00)` **general Skill damage addition** and `n*(1.25 or A1?2.50)` **additive Skill Break Efficiency**, only for that cast's Skill-tagged packets. New Support during its animation adds to the next pool, not this captured cast. A failed input consumes none; interruption after accepted commit does not refund. With n2, base extra general+1.0/Break efficiency+2.5 means gauge multiplier 3.5 at A0; A1 replaces per-stack values, yielding+2.0/+5.0 and multiplier 6.0, not an additional old+new set. Do not apply this modifier to her Normal/Entry/Burst/true Break contributions.

**Phantom Step charges:** successful Finale's progress 0 event **resets to 2** and refreshes one 30 s entry-admission handle; native request100 is clamped by source cap 2, never100 delivered uses. Each ordinary re-entry from a distinct actor while handle live, a living target available and charge>0 consumes 1 at entry admission and performs one Step train, capturing the lowest-index living dummy; later parry eligibility remains bound to that target. Same-actor switch, readiness polling and hybrid-server predicate bypass do not create a new charge. No target or expired handle falls back to ordinary non-damaging entry, preserving charges until expiry if no admission occurred. At expiry remove unused charges/handle; no periodic recharge and no refund after cancellation. Ordinary target Insight can outlast this separate self handle. A qualified adjacent switch starts one QTE. A live charge then admits one regular Step at the QTE animation transition. A successful authored QTE parry spends one charge for its finisher, and the subsequent Step requires its own remaining charge.

Within an admitted Step, authored parry success against its captured living target before the shifted final marker admits one **AppearSuccess** finisher at 1.3176104 progress; if no parry succeeded, A2's final-counter fallback admits that same candidate once instead. A2 also controls its additional Entry3_1 notify. A positive finisher connects → **fill energy to 120 once**, not 120 per dummy plus ordinary share or cooldown reset; retain/record normal carry and overflow conventions. No energy-fill on an ordinary un-parried A0 Step, raw Entry rows alone, mere permission display, or failed final damage. The selected runtime coalesces the conditional finisher into one cast-scoped candidate across success and A2 fallback. The available Linko `Buff_Radio072_Daffodill`/`currentdisplayID` 1054+A2 caller has no distinct damage consumer in this model and cannot create another finisher or bypass charge, target, field or recovery checks. Its ten-second `ExtraParryDamOK` permission is therefore not a separate runtime token pending evidence of a distinct consumer. The actual final-marker callback decides A2 fallback and preserves one finisher/reward without recursive recharge.

Save owner energy/Cycle ledgers, Resonance pool and captured active-cast n, separate self Insight/entry handle expiry and charges, per-target Insight stacks, parry authorization/permission generation, skill/Burst CD/recovery, suspended Normal stage, pending actors and relevant equipment handles. A0 zero-start cycle can fund120 using six ordinary chains plus Skill: **6*19.902+6.099=125.511**, without invented entry/parry/Break grants. Missing required state rejects an ordinary input; no hidden wait, source mutation reset or disabling of a passive makes it legal.

### Native source resource bindings

`start_resonance` preloads the persistent integer pool in 0..2 before entry;
missing defaults to zero and explicit zero survives inspection/export. This
uses the same native pool/cap as actual party Support admission and Skill
capture, without granting Eyes, a Burst handle or Phantom Steps.
`.daffodil.res.resonance` and `.daffodil.res.phantom_steps` read settled counters;
`.eyes.active`/`.mods.eyes` and `.phantom_handle.active`/`.mods.phantom_handle`
read the separate self deadlines (seconds), with half-open expiry. These names
do not query target Insight or create a timed handle from a preload.

`simulation/tests/source_resonance.rs` independently checks ordinary 3.001
versus Echoes 2.999 coefficient sums at talent 1, A0/A1 additive stack damage,
two continuing Skills, two actual Zero Supports across field exits, integral
capacity/ownership validation and whole serialized native replay. Party projection
now declares the native clock/cancellation/secondary/Phantom/held models before entry;
ordinary source `burst` pays 120. The source scheduler check retains the native
two-charge/30-second handles, including the last microsecond and exact expiry,
without internal configuration overrides. The executable
[A0 source](../../../../examples/daffodil-skill-burst-packets.nte) pays two Finales,
retains continuing ordinary chains/Skills and two Zero Supports, and consumes
one Phantom charge on each ordinary return. Its two-dummy checks preserve each
entry's253952 µs first contact and area recipients, with full native replay.
Source charged-entry parry and input windows bind the native routes below.

### Combat effects

**Mixed.** Finale's actual progress 0 event applies **three separate states**, deduplicated by cast: self InsightEyes general damage+.10 for **30 s**, self AppearOK resets **2 charges for 30 s**, and target Insight to all eligible dummies. Self damage is cap 1/refresh, survives switching until its real expiry, never doubles with two marked targets. **Target Insight is 45 s** from the native custom selector (not legacy30). Without A3 remove one old own stack before applying one, so the chosen normal state has1 refreshed stack. With A3 skip replacement, add to cap 2, common expiry **9999 s**, refresh on reapplication. Keep that finite source value rather than promoting HasDuration to Infinite; target death/combat exit removes immediately. Field exit/source death does not itself erase the accepted target mark. A3 affects target marks, not the independent 30 s self bonus/entry charges. Break consumes the captured mark without A3. Phantom Step leaves target Insight in place.

Resonance's persistent two-stack Support pool and captured cast-only damage/Break efficiency are in resources. At n0/1 ordinary Skill, n2 Echoes; GeneralDamage sum+.50*n (A1 replaces by 1.00*n), gauge multiplier `1 + existingBreakEfficiency + 1.25*n` (A1 uses 2.50*n), only State.Damage.Skill. No stack count is inferred from the magnitude helper itself. Actual successful party Support admission is the grant event, deduplicated once, and a later Support adds only to the next pool after the current cast consumes its snapshot. Native Infinite duration 500 is not a 500 s expiry or an extra two Skill casts.

**Blade Draw (passive 1, breakthrough 2).** On a real [Discord generation-pair callback](../../shared/cycles-and-break.md#nova-stain-and-discord) to an eligible target, apply one stack of `GE_Reaction_AnHunZhou_1054` for 10% of original Break capacity. Two stacks cap the reduction at 20%, with a refreshed 30-second expiry and cleanup on combat exit. Both the current client text and the non-MMO carrier specify this cap. A living deployed Daffodil with Blade Draw unlocked applies it from any slot. Ordinary Discord still deducts gauge when the passive is locked.

At each cap change derive `newCap=originalCap*(1-min(.30,n*coefficient))`; if not Broken preserve already depleted gauge amount: `newGauge=clamp(oldGauge + newCap-oldCap,0,newCap)`. If that reaches 0 use one causal Break transition, never several for one cap/stat write. Apply the cap step before that Discord's separately declared direct gauge deduction; if already Broken, update its future max only. At cap refresh30 without another reduction; two positive cap stacks never become three by ordinary source refresh. On expiry/exit restore capacity and increase non-Broken gauge by restored capacity delta, preserving damage already dealt to that bar. Snapshot current capacity at a new Break for the shared inferred cap/reset-rate duration; a separately explicit target Broken duration takes precedence. Later cap changes do not restart an ongoing Broken deadline, and recovery restores the then-current cap. **HP Break contribution always uses original capacity**, not the reduced cap, as the independent calculation also distinguishes.

Example declared original70/currentGauge50/Discord fraction .20: first owner stack reduces cap 70→63/gauge50→43, Discord14 leaves 29; second cap 63→56/gauge29→22, Discord14 leaves 8; third refresh leaves cap 56 then Discord reaches 0 once. No invented baseline cap reduction is added to force the described30%. No-bar training targets cannot lose a bar, but retain real Discord callbacks for other eligible owners. This cap effect does not scale with CI, ATK or ordinary damage. Pending accepted cap debuffs retain their own 30 s if source leaves/dies; fresh dead-granter callbacks are illegal. Source invalidity/zero capacity is a diagnostic rather than a guessed universal bar.

On a real target Break, snapshot Daffodil's own Insight count and source stats. Settle the ordinary roster contributions first, then Insight's extra hits. A4 applies within the extra hits' Break-bonus zone. A6 uses the same personal DEF-ignore channel on each of her hits.

### Passives and awakenings

**Mixed.** Source1054AwakenEffect/DT_DaffodillEffectFigure and the named calculators determine individual selection; count-based R3/R6 remain separate. These effects stay enabled whenever their unlock/selection is present, even if a declared no-bar/no-parry scenario naturally supplies no trigger.

| Selection | Concrete complete rule |
| --- | --- |
| Intrinsic Light Prism | Own true Break bonus+.20, not 20% more gauge shred or ordinary damage. |
| B2 | Discord cap effect above: native non-MMO2*.10 for 30 s, no arbitrary3-stack reinterpretation; original cap retained for HP damage. |
| B4 | Phantom Step primary/conditional finisher general damage+.80, owner-only, active for the actually captured Step action; excludes Normal/riposte/QTE main/Skill/Burst/true Break. |
| A1 | Replace each Support stack's Skill general+.50 with 1.00, Break Efficiency 1.25 with 2.50. No unconditional+100% to every ordinary Skill regardless stacks. |
| A2 | Extra conditional Entry3_1; failed Step counter may produce the one high AppearSuccess finisher and full 120 energy on positive connection, following the same finite permission/reward route as successful counter. Linko's located1054-display/A2 marker cannot create a free new Step. |
| A3 | Preserve the target's Insight after Break. Reapply to add or refresh up to two stacks, with a 9999-second source duration. Target defeat and combat exit clear it. Self Eyes and charges last 30 seconds. |
| A4 | Add .15 Break bonus to each extra Insight hit per own stack on that recipient. Snapshot at the Break transition. |
| A5 | Repeat the extra Insight hit once per own stack on that recipient. Without A5 the mark gives one extra hit. |
| A6 | Own DEF ignore+.15 from native Infinite Level 6 modifier, applicable to direct and own Break DEF channel, combined under shared DEF-ignore rules. |
| R3 count>=3 | Normal/Skill/Burst+1, including their alternates, no Support+1. |
| R6 count>=6 | Target Chaos RES-.15 while Broken, cap 1 per source/refresh to current Broken end, clear on recovery/death/scene cleanup. Whole target modifier permits other Chaos actors' eligible packets, not an unconditional personal bonus. |

R6's Broken-linked lifetime/transition order is inferred from the stated state condition, not an arbitrary20/30 s timer. At target RES .20 it changes the new Broken Chaos factor .8→.95; source A6 against DEF 1080/attacker80 gives `1080/(1080+918)=20/37`, not ordinary×1.15. With two stacks, A4/A5, original cap 30, BI 0, DEF factor .5, RES 0 and no R6, Daffodil contributes 21618 plus two extra hits of 27022.5. Each ally contributes once. Her ATK/CR and another target's mark count cannot change this. Individual A3 selected alone does not imply A1/A2; countR3 may enable+1 talents on a different three-effect selection without them. Native supplied failed marker/cast paths are not silently converted into successful damage.

### Alternate actions and forms

**Mixed.** Ordinary Normal chain loops stages 1..5, resets on different admitted action/field exit and preserves continuity through recovery+2 action-clock seconds. Displaced Edge suspends/resumes the same stage and its remaining hits, pays dodge time and stamina, and preserves already delivered damage. In the selected model, a held Normal after the stage's Jump gate replaces the remaining montage with the nine-request Mirror on Water branch. That model does not add a separate .2-second delay. Neutral hold admits the same branch at neutral recovery. Plunge is one landing hit with authored airtime and height bonus. An authored successful Critical Dodge grants one Close Call, separate from entry counter success.

Finale at progress 0 creates the distinct self Eyes/entry and target Insight states. It does not replace all ordinary attack coefficients or give unlimited steps. Ordinary return from a distinct actor with a target and live charge consumes 1 Step; route priority is airborne→actual authored parry route→targeted Shift, otherwise non-damaging appearance if no target. A source server-only admission bypass does not waive client-model charges. The targeted Step uses the listed primary train, A2 condition and one final-counter result; untargeted ordinary appearance is not a hidden full AoE train. A qualified adjacent switch starts Support, then automatically admits the charged Step at the end of the QTE animation. An authored successful QTE parry can emit its own finisher and reward before the same transition. An ordinary same-actor switch never procs Entry, Support or a charge reset.

Under the selected dummy model, entry counter success is an explicitly assumed parry while its selected dummy is alive and Step is live before its final marker; it is not automatic on every switch. A0 no-counter entry has its 5 primary packets only. A2 may replace the missing successful counter's final result by its actual failed-counter permission, but never both successful and failed finishers. Record one `(cast,finisher)` token, consume permission on matching extra damage or 10 s expiry; a Linko cue grants that permission under its source marker/display conditions, not another attack or cooldown clear. Authoring a parry after the final event cannot retroactively recharge120 or move a missed packet. Target death/cancel/scene exit follow pending packet and paid charge rules.

Resonance→Echoes is stack replacement at Skill admission. Capture all consumed n/buffs/row choice for the active cast, retain new Support stacks for the next cast. Outside casting, states persist through field changes; no need for another character-wide form reset or hidden special resource. Normal3_3 and Branch5 each spawn one independent one-hit actor; field exit preserves those committed actors while cancelling later montage requests. Burst packets likewise are its 14 separate requests, not autonomous off-field attacks after an unrequested event. Insight target marks/accepted Discord cap debuffs retain their own stated clocks after source field exit; self charges and bonus last 30 World seconds. The distinct target 9999 setting at A3 does not extend the self admission handle. Every continuing cycle carries all these states.

### Recipients and dependencies

**Mixed.** Native DamageRange_Daffodill_* direct containers are uncapped full-coefficient AoE in the all-in-range dummy model for Normal/branch/plunge/riposte/QTE/Skill/Burst and actual targeted Phantom Step train. The Step requires a living locked target for admission (fallback lowest eligible if prior lock lost), then its bound ranges hit every eligible dummy; an untargeted non-damaging appearance does not fabricate one. Source actor target eligibility is evaluated per impact. Stable target indices order receipts; no division of coefficients by target count. One causal packet grants its listed channels once, not per recipient; self Support stacks, consumed entry charges and full-energy reward likewise once per cast/event. Target Insight count/lifetime, Break gauge/cap/transition and R6 remain per recipient and source.

Use [damage zones](../../shared/damage-and-stat-zones.md), [equipment](../../shared/equipment-builds.md), [energy/gauges](../../shared/energy-and-gauges.md) and [shared cycles/Break plus original base lookup](../../shared/cycles-and-break.md). Chaos+Psyche qualifies Nova, Chaos+Incantation Scorch; a real overlap emits the deduplicated Discord callback. The target profile supplies its actual Discord fraction for gauge loss, while Daffodil's separate cap effect uses its own 10% source coefficient/stack limit; no multiplying that fraction by an invented universal value. A target with no eligible Break bar may take ordinary HP damage without a Break event. Breakable scenarios require original capacity, gauge/acceptance and recovery duration/rate, carried across all periods. Apply each actual Break transition once, living party contributions then Daffodil A5 repeats, no global Broken vulnerability.

Implementation state: Normal/suspended stage/progress/continuation deadline; Ultimate/Cycle integer/carry/overflow; Resonance pool and cast snapshot; self Eyes/Step handle and 2 charges; per-target source Insight count/deadline and cap-reduction state; Skill/Burst CD/recovery/locks; explicit parry/riposte and ExtraParry permission generations; finite spawned actors/pending packet IDs; Broken target/R6 deadlines and contribution snapshots; source equipment windows. Expire ordinary buffs/marks before equal-time HP, settle direct HP/resource/gauge then new Break/R6/contributions/owner repeats, then next authored input. A cap-stat change can cause one Break but never repeat a dead target's transition or recursively trigger itself. These concrete rules preserve full dependencies without a native spatial or enemy-AI reconstruction.

### Continuing rotation

The [parry cycle](../../../../examples/daffodil-parry-cycles.nte) exercises qualified Support and Phantom Step. The [energy fixture](../../../../reviews/q10-energy-ledger/daffodil-zero-start-continuation.json) records the zero-start packet and resource calculation.

## Executable ordinary montage clock

The October player `Daffodill_Melee1..4` JumpSections bind grounded continuation at 253801, 469676, 1296686 and 744616 µs before local hit pause. Terminal restart uses AnySkill. The held branch and Displaced Edge still use their own admission and suspension policies, and launched Phantom effects keep their independent clock. The exact normal continuation after the Appear and displacement prefixes needs a distinct reachable section binding.

`daffodil.ordinary_clock_v1` binds Normal, ordinary/Echoes Skill and Finale under the selected source-coordinate timing model. Coordinates round once to nearest microsecond; a complete connected chain takes6001664 µs. Distinct causal packet groups expand every request across living dummies, grant native Charge once and add integrated owner-only lost progress once on a positive HP connection. Zero damage adds no pause or Charge. Normal continuity starts from actual recovery; self Eyes and target Insight apply at Finale admission, well before its 2849375 µs first HP request. Skill's cooldown starts at 182290 µs or Echoes110328 µs; interrupted pre-marker Skill takes the separate 3 s cancel cooldown. Replacement, field exit and defeat remove unreached montage events without resetting continuing ledgers. The independent Rust tests cover two continuing chains, three-dummy invariance, exact source contacts, late Finale, truncated-horizon failure and notify-owned Skill cooldown. Selected jump/skill cancels, suspended Dodge, secondary actions, Phantom Step and qualified Support are implemented in their owner routes; the source-coordinate timing remains a modeled implementation, not gameplay-timing measurement.

## Relative combat timer binding

`Daffodill_UltraSkill` Common.EndAbilitySkill at 5.099006 montage seconds. The simulator uses this serialized notify as the release point in `CINEMATIC_RELEASE`. That choice is a [clock model assumption](../../shared/clocks-and-action-timing.md#clock-model).

## Executable Phantom Step and qualified Support parry

`daffodil.phantom_step_v1` requires the ordinary clock, cancel and secondary-action models. Finale commit resets two finite Step charges for 30 s. A distinct-actor re-entry with a live charge selects the first living dummy and captures it for the whole train; it emits EntryAttack1, EntryAttack2, EntryAttack2_1, EntryAttack3, EntryAttack4, plus EntryAttack3_1 at A2. A live parry before the shifted final marker admits one captured-target AppearSuccess; otherwise the marker admits that same candidate only for A2 fallback. A positive finisher fills owner energy to 120 once. Charges are visible in the typed `daffodil.phantom_step_charges` resource and expire after 30 World seconds. Dead/expired targets, canceled routes, late parries and ordinary un-parried A0 Step do not grant the finisher reward.

When the secondary selector admits a qualified QTE on Daffodil re-entry, QTE takes priority over a simultaneous ordinary Step. With a live Step charge, the guarded transition uses the QTE's live action clock. Only an eligible pre-marker parry consumes an additional charge and extends recovery through the finisher marker. Same-time ordinary input is deferred until the transition and reached hit settle. Rust tests independently check exact Step damage with Finale Eyes and the +.80 passive, lowest-living-target selection, captured-target death, A2 fallback, one-time energy fill, unused-charge expiry, QTE parry success/failure/cancel and the exact-ready finisher boundary. The ten-second Linko ExtraParry permission remains outside this runtime model because the selected consumer is the same cast-scoped finisher and has no distinct damage output.

The same reached packet groups now bind exact Cycle under `combat.packet_cycle_accrual_v1`: Normal chain33.196, ordinary Skill10.098, Echoes10.100 and Finale0. Two chains yield66.392 Cycle and 39.804 Charge before caps; Cycle efficiency 2 instead yields 100 retained/32 overflow/.784 carry without changing Charge. Independent Rust checks cover an initially dead primary dummy, first living AoE delivery, positive-HP eligibility and separate carry/overflow. The legal native build retains these ledgers through aggregation and seeded replay. Only reached rows retain HeterochromeAdd in the typed table.

## Executable Jump, Skill cancels and interruption

`daffodil.action_cancels_v1` requires the ordinary clock and binds every Normal-stage Jump/Skill gate plus the listed ordinary/Echoes Skill and Finale Jump gates. Admission uses only already caused pause; an early ordinary input rejects without becoming an interruption. Accepted Jump cancels unreached requests and clears the Normal pointer. Explicit forced interruption cancels the active montage, releases recovery, applies 3 s cancel cooldown only before Skill's reached cooldown marker and otherwise preserves its original16 s deadline; it never refunds captured stacks or resets Insight. A replacement montage inherits the still-live remainder of the owner pause: interruption at 1110000 µs followed by Normal1120000 µs retains 33089 µs of the connected Skill-final pause, putting that new hit at 1338397 µs. Rust independently checks every Normal gate, pending-packet counts, pre/post-notify cooldown and completed-action no-op; native legal build cancellation retains aggregation and seeded replay. The live source model also supports paid Displaced Edge, suspended Normals, held, secondary and entry routes.

## Ordinary Normal chain

Five admitted ordinary Normal inputs advance stages Melee1 through Melee5 with multiplicities 1,2,6,3,7 (nineteen hits). The chain loops, retaining native effective talent projection including resonance_3.

### Caller-timed research scenario

A different admitted ability or field exit resets the chain; a same-actor switch does not. A gap greater than 2 seconds between input starts resets the chain; the exact boundary continues. This is a tested continuity convention pending animation/cancel evidence. Each stage delivers ordered coincident packets at the research primary impact timestamp; travel, AoE and animation intervals remain unresolved. See [`daffodil-normal-chain.json`](../../../../reviews/q10-game-action-binding/daffodil-normal-chain.json).

## Modeled input and recipient policies

- **Action timing profiles (`daffodil.skill_animation_profile_v1`, `daffodil.burst_animation_profile_v1`):** Action timing uses asset notify coordinates. For Skill (`Daffodill_Skill1`), `AnimNotify_TriggerCooldown` is at 0.182 s, gameplay events land at 0.197 s & 0.332 s (`Skill.1`), 0.670 s (`Skill.2`), 0.917 s (`Skill.8`), 1.000 s (`Skill.9`), and 1.106 s (`Skill.5`); cancel windows activate at 0.289 s (`BreakSkill_Jump`), 1.210 s (`BreakSkill_AnySkill`), and 1.713 s (`BreakSkill_Move`) with total duration 4.083 s. For Burst (`Daffodill_UltraSkill`), gameplay events land at 2.700 s (`EndAbilitySkill1`), 2.849 s (`UltraSkill.1`), 2.906 s & 2.960 s (`UltraSkill.3`), 3.050 s (`UltraSkill.2`), 3.100 s & 3.150 s (`UltraSkill.6`), 3.776 s–4.154 s (7 hits of `UltraSkill.4`), and 4.658 s (`UltraSkill.5`); cancel windows activate at 5.085 s (`BreakSkill_Move`), 5.086 s (`BreakSkill_Jump`), and 5.089 s (`BreakSkill_AnySkill`) with total duration 9.083 s.
- **Multi-target delivery (`daffodil.aoe_all_in_range_dummy_v1`):** Under the all-in-range dummy contract, declared scenario dummies receive the full packet train for Skill (8 hits: 2x `GE_Player_Daffodill_Skill1_Damage` + 5x `GE_Player_Daffodill_Skill2_Damage` + 1x `GE_Player_Daffodill_Skill5_Damage`) and Burst (14 hits: 3x `GE_Player_Daffodill_UltraSkill1_Damage` + 3x `GE_Player_Daffodill_UltraSkill2_Damage` + 7x `GE_Player_Daffodill_UltraSkill4_Damage` + 1x `GE_Player_Daffodill_UltraSkill5_Damage`) across all living dummies in ascending target_index order at the primary impact time. Spatial geometry, recipient caps, distribution and falloff remain unresolved.

## Current shared Break consumer

The [live shared Break consumer](../../shared/content-break-model.md#live-break-hp-contributions) binds Light Prism +.20, personal A6 DEF ignore +.15, the base Insight hit and mark consumption, A3 retention, A4/A5 extra-hit modifiers and R6 Chaos resistance through the owner adapters above. Independent runtime checks separate the Break bonus, DEF and target RES channels from ordinary ATK/crit/damage bonuses, preserve source/recipient captures and follow recovery/extension/death. The ordinary ExtraUnbalance fallback coefficient is not an additional packet on top of these true Break contributions. Native consumer proof and the remaining kit branches retain the limits stated in their owning sections.

## Executable source packet identities

Normal5 now uses two Melee5 and four Melee6 requests. Ordinary Skill preserves distinct Skill2/6/7/8/9 rows; Finale preserves Ultra1, two Ultra3, Ultra2, two Ultra6, seven Ultra4 and Ultra5. Phantom Step uses EntryAttack1/2/2_1/3/4 and A2-only EntryAttack3_1, followed conditionally by AppearSuccess; qualified Support preserves its QTE row. Only reached missing rows were added to the typed Rust damage table from the frozen cached source. Ultra6 is not an alias of Ultra2: at talent 8 the Finale coefficient is 13.712, producing7541.6 noncritical HP at 1000 ATK, DEF .5 and self Eyes+.10. Independent Rust packet identities and level 1/8/9 sums retain the manual adapter's timing boundary; the owner clock and selected Entry/Parry path now execute in native Rust. The existing Python verifier retains source-binding, CLI replay and complete WASM parity, with duplicate domain assertions owned by Rust.

## Action packets and owner effects

- GA_Daffodill_Melee public primary packet is GE_Player_Daffodill_Melee1_Damage. Native coefficients at Normal levels 1/8/9 are 0.167/0.286/0.309; category A/CHAOS metadata stays source-bound.
- GA_Daffodill_Skill public primary packet is GE_Player_Daffodill_Skill1_Damage. Native coefficients at Skill levels 1/8/9 are 0.409/0.701/0.757; category E/CHAOS metadata stays source-bound. on_cast delivers an 8-hit packet train (2x Skill1 + 5x Skill2 + 1x Skill5). At A1, grants +100% damage bonus to GA_Daffodill_Skill across all 8 hits.
- GA_Daffodill_UltraSkill public primary packet is GE_Player_Daffodill_UltraSkill1_Damage. Native coefficients at Burst levels 1/8/9 are 0.493/0.845/0.913; category Q/CHAOS metadata stays source-bound. on_cast enters Insight mode (30 s base, 9999 s at A3) which grants +10% damage bonus, and delivers a 14-hit packet train (3x UltraSkill1 + 3x UltraSkill2 + 7x UltraSkill4 + 1x UltraSkill5).
- Explicit `GA_Daffodill_Melee` packet inputs now include Branch1–Branch7 and EntryAttack1/2/4. Frozen damage rows name `GA_Daffodill_Melee`; public attack tips bind Branch1–5 and EntryAttack1/2/4, while Branch6/7 appear only in the frozen damage rows. Under `daffodil.branch_entry_direct_packet_inputs_v1`, a caller-selected packet resolves once at the admitted Normal coordinate and impact time. This direct API binding neither advances nor resets the ordinary Normal chain and excludes natural dispatch, multiplicity, animation/timing and target selection. Its separate direct-packet energy policy is documented below. If a caller supplies an explicit target `break_profile`, the separate shared `combat.unbal_value_as_target_gauge_v1` adapter can consume the packet's native `UnbalValue`; this does not resolve Daffodil-specific Break eligibility or effects. Native values and live hit modifiers still flow through the shared packet path.
- Resonance 3 activates at awakening >= 3 and adds +1 level to GA_Daffodill_Melee, GA_Daffodill_Skill, and GA_Daffodill_UltraSkill without manual overrides.
- Awakening 6 (Bloom in the Lake) ignores 15% of the target DEF when dealing damage.
- Canonical arbitrary awakening selections: Effect1 Skill damage, Effect3 Insight duration and Effect6 DEF ignore use selected identities; talent resonance_3 remains count-based. Existing unsupported owner mechanics remain pending; selection does not complete the kit.

## Direct Branch/Entry packet energy

The exact direct packet inputs use `daffodil.branch_entry_direct_packet_energy_v1`, separate from `daffodil.ordinary_hit_energy_v1`. Frozen `DT_SkillDamageData.ChargeAdd` values are Branch1–7: 0.722, 0.594, 2.42, 0.702, 0.984, 0.594 and 0.594; EntryAttack1/2/4: 0.579, 0.47 and 0.94. After positive HP loss on the aimed target, the model applies the [shared hit-energy rules](../../shared/energy-and-gauges.md#energy-recipients-and-packet-eligibility). A fatal hit qualifies. Zero HP loss, a missing/dead target or a cancelled packet grants nothing. Delivery-time recipient/source ownership and off-field delivery follow the tested shared policy. These eligibility, distribution and off-field rules are explicit tested assumptions for these exact direct inputs; frozen ChargeAdd does not establish native Branch/Entry energy dispatch. Natural dispatch, cadence, costs and target rules remain unresolved.

Receipt: [`direct-packet-energy-owners.json`](../../../../reviews/q10-energy-ledger/direct-packet-energy-owners.json).

## Open questions

- Native buffering for held inputs and the Displaced Edge attack-window lifetime remain unresolved. Skill1 and Skill2 establish ability-input gates but no independent direct switch opening. The simulator uses the Jump-derived switch assumption above.
- The shared Break consumer binds the modeled Insight capture and consumption. Exact native Break settlement, target selection and Insight writer ordering remain unverified.
- The direct Branch and Entry packets have their own positive-HP-loss energy policy. The corresponding natural dispatch and area caps remain source questions where the live bindings above do not reach them.
