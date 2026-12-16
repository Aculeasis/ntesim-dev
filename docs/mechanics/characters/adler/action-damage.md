# Adler

`character:1033` · Incantation · Blessing shields and Scorch

[Damage](#damage-and-resources) · [Timing](#timing) · [Effects](#effects-and-passives-specification) · [Limits](#limits)

Adler is `character:1033`. Packet coefficients and resource inputs come from the installed client's `DT_SkillDamageData`. Timing and routing use `GA_Adler_*`, their montages, `DamageTriggerActorDataTable`, and `BulletActor_AdlerUltraSkill`. Progression effects use `1033AwakenEffect`, `DT_AdlerEffectFigure`, `DT_CharacterAbilityEffectConfig`, and the corresponding carriers.

## Damage and resources

All packets deal Incantation damage. The coefficients below are level 1; runtime uses the native talent arrays. Each connected causal packet grants Ultimate Energy and Esper Cycle once after positive HP loss, including a lethal hit. Each recipient settles its own Break. Ultimate Energy uses the shared recipient efficiency and Incantation team distribution (0.6 to each eligible ally). Cycle accrues only to the source with its own multiplier and carry. Adler's Ultimate capacity and Tranquility cost are 120.

| Action | Level 1 per hit | Ultimate | Cycle | Break |
| --- | ---: | ---: | ---: | ---: |
| Normal 1 | 20.1% ATK | 1.254 | 2.095 | 0.248 |
| Normal 2 | 57.7% ATK | 3.599 | 6.010 | 0.712 |
| Normal 3, each of two shots | 15.4% ATK | 0.963 | 1.608 | 0.191 |
| Normal 4, first | 21.9% ATK | 1.364 | 2.278 | 0.270 |
| Normal 4, second | 23.1% ATK | 1.440 | 2.405 | 0.285 |
| Normal 4, third | 74.6% ATK | 4.659 | 7.780 | 0.922 |
| Normal 5 | 87.5% ATK | 5.458 | 9.115 | 1.080 |
| Liberation (Aim) | 10.4% ATK | 0.700 | 1.100 | 0.100 |
| Ignorance (Plunge) | 36.0% ATK before height bonus | 2.300 | 3.800 | 0.500 |
| Revelation (Critical Riposte) | 176.0% ATK | 4.400 | 7.300 | 2.500 |
| Pristine Reflection (Support) | 200.0% ATK | 6.100 | 0 | 2.500 |
| Evil's Bane (Skill3), two hits | 70.0% DEF | 0 | 0 | 0 |
| Evil's Bane (Skill2), one hit | 70.0% DEF | 4.000 | 6.700 | 0.800 |
| Evil's Bane (DoT), ten ticks | 20.0% DEF | 0 | 0 | 0 |
| Tranquility (Sunya), five strikes per target | 100.0% DEF | 0 | 0 | 0.500 |
| Tranquility (Sunya rebound), five strikes | 100.0% DEF | 0 | 0 | 0 |

A full Normal chain lands eight hits for **315.7% ATK at level 1, 19.700 Ultimate Energy, 32.899 Esper Cycle, 3.899 Break and eight Karma** before multipliers or caps on a single surviving dummy. Normal 3 fires twice, once per `Melee.3` event. Including all three Normal 4 hits gives `2.095 + 6.010 + 2 × 1.608 + 2.278 + 2.405 + 7.780 + 9.115 = 32.899` Cycle, consistent with the displayed 33.

Normals 1, 2 and 4 use the 12-target melee cap. Normals 3 and 5 and Aim use the designated recipient. Skill selects up to 20 living dummies, aimed target first.

The damage effects' `InheritableAssetTags.CombinedTags` classify Skill2, Skill3 and both Sunya strikes as `State.Damage.Summon` alongside their Skill or Ultimate tags. Exe's A4 therefore adds 10 percentage points of damage bonus to those hits. The periodic Skill carrier has `State.Damage.Dot` and receives no summon bonus. Ignorance has `State.Damage.Melee` even though its damage source category is X.

Karma is an integral pool from 0 to 20, initially zero unless authored. Each connected Normal or Plunge packet grants one stack. Aim grants two. The pool persists across switches and waits. Evil's Bane consumes it once and applies +2% final Skill damage per consumed stack (+3% with A2). The native `AdlerSkill_DamUp` calculator adds the A2 curve's 1 percentage point to the normal 2%. Each cast carries its own snapshot. The DoT uses live DEF, Critical DMG and target modifiers with fixed 50% Crit Rate. A new periodic carrier replaces the previous train only on its own recipients. [Zankou's spread](../zankou/vile-ash-dot-coefficient.md) copies the donor's cast and Karma snapshot. A live recipient keeps its tick phase, while a new recipient joins the donor's phase. Installed ticks keep Adler as their source after switching and stop on his defeat or their target's defeat.

Ignorance uses the Normal talent. The [primary-first caps](../../shared/dummy-targets.md#recipient-caps) are 12 for Ignorance and Pristine Reflection and 10 for Revelation. Against 13 surviving dummies, Ignorance therefore grants 2.300 Ultimate Energy and one Karma while dealing 0.500 Break to each of 12 recipients.

## Timing

Authored times are rate-one montage projections in seconds. Cooldowns and periodic intervals use World time. Source packet research can supply explicit timings.

| Action | Contacts or markers from admission | Next ability |
| --- | --- | ---: |
| Normal 1 | 0.157023 | 1.080578 |
| Normal 2 | 0.092509 | 0.867303 |
| Normal 3 | 0.117474, 0.558760 | 1.384166 |
| Normal 4 | 0.236220, 0.481731, 0.734005 | 1.397777 |
| Normal 5 | 0.599557 | 1.002205 |
| Liberation | 0.052044 | 0.500000 |
| Ignorance | 0.050169 after declared landing | 0.195412 after landing |
| Revelation | 0.349299 after the Normal input following a paid Critical Dodge | 1.054915 plus 0.297000 on a connected hit in authored timing |
| Evil's Bane | Cooldown begins at 0.049439 (16 s). Karma at 0.066641. Skill3 hits at 0.084078 and 0.333907. Blessing at 0.574703. Skill2 hits at 0.683512, including the actor's 0.1 s spawn delay. | 0.851610 |
| Tranquility | First strikes at 2.185103. Rebound and selected A1/A5 callbacks at 2.343074. Swap at 3.034063. Cooldown 20 s from admission. | 3.082138 |
| Pristine Reflection | 0.683333 after qualified entry | 1.040435 before connected hitstop |

Evil's Bane starts its DoT when Skill2 arrives. The tooltip reads the 1 s `DT_AdlerEffectFigure/Adler_SkillDam_Period` curve. `GE_Player_Adler_Skill_Damage` multiplies that curve by `Period.Value = 0.99` and sets `bExecutePeriodicEffectOnApplication = false`. With a 10 s duration, ten ticks fall at 0.99 through 9.90 World seconds after arrival. For a cast at zero without pauses, the first tick lands at 1.673512 s, the last at 10.583512 s and the effect expires at 10.683512 s.

A one-second interval would also yield ten ticks if the expiry instant were inclusive. The configured interval places the last tick 100 ms earlier, which can affect a buff expiring near that hit. Actual delivery times and any compensation for scheduling delays remain unmeasured.

Tranquility captures living targets at admission, with a rebound selected only for a sole living dummy. The rebound uses the projectile's `ReboundEffectContainer` row `UltraSkill_Damage1`.

### Follow-up inputs and direct swap

At rate one, `BP_JumpSection` start plus `nFrame / 60` gives Normal advances at 0.298851, 0.217282, 0.750448 and 0.915867 s, after the outgoing contacts or launches. Normal 5 restarts at 1.002205 s. Approach, swap-entry and Branch selection are outside the grounded profile.

`GA_Adler_UltraSkill` selects `Adler_UltralSkill` and sets `StartLimitChangePlayer` for `Default`. The cinematic release at 3.025935 and the `BP_CantChangePlayerNS` endpoint at 3.034063 precede the 3.082138 general input gate. Direct swap now uses the switch endpoint while the same-owner follow-up still uses ordinary recovery. Both Sunya volleys and the modeled awakening callbacks have settled by the switch endpoint. `GA_Adler_QTE` inherits the `QTE` start switch limit from `GA_QTEBase`; `Adler_QTE` supplies its own 1.003719 switch endpoint and 1.040435 general gate, with the existing 0.320000 connected dilation projection on both. The World switch cooldown and incoming Support qualification are checked separately at admission.

`GA_Adler_PerfectEvade` in `Atk` applies Revelation's direct damage at `Adler_PerfectEvadeAtk`'s `Melee.1` request. The earlier `Melee.2` request applies the owner's defense carrier. The damage effect supplies 0.3 seconds of attacker dilation at 0.01 speed, so the authored model extends recovery once by 0.297000 on the first positive hit. World time continues during that extension. The immediate `Skill` and `Jump` break labels, and the separate delayed `Meleepre` section, leave native voluntary admission and dispatch during the defense carrier unresolved. The simulator keeps the existing completion fallback for those reached follow-ups and models no outgoing standalone Jump input for Adler.

The Aim-shot loop has no earlier bound transition. The Aim-exit shot and ordinary dodge sides need distinct montage dispatch from their current public approximations. The Plunge gate is measured from the selected landing, without converting a grounded Normal transition into a plunge input. `Adler_Skill` has a Jump label before its second direct request, Blessing and the delayed actor's creation. Native Jump admission, Skill cancellation cooldown and the fate of a spawn already requested at that transition remain open. Source timing provisionally admits a switch from Adler's Skill at its Jump marker of 108602 µs on the caster clock. It keeps the original requests for the second hit, Blessing and the delayed actor. The other actions retain their completion fallbacks. Installed Blessing and Skill ticks keep Adler's ownership after a legal swap, with ticks on the World clock.

## Relative combat timer binding

`Adler_UltralSkill` releases the simulator's cinematic pause at `Common.EndAbilitySkill` (3.025935 montage seconds). See [shared clock composition](../../shared/clocks-and-action-timing.md).

## Effects and passives specification

| Progression | Executable rule |
| --- | --- |
| B2 Temperance | Each new Scorch application or ordinary refresh rolls one target debuff independently. Zankou's resonance refresh of an existing Scorch preserves the snapshot and skips the roll. Each lasts 15 World seconds and refreshes only itself. Outcomes are −20% original ATK, −10 percentage points of Physical/Esper/Mental resistance, or +10 percentage points of incoming Break efficiency. Only a living Adler starts new rolls. Ticks do not reroll. Applied debuffs survive his switch or defeat until their own expiry or target defeat. Authored incoming damage is independent of dummy ATK. |
| B4 Righteous Heart | +20% of Adler's base DEF, including off field. |
| A1 Form | Tranquility grants 20 Karma, capped at 20. |
| A2 Sensation | Consumed Karma contributes 3% final Skill damage per stack. |
| A3 Perception | Adds 20 percentage points of shield efficiency for Blessing. |
| A4 Formation | When damage depletes Blessing, its owner absorbs additional overflow for that hit, up to 50% of live Adler DEF, rounded to the nearest integer. |
| A5 Discernment | Tranquility refunds 20 flat Ultimate Energy to living Adler, preserving fractional carry. |
| A6 All Forms Are Void | Blessing lasts 12 World seconds instead of 8. |
| R3 Cleanse | +1 effective level to Normal, Skill and Burst after any three awakenings. |
| R6 Enlightened Guardian | A living Adler's positive, nonexpired Blessing enables +10 percentage points of Incantation damage bonus for the living party. |

Blessing snapshots Adler's live DEF at the shield marker. Its capacity is the rounded product of `flat[talent] + coefficient[talent] × DEF` and `1 + outgoing Shield Efficiency + A3 bonus`. The [typed curves](../../../../crates/content/src/characters/adler/values.rs) include all 13 talent levels. At Skill level 8 with 1000 DEF and no shield efficiency, it absorbs 3084 damage, or 3701 with A3. One pool follows the current living active actor, keeping its capacity and expiry on swap. Recasting replaces that source's shield.

## Limits

- Normal hitstop and projectile travel remain outside this projection. The model uses launch markers for both Normal 3 shots. `BulletActor_AdlerUltraSkill.StageTargetTypeMap` uses `LockRange_Adler_UtraSkill_Search` with `MaxCount = 10` during tracking. Whether a Sunya can search again after ten targets and when it decides to rebound need an in-game trace. Tranquility follows the description's all-target scope.
- Blessing uses one transferable pool. Native shield rounding, shield-efficiency composition, exact recipient handoff, and A4's overflow settlement need incoming-hit observations. The Shield cue reads its target ASC; native assignment of that target through switches remains unverified. R6 follows the active pool in the simulator.
- Temperance uses uniform seeded outcomes. The client lists three candidates without weights. Native odds and cleanup on Scorch expiry need observation.
- Skill keeps the selected three initial damage requests. The short description describes one area attack, while the montage and actor routes distinguish the two Skill3 requests and the Skill2 arrival. The exact delivery and contact order are unverified in-game.
- Adler uses continuous combat across repeated rotations. The native Karma carrier's removal on explicit combat exit is outside his authored action set.
