# First Step to Success — Noros

First Step to Success (`weapon:fork_nonos`) is a blue Group One (Solid) Arc.

## Simulator behavior

`weapons.noros_v1` starts both timers on successful Redirect Skill finish
for [Elyms](../../characters/elyms/action-damage.md). A Skill replaced before
its finish grants nothing. For wearers without a modeled finish callback,
successful Redirect Skill admission remains the proxy and precedes same-time hits.

The bonus adds the selected percentage of combined base ATK to live ATK.
It expires after 10 World seconds before an equal-time hit, including
off-field Pact damage. A trigger at the exact 20-second cooldown deadline
can open a new window. Switching preserves both timers. Rejected casts,
other actions and triggers during cooldown leave the timers intact.

## Open questions

Native finish timing relative to damage, cancellation behavior and the native timer clock remain unverified.

## Refinement scaling

The Noros tooltip grants the wearer ATK when casting a Redirect Skill.
`DT_ForkUpgradeStarDataTable` binds each refinement to its own wearer-local
`Buff_Fork_nonos_{tier}_1` listener and the same three `CT_ForkBuff` curves.

| Tier | ATK (`buff_nonos_AtkUp`) | Duration (`buff_nonos_CD`) | Cooldown (`buff_nonos_CD2`) |
| --- | ---: | ---: | ---: |
| T1 | 12% | 10 s | 20 s |
| T2 | 13% | 10 s | 20 s |
| T3 | 14% | 10 s | 20 s |
| T4 | 15% | 10 s | 20 s |
| T5 | 16% | 10 s | 20 s |

## Base stats and scaling

`DT_ForkItemData` binds `upgrade_pack_Fork_rank3_1` and
`Breakthrough_pack_fork_nonos`. The selected level and breakthrough rows
point to `DT_ForkModifyData` packs. The Arc starts at 24 base ATK and 8% ATK
at level 1. The table gives its stats at each breakthrough cap.

| Breakthrough | Level cap | Level ATK | Breakthrough ATK | Total base ATK | ATK (`AtkUp`) |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 84 | 0 | 84 | 8% |
| 1 | 30 | 116 | 17 | 133 | 10% |
| 2 | 40 | 147 | 35 | 182 | 12% |
| 3 | 50 | 179 | 53 | 232 | 14% |
| 4 | 60 | 210 | 71 | 281 | 16% |
| 5 | 70 | 242 | 89 | 331 | 18% |
| 6 | 80 | 273 | 107 | 380 | 20% |

## Client evidence

All five listeners apply the same wearer-only
effects on `BUFF_EVENT_SKILL_REALFINISH`. `Con_Fork_nonos_1` requires server
or standalone execution, a valid source ability-system component and the
absence of `Buff_Fork_nonos_1_2`, the 20-second cooldown effect. The
10-second `Buff_Fork_nonos_1_3` adds `AtkUp` through `Cau_Fork_nonos`, which
uses the highest equipped refinement listener and defaults to T1. Both
effects have a one-stack cap and a `NeverRefresh` policy, with cooldown
stacking by source and ATK stacking by target. When the refinement listener
ends (`BUFF_EVENT_FINISH`), it removes the ATK effect.

The finish event applies at every tier. English `ST_Buffdes:Buff_Fork_nonos_1_3_des` says
20 seconds for the ATK bonus. The effect's duration curve, the refinement
tooltip and the Chinese effect description agree on 10 seconds.

## Checks and calculations

An uninterrupted opening Elyms Skill1 delivers its last hit at 821,274 µs
of action progress and finishes at 1,309,221 µs. All six hits precede the
grant. With no pauses, the bonus expires at 11,309,221 µs and the next
eligible finish is at 21,309,221 µs or later.

At T1 with 1,000 combined base ATK and 2,000 compiled ATK, Noros adds 120
ATK. A level-one Pact seed tick at 15% ATK and zero DEF or resistance
therefore deals 318 noncritical damage during the window and 300 after it
expires. In [Jiuyuan's Pact rotation](../../../../examples/first-step-pact-cycles.nte), casts at 0, 34 and 54 s qualify. The 17 s cast falls inside the [cooldown](../../../../crates/content/src/simulation/tests/noros_cycles.rs).
