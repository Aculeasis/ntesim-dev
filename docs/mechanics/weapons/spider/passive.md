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

| Tier | ATK duration (`buff_spider_CD`) | ATK per stack (`buff_spider_AtkUp`) | Extra at eight (`buff_spider_AtkUp2`) | Total at eight |
| --- | ---: | ---: | ---: | ---: |
| T1 | 10 s | 1.00% | 2.00% | 10.00% |
| T2 | 10 s | 1.15% | 2.30% | 11.50% |
| T3 | 10 s | 1.30% | 2.60% | 13.00% |
| T4 | 10 s | 1.45% | 2.90% | 14.50% |
| T5 | 10 s | 1.60% | 3.20% | 16.00% |

## Base stats and scaling

The level tables give 31 base ATK at level 1. `DT_ForkUpgradeData`,
`DT_ForkBreakthroughData`, and `DT_ForkModifyData` give the following values at
each breakthrough's level cap.

| Stage | Level cap | Level ATK | Stage ATK | Total base ATK | Break Intensity |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 108 | 0 | 108 | 48 |
| 1 | 30 | 149 | 21 | 170 | 60 |
| 2 | 40 | 189 | 41 | 230 | 72 |
| 3 | 50 | 230 | 62 | 292 | 84 |
| 4 | 60 | 270 | 82 | 352 | 96 |
| 5 | 70 | 311 | 103 | 414 | 108 |
| 6 | 80 | 351 | 124 | 475 | 120 |

The secondary is additive `UnbalIntensityBase` in points. At level 80, a
wearer with 600 character base ATK has 1,075 combined base ATK. The Arc's
120 Break Intensity contributes `120 / 300 = 0.4` to the [break damage
formula](../../shared/content-break-model.md).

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
