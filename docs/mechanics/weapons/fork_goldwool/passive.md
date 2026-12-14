# What's Desired

The frozen `DT_ForkItemData` row for `weapon:fork_GoldWool` `fork_GoldWool` defines an orange Group Five
weapon. Its exclusive-owner entry for Chaos (1071) describes a weapon skin.
Combat equip legality follows the weapon group.

## Simulator behavior

The simulator adds the permanent Lakshana bonus to the ordinary damage zone of the wearer's
delivered Lakshana packets. The timed bonus adds to CRIT DMG for any element,
affects critical damage only and refreshes one wearer-owned window for 20
World seconds. Delayed packets sample the window at delivery. Field exit
preserves an existing window and exact expiry precedes an equal-time hit.

With the [Chaos clock](../../characters/chaos/action-damage.md#linked-equipment),
`weapons.gold_wool_chaos_realfinish_v1` grants at successful Doubtmark recovery
or Retribution commit. Doubtmark completion includes reached positive-hit
pauses and inherited pause. Interruption, field exit, replacement or defeat
before completion cancels the pending grant. A fully completed Skill with
zero damage still grants. Both bites of a first Skill precede its grant.
Without an accepted owner completion clock, `weapons.gold_wool_v1` models
the Redirect Skill grant at successful admission. Failed admissions grant
nothing.

## Open questions

Exact native callback timestamps and duration-clock behavior remain unmeasured.

## Refinement scaling

The localized Golden Fleece tooltip grants the wearer permanent Lakshana DMG
and a refreshable CRIT DMG bonus on Redirect Skill or Ultimate. Each
`upgradestar_pack_fork_GoldWool_1..5` row in `DT_ForkUpgradeStarDataTable`
binds the following `CT_ForkBuff` curves in order:

| Rank | Lakshana DMG (`buff_GoldWool_Up`) | CRIT DMG (`buff_GoldWool_CritDamageUp`) | Duration (`buff_GoldWool_CD`) |
| --- | ---: | ---: | ---: |
| T1 | 20% | 40% | 20 s |
| T2 | 25% | 50% | 20 s |
| T3 | 30% | 60% | 20 s |
| T4 | 35% | 70% | 20 s |
| T5 | 40% | 80% | 20 s |

## Base stats and scaling

The level row in `DT_ForkUpgradeData` and the selected stage row in
`DT_ForkBreakthroughData` each select a modifier pack in `DT_ForkModifyData`.
Level 1 at stage 0 gives 37 base ATK and 9.60% Crit Rate. The table gives the
stats at each stage cap.

| Stage | Level cap | Upgrade ATK | Breakthrough ATK | Total base ATK | Crit Rate (`CritBase`) |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 128 | 0 | 128 | 9.60% |
| 1 | 30 | 176 | 26 | 202 | 12.00% |
| 2 | 40 | 224 | 51 | 275 | 14.40% |
| 3 | 50 | 272 | 77 | 349 | 16.80% |
| 4 | 60 | 320 | 102 | 422 | 19.20% |
| 5 | 70 | 368 | 128 | 496 | 21.60% |
| 6 | 80 | 416 | 154 | 570 | 24.00% |

With 600 character base ATK and a level 80, stage 6 weapon, combined base ATK
is 1,170 and the weapon adds 24 percentage points to Crit Rate.

## Client evidence

In the PC 1.4.0 build 566459 export, each `Buff_Fork_GoldWool_Lv1..5` adds
`DamageUpLakshanaBase` and applies `Buff_Fork_GoldWool_Effect` to the wearer
on `BUFF_EVENT_SKILL_REALFINISH` or `BUFF_EVENT_Q_SKILL_BEGIN`. The rank buff
removes the timed effect when the rank buff itself ends (`BUFF_EVENT_FINISH`).
The timed effect adds `CritDamageBase`, reads `buff_GoldWool_CD` and has a
stack limit of one per target. The tooltip specifies a duration refresh.

The historical admission-only review predates the recovered finish event and
the accepted Chaos clock. [Original review](../../../../reviews/q10-game-action-binding/gold-wool-model.json)

## Checks and calculations

At 1,000 ATK with Warrant +30%, the T1 weapon's Lakshana bonus +20%, and a
defense multiplier of 0.5, the two first Skill bites deal 618.75 and 1,631.25
noncritical damage. Their critical alternatives at 50% base CRIT DMG are
928.125 and 2,446.875. The following Normal1 uses the active 90% total
CRIT DMG and has alternatives of 136.5 and 259.35. The connected Skill grants
at 1.054994 s and the no-damage Skill at 0.955994 s.

The [continuing source](../../../../examples/gold-wool-refresh-cycles.nte)
exercises a paid Burst and two Skills across field switches. Rust compares
all five ranks and their native packets with the same builds without the proc,
checks seeded rounded damage and exact alternatives, and verifies replay.
The packet and completion tests also cover element, off-field ownership,
failed admission, interruption, defeat and exact expiry.
