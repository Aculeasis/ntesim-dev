# Time Bandit — Picky

Native identity `weapon:fork_Crowbar`. The frozen Global item row is Purple
(A-rank), Group ONE (Solid), with no character exclusivity. The Arc Shop has
offered Time Bandit through Arc Exchange. [Global gameplay report](https://www.icy-veins.com/neverness-to-everness/news/this-neverness-to-everness-arc-can-open-every-safe-in-a-heist-at-once/)

## Simulator behavior

`weapons.crowbar_v1` grants Break Intensity at Elyms's successful Redirect
Skill finish. Other Solid wearers use Redirect Skill admission as a proxy.
A recast during the active window keeps the original deadline, and a cast
at or after expiry starts a fresh window. Switching off field preserves the
bonus. Admission timing, recast refresh, and off-field persistence are
simulator assumptions. The lock-opening Arc is outside
the combat model.

## Open questions

The native finish callback and the effect's behavior on recast remain unverified in live combat.

Live combat duration remains unverified.

## Refinement scaling

The Global description says a wearer Redirect Skill grants Break Intensity
and that the effect cannot stack. Arc: Picky summons Picky to unlock nearby
lockable objects. `DT_ForkUpgradeStarDataTable` binds
`Buff_Fork_Crowbar_Lv1` through `Lv5` and two absolute values in `CT_ForkBuff`.

| Rank | `buff_Crowbar_Unbal` (points) | `buff_Crowbar_CD` (seconds) |
| --- | ---: | ---: |
| T1 | 90 | 50 |
| T2 | 108 | 50 |
| T3 | 126 | 50 |
| T4 | 144 | 50 |
| T5 | 162 | 50 |

## Base stats and scaling

`DT_ForkUpgradeData` binds levels to `Fork_rank4_1`, and
`DT_ForkBreakthroughData` binds stages to `fork_Crowbar_rank4` modifiers in
`DT_ForkModifyData`. Lv. 1 starts at 31 base ATK and 10% HP. Each row shows the
stage at its level cap.

| Stage | Cap | Level ATK | Stage ATK | Total base ATK | HP% |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 108 | 0 | 108 | 10.00% |
| 1 | 30 | 149 | 21 | 170 | 12.50% |
| 2 | 40 | 189 | 41 | 230 | 15.00% |
| 3 | 50 | 230 | 62 | 292 | 17.50% |
| 4 | 60 | 270 | 82 | 352 | 20.00% |
| 5 | 70 | 311 | 103 | 414 | 22.50% |
| 6 | 80 | 351 | 124 | 475 | 25.00% |

The weapon adds its base ATK to the character's base ATK and its `HPMaxUp` to
the character's HP% pool. A character with 600 base ATK has 1,075 combined base
ATK when using the maxed Arc.

## Client evidence

The rank effect applies
`Buff_Fork_Crowbar_Effect` to the wearer on `BUFF_EVENT_SKILL_REALFINISH` and
removes it when the rank effect ends. The child adds `UnbalIntensityBase` and
allows one stack per source. `Cau_Fork_Crowbar` reads the wearer's rank effect
and samples `buff_Crowbar_Unbal`. The child binds its timed duration to
`buff_Crowbar_CD`. The exploration ability `GA_ForkTrigger_QiaoQiao` also
binds its cooldown to that curve. The rank effect references the separate
10-second `buff_bogetedeliwu_CD` curve and inherits an infinite duration policy.

English and Chinese `ST_Buffdes:Buff_Fork_Crowbar_Effect_des` give 10 s. The item uses `{1}` for both duration and exploration cooldown. The simulator follows the timed child's 50 s, matching the item parameter.

[50-second listing](https://nte-db.pages.dev/en/forks/fork_Crowbar/) · [10-second listing](https://www.ntebuild.com/arcs/time-bandit)

## Checks and calculations

With no pauses or hitlag, Elyms's first Skill hits at 163,746 through
821,274 µs of action progress. Its 1,309,221 µs finish starts a fresh window
that excludes 51,309,221 µs. A Break contribution on the final Skill hit
receives no new bonus.

In the [two-window rotation](../../../../examples/time-bandit-break-cycles.nte), A0 Haniel and Mint share a dummy with an original gauge of 1/10 and one-second recovery. Of six Breaks, four capture Haniel's weapon BI and two occur after expiry. Mint receives none.

Weapon Break Intensity adds to the wearer's other Break Intensity before
the sum is divided by 300 and added to the Break damage bonus zone. At Lv. 80
with zero defenses, zero Break damage bonus and a 1/10 original gauge,
Break HP damage is `3603 × (0.1 / 3) × (1 + BI / 300)`. Haniel's five refinements
yield 156.13, 163.336, 170.542, 177.748, and 184.954 damage when active. With
zero weapon Break Intensity the value is 120.1. An ordinary +900% damage bonus leaves these values unchanged.
