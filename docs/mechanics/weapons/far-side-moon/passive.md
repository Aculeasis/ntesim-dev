# Far Side of the Moon

`weapon:fork_prism` is an Orange, Group Two Arc. Its exclusive pairing with
Akane Rin affects the Arc's appearance. Combat eligibility follows Group Two.

## Simulator behavior

The wearer always has the full Crit Rate and Redirect Skill bonuses. The first
Skill gets the full bonus even after a long idle period. Basic Attacks do not
build or refresh the Skill bonus.

Each successful Redirect Skill admission grants the wearer a single 15-second
window for Basic Attack and Lakshana damage. A recast refreshes the window
before same-time hits. Switching preserves it. World pauses extend the deadline
and expiry precedes equal-time hits.

Skill damage uses `State.Damage.Skill` and Basic Attack damage uses
`State.Damage.Melee` or `State.Damage.Branch`. The simulator also accepts
categories E and A respectively as proxies. During the window, all Lakshana
hits gain the additional element bonus. The bonuses add in the same damage zone.

## Refinement scaling

Each Gravitide row in `DT_ForkUpgradeStarDataTable` binds the wearer-local
`Buff_Fork_Prism_Lv1` through `Lv5` and selects four percent curves and a
15-second duration from `CT_ForkBuff`.

Crit Rate and Lakshana DMG use separate curves for the wearer's tier.
At T2, [linear interpolation](../../shared/weapon-refinement-values.md)
gives 15% + (21% − 15%) / 2 = 18% Crit Rate and
20% + (35% − 20%) / 3 = 25% Lakshana DMG.

The curves appear in tooltip order as `buff_Prism_CritUp`,
`buff_Prism_DamageUp1`, `buff_Prism_DamageUp2`, `buff_Prism_LakshanaUp` and
`buff_Prism_DamageUp2_CD`.

See [refinement parameters](../../shared/weapon-refinement-values.md) for the tier values.

## Effect evidence

The English and Chinese tooltips describe a permanent Redirect Skill bonus. The effect applies on entry, caps at one stack per target and inherits infinite duration despite its five-second magnitude. It checks `State.Damage.Skill`. Casting a Redirect Skill grants one 15-second Basic Attack bonus for `State.Damage.Melee` or `State.Damage.Branch`. Both bonuses add to general damage. The wearer gains Lakshana DMG only while both are active. Removing the rank buff clears all three effects.

The older four-hit buildup described by the following guides conflicts with both current descriptions and the permanent effect. The five-second magnitude does not set an expiry on an infinite effect. See the
[Prydwen Arc catalog](https://www.prydwen.gg/neverness-to-everness/arcs)
and [GachaFans Arc entry](https://gachafans.com/nte/weapons/far-side-of-the-moon).

## Checks and calculations

At T1 with no other modifiers, the first non-Lakshana Skill deals 1.28 times
its base damage. A Lakshana Skill hitting inside the window deals 1.48 times
its base damage, including the opening cast. A Lakshana Basic Attack in the
same window also gets 28% + 20%.

In the [Daffodil and Mint rotation](../../../../examples/prism-gravitide-cycles.nte),
Daffodil gets the full Skill bonus at both 0 s and 17 s. The first window
survives a switch and expires before the Basic Attack at exactly 15 s.
