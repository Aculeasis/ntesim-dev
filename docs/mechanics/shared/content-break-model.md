# Target gauge and Broken state

A dummy needs an explicit Break profile. This page covers gauge loss, Broken duration and HP damage in the content runner. See [Cycle reactions](cycles-and-break.md) for switch triggers and [Break values](cycle-source-findings.md#global-break-base-curve-source) for the source curve.

## Bounded model

`GameTargetConfig.break_profile` requires positive `capacity`, exact `current_gauge` in `[0, capacity]` and positive `broken_duration_us`. The [target declaration](dummy-targets.md#break-and-incoming-damage) resolves capacity before simulation. Duration in seconds must convert exactly to whole microseconds. Without a profile the target has no gauge.

Under `combat.unbal_value_as_target_gauge_v1`, a connected hit schedules gauge loss only if its exact damage is positive before HP rounding and the target survives. At `ReactionOrBreak` settlement, subtract the following amount, capped at the remaining gauge.

`UnbalValue × (static efficiency + live bonuses + packet bonuses) × incoming multiplier`

- [Native damage rows](native-damage-values.md) preserve `DT_SkillDamageData.UnbalValue` exactly. Missing and explicit zero both remove no gauge but remain distinct in receipts. Native units, hit eligibility and efficiency rules remain unverified.
- `break_efficiency_multiplier` represents `UnbalAccrueEfficiencyBase` and defaults to one in older explicit scenarios. DSL and manual builds reject Break Efficiency additions. Live `break_efficiency` follows recipient, stacking, expiry and source-lifetime rules. Zero efficiency removes no gauge.
- [Daffodil's Skill](../characters/daffodil/effects.md#resonance-capture) captures up to two Resonance stacks at admission, each adding 1.25 at A0 or 2.50 with A1. Only Skill gauge loss receives this bonus. Normal, QTE, Burst and Break HP damage are unaffected.
- The incoming multiplier defaults to one. [Adler's Temperance](../characters/adler/action-damage.md) can raise it to 1.10. Ordinary damage bonuses, BI and Broken damage bonuses do not scale gauge loss.

For example, `(1/3) × (3/2) = 1/2` gauge loss. With two live bonuses, `1/2 − (1/6) × (1 + 1/2 + 1) = 1/12` remains. Expiry, recipient change or death of a WhileAlive carrier leaves 1/3 instead. Snapshot buffs survive carrier death.

Reaching zero while unbroken starts a new Break generation, schedules HP contributions and applies `ntesim.status.broken`. The tag enables effects such as [Film - MANISH](../../../reviews/q1-jiaojuan/break-integration-model.json) without granting inherent vulnerability. Recovery removes the tag and restores the current capacity.

`broken_duration` is the World time to refill the original capacity. At depletion, scale it by `current capacity / original capacity` and round up to the next whole microsecond. Mammon's `UnbalMax = 50` and `UnbalReduceReset = 5` agree with the observed refill rate of about five units per World second at both 50 and 40 capacity. A ten-second profile therefore takes eight seconds with two [Blade Draw](../characters/daffodil/action-damage.md) stacks. A subsequent cap change keeps the scheduled deadline, an assumption for changes during recovery.

A connected positive-damage hit by a [Bohemian Rose](../weapons/rose/passive.md) wearer on a living Broken target can extend the tag and recovery together once per generation. [`weapons.rose_break_extension_v1`](../../../reviews/q1-rose/break-extension-model.json) ignores the stale recovery event and queues the new one only within the scenario horizon.

## Live Break HP contributions

[Decomposer](../weapons/dustbin/passive.md#simulator-behavior) triggers on a positive gauge decrease before BI capture, including partial and off-field reductions. Its wearer-only BI buff lasts 10 s with a 20 s cooldown, both on the real settlement clock.

`combat.live_break_damage_v1` snapshots all eligible actors and target parameters together after Broken admission. Each living deployed actor contributes once in slot order, followed by extra hits in source-slot order. Switching or source defeat preserves pending contributions. Target defeat cancels the rest.

The [Break formula](damage-and-stat-zones.md#5-break-healing-and-shields) uses the **original** capacity even if the live cap falls from 30 to 3.

`base(level) × (1 + BI/300 + Break_bonus) × (original_capacity/3) × DEF × source_element_RES × special`

- Reports retain `base_break` from the [level 1–80 values](../../../crates/content/src/simulation/break_damage/values.rs) of `UnbaldamagePara`. Static `break_intensity` uses `UnbalIntensityBase` points. Live BI and `def_ignore` use the same stack, expiry, recipient and living-source checks as other buffs.
- At the transition, evaluate each contributor's DEF ignore against this target, including personal states and owned marks. A bonus specific to an individual attack stays with that attack. Combine team RES ignore with the contributor's applicable elemental penetration, including the live [Diabolos](../sets/diabolos/passive.md) value for Chaos.
- Film - MANISH and Black Tome each add wearer BI once. A living [Danzaburou](../weapons/tuansanlang/passive.md) wearer grants the same-element aura even off field if at least three deployed slots share that element, including the wearer. Only the strongest eligible aura applies.
- Daffodil's Light Prism adds 0.20 Break bonus and A6 adds 0.15 DEF ignore. Her [own Insight mark](../characters/daffodil/effects.md#target-insight-and-break-capture) grants one extra hit. A3 preserves the mark, A4 adds 0.15 Break bonus per stack to extra damage and A5 sets extra hits equal to stacks. [R6 Chaos reduction](../characters/daffodil/effects.md#broken-linked-r6-resistance) applies before capture, survives Rose extensions and clears on recovery or death. The triggering hit uses pre-Broken resistance.

Each contribution consumes a separate `ReactionOrBreak` event under normal work limits and rounds once at HP settlement. `hit_receipts[].break_contribution` records owner, causal command, generation and model provenance with zero ordinary scaling. Break uses no ordinary ATK, crit, damage bonuses, critical RNG, Ultimate/Cycle/gauge grants or ordinary hit callbacks. Black Tome Arc callbacks follow their own queue rules. Lethal damage runs target-defeat callbacks once before clearing reactions and Temperance. Failed or limited runs cannot enter successful comparisons.

At level 80 with BI 300, cap 30, DEF 1080 and source RES 0.20, `3603 × 2 × 10 × 0.5 × 0.8 = 28,824` even with ordinary bonus 9 or crit bonus 99. With Light Prism and zero RES, BI 0 gives 21,618 and BI 300 gives 39,633. At BI 0 a total Break bonus of 0.50 gives 27,022.5.

## Evidence and limits

`BP_HTAbilityDataAssetSet.UnbalBreakStaticData` names `UnbaldamagePara`, sets `UnbalMaxCoef` to 3 and `UnbalIntensityCoef2` to 300, and points to `Buff_Tenacity_damage` for damage. Its execution uses `DamageExecutionCalculation`. The curve in `DT_GlobalCommonData` matches the [earlier reference](cycle-source-findings.md#global-break-base-curve-source) at every level. The asset identifies the curve and coefficients. Character level as the lookup key, the arithmetic and contributor selection remain model choices.

The same asset sets `QTEAffectRestrainUnbalSpeedCoe` to 2. Its `RestrainUnbalBarDataTable` points to `DT_SkillRestrainUnbalData`, where every damage type and bar pairing has `RestrainUnbalSpeed`, `RestrainUnbalCoefficient` and `RestrainDamageCoefficient` of 1. The native condition for applying the QTE coefficient remains unknown. An anonymous dummy has no declared restraint pairing. With both efficiencies at one, a Support packet with `UnbalValue` 2.5 therefore removes up to 2.5 gauge units.

The [research harness](reaction-and-break-harness.md) uses caller-supplied shred and five-second fixture recovery. The content runner infers no enemy profile, modifiers, Boss identity or recovery behavior.

## Scripted gauge changes

`set target.tN.break_gauge = expression;` sets the absolute gauge of a living, unbroken target with an explicit profile. The exact value cannot exceed the live gauge. Zero triggers the same Broken transition, team callbacks, capture and recovery. Assignment bypasses efficiency and wearer gauge-damage callbacks, costs no actor resources and produces no attack or critical roll. It preserves any pending montage packets and RNG state.

For example, a script can leave exactly 59/2 gauge, then trigger Break at 0, 1 and 2 s with one-second recovery before each equal-time input. Two level 80 contributors at BI 0, including an off-field actor, can each deal 14,412 per generation for `3 × 2 × 14,412 = 86,472` total.
