# Failing You, Heavy in My Heart

`weapon:fork_spider` is a purple Group Four Arc with no exclusive wearer. The
item row selects `upgrade_pack_Fork_rank4_1`, `Breakthrough_pack_fork_spider`,
and `upgradestar_pack_fork_spider`.

## Simulator behavior

Each connected hit from an active wearer's admitted Normal Attack can earn a stack. The simulator queues the stack after damage settlement, even if HP loss is zero. The cooldown is 0.5 s and the cap is eight. The simulator keeps stacks for up to one hour as a bookkeeping limit and clears them on switch-out or consumption.

At Ultimate start the simulator captures the stacks and applies a single additive team ATK bonus (`AtkUp`) for ten seconds.

## Open questions

Other native melee states, cue timing and overlap between successive applications remain unverified.

## Refinement scaling

Spider Knowledge Collector's tooltip describes building up to eight stacks
through Basic Attack damage and spending all stacks on Ultimate. Each stack
adds its ATK percentage for a fixed duration. Consuming eight stacks adds a
separate bonus. `DT_ForkUpgradeStarDataTable` binds all three parameters to
`CT_ForkBuff`. The ATK calculation assets read the corresponding curve using
the equipped `Buff_Fork_Spider_Lv1` through `_Lv5` effect.

See [refinement parameters](../../shared/weapon-refinement-values.md) for the tier values.

## Build notes

The secondary stat adds `UnbalIntensityBase` in points. At level 80 and
breakthrough 6, its 120 points contribute `120 / 300 = 0.4` to the
[Break damage formula](../../shared/content-break-model.md).

## Client evidence

Each refinement effect adds `Buff_Fork_Spider_Save` and the 0.5 s
`Buff_Fork_Spider_CD` on `BUFF_EVENT_SKILL_HIT_BEFORE_CALC` when
`Con_Fork_Spider` finds `IsUsingMelee` true and the cooldown absent. `Save`
aggregates by source and caps at eight. The refinement effect removes `Save`
at the start of switch-out.

`Save` declares `NeverRefresh` and inherits infinite duration from `Buff_Fork_Sub_Base`. Its duration curve sets no deadline.

On `BUFF_EVENT_Q_SKILL_BEGIN`, `Save` adds `Buff_Fork_Spider_Use`. `Use` carries
the `GameplayCue.Common.Fork.spider` cue and removes `Save` on completion.
The authority branch of `GC_Buff_Fork_spider` reads the saved stack count
and passes it as `nStackCount` to `AtkUp`. Exactly eight also grants
`AtkUpMax`. The cue handler's exact application timing remains unverified.

The native `Buff_Fork_Spider_AtkUp` and `_AtkUpMax` effects each use the
same ten-second duration, aggregate by target, and have caps of eight and one,
respectively.

## Checks and calculations

At T1, consuming eight stacks gives `8 × 1% + 2% = 10%`, increasing 1,000
base ATK to 1,100 before other effects. The continuing
[example](../../../../examples/spider-knowledge-cycles.nte) covers five stacks
on the first Ultimate, clearing a full stack pool on switch-out, then spending
seven fresh stacks on the second Ultimate.
