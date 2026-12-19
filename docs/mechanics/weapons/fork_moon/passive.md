# Stellar Veil

`weapon:fork_moon` is an Orange Arc for Group Three. Its passive is Aqua Astra.

## Simulator behavior

`weapons.moon_v1` adds the Psyche bonus to the additive damage zone. A
connected Psyche hit grants a stack after damage, and all packets and targets
share the wearer's cooldown. Same-time sibling hits settle before the proc.
Each accepted grant refreshes the group's five-second world-time clock,
including at cap. Switching preserves the stack group and cooldown. Expiry
precedes equal-time hits. Global
release availability remains unverified in the frozen catalog.

## Open questions

Native event delivery, stack refresh and expiry ordering, and which events end the tier buff remain unverified.

## Refinement scaling

The tooltip grants wearer Psyche DMG and a Crit DMG stack when the wearer
deals Psyche DMG, up to 10 stacks and one grant per 0.1 seconds.
`DT_ForkUpgradeStarDataTable` binds each tier to the corresponding
`Buff_Fork_Moon_Lv1` through `Lv5` and three rows in `CT_ForkBuff`.

See [refinement parameters](../../shared/weapon-refinement-values.md) for the tier values.

## Client evidence

All five tier buffs add
`DamageUpPsycheBase`, register `GameplayCue.Common.Fork.Moon`, and remove
up to 10 wearer stacks of `Buff_Fork_Moon_Effect` when the tier buff ends.
The timed effect adds `CritDamageBase`, aggregates by target, and caps at 10.
The two `Cau_Fork_moon` magnitude calculations select their curve values by
the applied tier buff. The separate `Buff_Fork_Moon_CD` cooldown marker in the
expansion export lasts 0.1 seconds, caps at one per source, and never refreshes.

`GC_Buff_Fork_Moon` binds
`AsyncTaskCharacterAttacked` to the wearer. Its event graph checks that
the instigator lacks `Buff_Fork_Moon_CD` and that `GetGEDamageType` on
the damage effect returns 5 (`DAMAGE_TYPE_PSYCHE`). It applies the stack
and then the cooldown to the wearer. This branch has no critical-hit
requirement. The stack effect reads `buff_moon_CD` for its five-second
lifetime. The separate cooldown marker controls how often a hit can grant
a stack.

## Checks and calculations

The continuing Aurelia scenario checks all five tiers against independent
damage calculations. Legato's fourth-stage hits exercise the cooldown across
distinct timestamps. The scenario reaches cap twice, with expiry while
Aurelia is off field. At 10 stacks, a baseline 1.50 critical multiplier
becomes 1.70 at T1 or 1.86 at T5. [Scenario](../../../../examples/stellar-veil-critical-cycles.nte) ·
[Aurelia timing](../../characters/aurelia/action-damage.md#public-timing) ·
[Rust checks](../../../../crates/content/src/simulation/tests/weapon_critical_cycles.rs)
