# Dangerous Game

`weapon:fork_dustbin` is a Blue, Group Five Arc in the frozen Global item table.
Its passive is Decomposer.

## Simulator behavior

`weapons.dustbin_v1` grants Break Intensity on positive gauge loss attributed to
the wearer, including partial depletion and delivered off-field packets. The
simulator credits [Discord](../../shared/cycles-and-break.md#discord) gauge loss
to the applying reaction's owner. A change to the gauge cap alone grants nothing.
The 10-second BI buff and 20-second cooldown use half-open deadlines on the
[World clock](../../shared/clocks-and-action-timing.md#1-multi-clock-hierarchy)
and persist through switches. Accepted pending reductions retain
their source attribution. The grant occurs after the gauge decreases and before
the new Break generation captures its living contributors' stats, allowing the
benefit on the triggering Break.

## Open questions

Whether Discord emits the native gauge reduction event remains unverified.
Native event timing, carrier removal and revival behavior, and Global release availability remain unverified in live play.

## Refinement scaling

> Increases wearer's Break Intensity by `{0}` for `{1}`s when reducing Break. Triggers at most once every `{2}`s.

Each rank in `DT_ForkUpgradeStarDataTable` equips its wearer-local
`Buff_Fork_Dustbin_<rank>_1`. `CT_ForkBuff` supplies the three curves.

See [refinement parameters](../../shared/weapon-refinement-values.md) for the tier values.

## Client evidence

All five ranks listen for the wearer's
`BUFF_EVENT_INCREASE_UNBAL`. Each applies the same two wearer effects if
`Con_Fork_Dustbin_1` finds a valid source ability component without the cooldown
marker `Buff_Fork_Dustbin_1_2`. That marker lasts 20 seconds. The 10-second
`Buff_Fork_Dustbin_1_3` adds `UnbalIntensityBase` through `Cau_Fork_Dustbin_1`,
which reads `buff_dustbin_Unbal` for the highest tier carrier on the owner.
Both effects have a per-source stack limit of one and never refresh. The carrier
finish event explicitly removes the BI effect.

## Checks and calculations

With level 80 Break base 3,603, BI 300, gauge capacity 30, DEF 1,080 and
20% RES, ordinary Break deals 28,824. The additive BI zone
`1 + BI/300 + break_bonus_sum` raises this to 31,706.4 at T1 or 32,859.36 at T5
before HP rounding.
