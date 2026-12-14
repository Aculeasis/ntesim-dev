# Time Bandit — Picky

Native identity `weapon:fork_Crowbar`. The frozen Global item row is Purple
(A-rank), Group ONE (Solid), with no character exclusivity. The Arc Shop has
offered Time Bandit through Arc Exchange. [Global gameplay report](https://www.icy-veins.com/neverness-to-everness/news/this-neverness-to-everness-arc-can-open-every-safe-in-a-heist-at-once/)

## Simulator behavior

`weapons.crowbar_v1` grants the wearer Break Intensity at Redirect Skill admission.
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

In the PC_140 / logic 566459 assets, the rank effect applies
`Buff_Fork_Crowbar_Effect` to the wearer on `BUFF_EVENT_SKILL_REALFINISH` and
removes it when the rank effect ends. The child adds `UnbalIntensityBase` and
allows one stack per source. `Cau_Fork_Crowbar` reads the wearer's rank effect
and samples `buff_Crowbar_Unbal`. The child binds its timed duration to
`buff_Crowbar_CD`. The exploration ability `GA_ForkTrigger_QiaoQiao` also
binds its cooldown to that curve. The rank effect references the separate
10-second `buff_bogetedeliwu_CD` curve and inherits an infinite duration policy.

The December 2 client tables retain the same five rank values and 50-second
curve. Public listings differ on the combat duration. The simulator uses the
50-second value from the timed child. [50-second listing](https://nte-db.pages.dev/en/forks/fork_Crowbar/) · [10-second listing](https://www.ntebuild.com/arcs/time-bandit)

## Checks and calculations

The [continuing script](../../../../examples/time-bandit-break-cycles.nte)
uses A0 Haniel and Mint with an anonymous target, an original Break gauge of
1/10, and one-second Broken recovery. Across two 50-second windows the Rust
test checks six Break generations and twelve damage receipts. Four Haniel
contributions capture live weapon Break Intensity. Two Haniel contributions
after expiry and all six Mint contributions capture zero weapon Break
Intensity.

Weapon Break Intensity adds to the wearer's other Break Intensity before
the sum is divided by 300 and added to the Break damage bonus zone. At Lv. 80
with zero defenses, zero Break damage bonus and a 1/10 original gauge,
Break HP damage is `3603 × (0.1 / 3) × (1 + BI / 300)`. Haniel's five refinements
yield 156.13, 163.336, 170.542, 177.748, and 184.954 damage when active. With
zero weapon Break Intensity the value is 120.1. The test verifies that a +900%
ordinary damage bonus leaves these values unchanged, and compares native
source execution with replay at all five ranks.
