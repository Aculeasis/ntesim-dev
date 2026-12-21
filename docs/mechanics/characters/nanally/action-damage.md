# Nanally

`character:1010` · Anima · Underboss and follow-up hits

[Damage](#damage-energy-esper-cycle-and-break) · [Timing and limits](#timing-and-limits) · [Effects](#skill-and-underboss)

[Held attacks and Dash](#held-attacks-and-dash) · [Follow-up accounting](#follow-up-accounting) · [Live queries](#live-queries)

## Damage, energy, Esper Cycle and Break

`DT_SkillDamageData` provides the [typed coefficients and packet values](../../../../crates/data/src/native_damage/nanally.rs). The hit counts below assume every direct packet lands.

| Action | Damage instances |
| --- | ---: |
| Five Normal stages | 1 + 1 + 3 + 7 + 2 |
| Heavy 1 | 2 |
| Heavy 2 | 3 |
| Heavy 3 | 1 |
| Aim | 1 |
| Plunge | 1 |
| Critical Riposte | 1 |
| Skill | 5 |
| Burst | 7 |
| Support | 1 |
| Underboss, Fair Duel, A3 | Per attack |

A held opener also contributes any direct Normal or Riposte hits it completes. Plunge height scales only the direct landing damage. A packet with positive settled HP loss grants its Ultimate Charge once across recipients. The owner gets the full raw amount and each eligible ally gets 0.6×, before their own Charge Efficiency. Cycle fills only the source owner's 100-point meter, using separate Cycle Gain Efficiency. Break applies to each hit dummy with an authored gauge. Underboss, Fair Duel and A3 follow-up damage grant none of those three gauges. A1 is a separate self-only energy grant.

The frozen dispatch maps bind direct Skill, Burst and Support to spheres with `MaxCount=10`. Normal, heavy, plunge and Riposte use ranges that inherit `MaxCount=10` from `BP_PlayerType_DamageBoxBase`. The simulator treats all living dummies as in range and uses declaration order with the designated player target first.

Direct area attacks select living recipients at admission and skip any defeated by delivery. Aim captures only the designated target. A fatal hit still qualifies for resource settlement. Each connected group applies its contact pause once. Fractional Cycle carry and overflow accounting survive spending and switching. A standard reaction switch needs a living designated target and spends 100 outgoing Cycle. See the [Cycle checks](../../../../crates/content/src/simulation/tests/nanally_cycle.rs).

## Held attacks and Dash

One held input owns its opener and all reached sections. Release exactly at a branch threshold prevents that transition. An admitted section completes unless cancelled. Cancellation drops unissued packets and notifications while preserving settled results and eligible independent effects.

| Held section | Progress must exceed | Next section |
| --- | ---: | --- |
| Normal 1, 2, 3 or 5 | 0.3, 0.35, 0.6 or 0.9 s respectively | Heavy 1 |
| Normal 4 | 0.9 s | Normal 5 |
| Critical Riposte | 0.9 s | Heavy 1 |
| Heavy 1 or 2 | 0.6 or 0.98 s respectively | Heavy 2 or 3 |

`GA_Nanally_Melee.JumpSectionMap` maps Melee5 to `SkillJumpSectionData_0`. Its hold check requires montage position strictly above 0.9 s. The 0.3 s check in `SkillJumpSectionData_6` belongs to AppearMelee. Both Normal 5 hits can therefore land before Heavy 1. With both contact pauses, the earliest branch takes 900,001 + (60,000 + 120,000) × 0.99 = 1,078,201 µs from Normal 5 entry.

The English and Chinese Basic Attack descriptions allow Heavy after Riposte. The 0.9 s Riposte threshold remains a fallback because `GA_Nanally_PerfectEvade` lacks a corresponding hold check. ExtraAttack3 has a possible loop to ExtraAttack1 above 1.1 s. Whether a continuous hold can repeat it is unresolved. The model retains the three-section limit in the description.

An admitted Dash preserves a fresh continuation and resets its two-second idle window at commitment. A new hold spends 200 ms before resuming Heavy 2 or 3. Taps and shorter holds take the Normal route. Jump, aim toggle, another ability, field exit, defeat and interruption clear continuation. Critical Dodge consumes stamina and gives one Riposte priority over the preserved section. See the [held input checks](../../../../crates/content/src/simulation/tests/nanally_held.rs).

[Plunge](../../../../crates/content/src/simulation/tests/nanally_plunge.rs) requires positive flight time and a height bonus in [0, 1]. AirAttack1 hits 50,170 µs after touchdown. Only the direct landing coefficient scales by one plus the bonus. Contact adds 60 ms at 0.01 actor rate. Landing recovery therefore takes 255,141 µs without contact or 314,541 µs with contact.

## Skill and Underboss

Skill starts its 16-second World cooldown at 425,571 µs of montage progress. Its five hits begin at 429,637 µs. Authority adds 30 percentage points of CRIT DMG at 429,917 µs. It lasts 12 World seconds at A0 and ends on field exit, defeat, expiry or removal. A6 samples combat state only at application. A live Authority can be ended via the Skill input after a separate two-second lock. This input selects the montage-free `GA_Nanally_RemoveSkill` utility. Removal preserves the ordinary cooldown, A5 stacks and Underboss.

Nanally must still be on field when Authority would start. An early switch lets the [outgoing Skill](../../shared/action-timing.md#redirect-skill-swaps) finish its hits and start its cooldown. [Hotori's recording](../hotori/time-stop-resource-and-cooldown.md) repeats the five hits during Time Stop without granting Authority, pressing RemoveSkill or restarting Nanally's cooldown. This follows the [field-exit condition](https://www.prydwen.gg/neverness-to-everness/characters/nanally) and the [reported replay behavior](https://mobalytics.gg/neverness-to-everness/characters/hotori-build-guide).

Burst spends 100 energy, starts a 15-second cooldown and deals seven direct hits before summoning Underboss. At 3,415,870 µs of progress the summon replaces any previous generation. Its ObjectLifetime runs for six seconds, or nine with A2. Its follow-ups use the Burst talent captured at summoning, while ATK and damage modifiers are sampled at impact.

| Coordinating input | Underboss damage packets |
| --- | --- |
| Normal stages | 1 / 1 / 2 / 3 / 2 |
| Heavy sections | 1 / 3 / 3 |
| Skill | 5 |
| Plunge, Critical Riposte, Support | 1 each |

Each row refers to a later qualifying input. The direct Burst and summon creation issue no Cat hit. Aim creates no Cat attack. Underboss costs no separate resource.

`player_010_nanally.NanallyLogicObj_0.CatEffectContainerMap` binds Cat Skill to its own sphere and Cat Support to `DamageRange_Nanally_QTE`, the same sphere used by direct Support. Each request independently allows ten recipients. The other Cat damage boxes inherit ten from `BP_PlayerType_DamageBoxBase`. Cat Melee 8 and 9 only request control effects.

At the first parent impact marker, the model selects up to ten living Cat recipients in declaration order and samples live stats. Owner defeat, expiry at the exact deadline or replacement cancels an outstanding request. Field exit preserves the summon and eligible dispatched children. See the [Underboss checks](../../../../crates/content/src/simulation/tests/nanally_underboss.rs).

## Follow-up accounting

The Cat damage effects and both `GE_Nanally010_Lv1_Damage` and `GE_Nanally010_Lv3_Damage` carry `Ability.Player.Nanally.XieTongDamage` in `InheritableAssetTags.CombinedTags`. They qualify for follow-up bonuses such as [Elyms's Ultimate](../elyms/action-damage.md). Only the Cat packets also carry summon damage.

Each performed Cat group with a living recipient counts once for A1 and A5 even when integer rounding leaves zero HP loss. Connected Fair Duel, A3 and Nanally-owned Hexed follow-ups also request those callbacks. Off-field and out-of-combat follow-ups cannot rebuild A5.

[Fair Duel](../../../../crates/content/src/simulation/tests/nanally_fair_duel.rs) keeps the triggering damage receipt and Authority command as causal parents. It takes the triggering recipient if living, otherwise the first living dummy. Nanally's own Cycle damage and a connected Fair Duel can trigger A3. A3 cannot trigger itself.

## Passives and awakenings

| Unlock | Combat effect |
| --- | --- |
| Breakthrough 2 · More Than Passionate | New party Blossom Buds capture ten Vita Pistil emissions at 1-second intervals, starting one second after birth. Each Bud retains its reaction owner’s level and Cycle Intensity. Additional Buds use the same schedule. The shared cap and oldest-first replacement still apply. |
| Breakthrough 4 · Fair Duel | While Nanally is active with Authority, settled party Esper Cycle damage can trigger a single-target follow-up every 2 seconds. It scales with Normal talent (60% ATK at level 1). |
| A1 | A qualifying follow-up grants 2.5 raw Ultimate Charge to Nanally, subject to Charge Efficiency and a shared 1-second cooldown. |
| A2 | Underboss lasts 3 seconds longer. |
| A3 | With Authority, Nanally's damage can trigger a single-target Normal-scaled follow-up (50% ATK at level 1) with a 1-second cooldown. |
| A4 | Underboss packets gain 100 percentage points in the damage-bonus zone. |
| A5 | Follow-ups add 2% base-ATK scaling per stack, up to 20%. The stack effect is infinite and clears on field exit, combat exit or defeat. Its configured 15-second magnitude does not set expiry. |
| A6 | Authority captures a 15-second duration in combat or 20 seconds outside combat. |
| Resonance 3 | Three selected awakenings add one level each to Normal, Skill and Burst. |
| Resonance 6 | Six selected awakenings add 15 percentage points of general damage bonus. |

The passive and awakening bindings come from `DT_CharacterAbilityEffectConfig`, `DT_ReactionExtendDataTable`, `1010AwakenEffect` and `DT_NanallyEffectFigure`. B4 binds `Buff_Nanally010_Level1` and A1 binds `Buff_Nanally010_Passive2`. A5 uses the duration policy and stack limit of `Buff_Nanally010_Lv5_AtkUp`. The model counts one performed Cat group for A1/A5. The native shared `Con_Nanally_Lv5` receives damage events, so the counting unit for multi-hit and multi-target follow-ups remains unverified.

## Live queries

`.nanally.authority.active` and `.nanally.underboss.active` become false at their deadlines. `.nanally.mods.authority` and `.nanally.mods.underboss` return zero seconds when inactive. `.nanally.aiming.active` reads current aim state.

## Timing and limits

The [simulator ignores these client immunity windows](../../shared/incoming-damage-harness.md#scope-of-scripted-hits).

- `GA_Nanally_Evade` and `GA_Nanally_PerfectEvade` use the shared [Dodge windows](../../shared/incoming-damage-harness.md#immunity-and-field-exit). Other actions can start during protection. Defeat ends both windows.
- Riposte's `Melee.2` at entry adds `Buff_ExtremeEvade_Property_Long` for up to one World second. Its ability removes this effect at `Common.EndAbilitySkill` (666,871 µs of progress) or earlier cancellation. A positive hit adds 300,000 × 0.99 = 297,000 µs, moving removal to 963,871 µs without other pauses. The separate Critical Dodge window can outlast an early cancellation.
- `GA_Nanally_UltraSkill` applies the infinite `Buff_UltraSkill_ImmuneDamage` and removes it at the cinematic release marker or earlier ability end. Support lists the inherited `GA_QTEBase` grant in `ActivatedRemoveGEs`. The activation order is unknown. Inherited removal targets `Common.EndAbilitySkill` at 1,173,864 µs.

- The [action clock](../../../../crates/content/src/characters/nanally/clock/profile.rs) projects montage offsets at rate 1 through actor-local contact pauses. Grounded Normals 1–4 use the `BP_JumpSection` start plus `nFrame / 60` seconds to model the next section's opening. The notify end is exclusive. After it, ordinary recovery applies and the two-second chain reset still governs stage selection. Normal 5 uses completion to restart. Existing hold checks still apply to buffered or held inputs.
- **Normal 2 → 3 is provisional.** In `Nanally_Melee_002`, the Melee3 notify starts at 0.15842646 s, specifies 9 frames and ends at 1.1503866 s. Its `JumpSection_Con_Lacrimosa_HaveModA.CanApplyEffect` returns whether the montage owner has `Buff_Lacrimosa_GiveMeleeModA`. A recorded ground chain without Lacrimosa advances too quickly for the 870241 µs completion gate. Applying the adjacent sections' frame rule gives 0.30842646 s, which the model rounds up to 308427 µs. The actual client path and earliest press remain unverified because damage displays can lag contacts. This fallback applies only to Nanally's next grounded Normal regardless of party composition. It grants no form effect and leaves Lacrimosa's own transitions unchanged.
- Ordinary front Dodge opens Skill at progress zero and Jump at 99015 µs. Critical front Dodge opens Skill at 408630 µs and Jump at 99014 µs. These are voluntary `BP_CanBreakSkill` windows in `Nanally_EvadeForward` and `Nanally_PerfectEvadeFront`. Paid Dodge stamina and cooldown still apply. The Dodge-to-Normal and Critical Dodge-to-Riposte notifies carry frame and trigger-delay inputs whose native interaction remains unresolved. Their timing retains the existing fallback, and back Dodge has separate client windows outside the modeled front inputs.
- The held branches use the authored real release. Heavy 2 and Riposte open Skill at progress zero, and Riposte also opens Jump at zero. The Riposte protection effects and voluntary input windows use separate asset bindings. The [Riposte follow-up](../../shared/action-timing.md#grounded-normal-after-riposte) opens Normal 3. Heavy 3's restart still has an unresolved trigger delay. Plunge landing starts a separate action clock at authored touchdown.
- QTE and Burst retain their direct `BP_CantChangePlayerNS` locks through 1083416 and 3583025 µs of montage progress. Burst input also waits for cinematic release. Direct switch after a grounded Normal, held branch, Aim, Dodge, Riposte, Skill, Plunge or plain entry lacks a confirmed exact opening marker. Skill follows the [shared Skill switch rule](../../shared/action-timing.md#redirect-skill-swaps). Other actions keep their completion or input-lock fallbacks. `AnySkill` binds ability recovery and the Move marker is used by the existing movement fallback.
- Aim settles at the `Branch.1` projectile request in `Nanally_BranchAimFire` (`Fire_LoopAim`, 16,957 µs). The separate `Nanally_BranchEnd` montage (`Fire`) requests it at 0.016957164 s. Flight and native Aim entry/exit remain unresolved, as do the separate `Appear`, `AppearMelee` and parry-entry selectors.
- Cat montages carry independent hit markers. `NanallyCatSkill` starts its first hit at 48.290 ms of Cat montage progress, while the simulator settles all five Cat hits at the player's first Skill impact. The mapping from Cat montage progress to combat time, cancellation and some Cat recipient rules still need runtime evidence.
- Settled hits and committed costs survive legal cancellation. Pending owner montage deliveries and unlaunched modeled Cat groups cancel with their action. Underboss itself keeps its clock, generation and Nanally attribution through field exit. Authority and A5 clear on exit. The saved notify data leaves the fate of an independently playing Cat montage after its owner exits unresolved.
- New Buds currently require a living Nanally. Her passive's native global carrier has `CheckSourceDeath=false`, so eligibility for new Buds after her defeat remains uncertain.
- `Buff_Nanally_ExtraAtkTimes` and `GE_Nanally_CallElement` exist in the assets. The inspected combat montages and awakening bindings do not establish an active caller for their counter or projectile routes. The model omits both.
- Wall-running and Underboss's pull require geometry. Plunge uses authored flight time and height bonus. No explicit Parry route or distinct approach/entry Normal is modeled.

## Relative combat timer binding

`Nanally_UltralSkill` releases cinematic pause at its `Common.EndAbilitySkill` marker, 3.584608 montage seconds. Admission opens the pause, and interruption or defeat can end it earlier. Buffs and Underboss follow their respective clocks. See [shared clock composition](../../shared/clocks-and-action-timing.md).
