# Voice of the Voyager

`weapon:fork_GoldRecord` is an S-rank Plasma Arc (Orange, Group Three).
The item row lists Linko (`1072`) in
`ExclusiveCharacterIDArray`. Its `ExclusiveDesc` points to `ST_UI_J/ForkTips_9`,
which describes a weapon skin change in English and Chinese.
`DT_ForkWeaponDataTable.fork_GoldRecord` binds the visual effects to Linko.
The simulator validates Plasma group compatibility. It debuted in the September 9, 2026 Soundscape Special
Arc Research Program. [Official release notice](https://nte.perfectworld.com/en/article/news/gamenews/20260908/263947.html)

## Simulator behavior

Under `weapons.gold_record_v2`, the wearer keeps the ATK percentage off
field. The additive Support Crit DMG applies to native category-H Support
inputs and the four tagged Linko effects. Ultimate Crit DMG applies to native
category-Q Ultimate inputs. Accepted research packets without a native
category use their declared input role.

The simulator grants a wearer stack for each Support delivery causing positive
integer HP loss. Separate dummies can each grant a stack. Category-A Cat
children are ineligible for either bonus or for stack grants. Each trigger
resets the full three-second World deadline, including at the cap. Switching
preserves the instance and expiry precedes equal-time hits. The World clock
pauses during Nanally's Burst cinematic, so all three Q packets retain the
bonus in the [two-cycle source](../../../../examples/gold-record-support-cycles.nte).

## Open questions

The authoritative application event, trigger granularity and native recipient caps remain unverified.

## Refinement scaling

Golden Record grants ATK and Support Skill Crit DMG. The tooltip says a
triggered Support Skill that deals damage grants Ultimate Crit DMG for
three seconds, stacking up to three times and refreshing on each trigger.
[Published Arc data](https://www.neverness.app/arcs/voice-of-the-voyager)

| Tier | ATK | Support Crit DMG | Ultimate Crit DMG per stack | Duration |
| --- | ---: | ---: | ---: | ---: |
| T1 | 24% | 66% | 22% | 3 s |
| T2 | 30% | 82.5% | 27.5% | 3 s |
| T3 | 36% | 99% | 33% | 3 s |
| T4 | 42% | 115.5% | 38.5% | 3 s |
| T5 | 48% | 132% | 44% | 3 s |

`DT_ForkUpgradeStarDataTable` binds the tooltip slots in table order to
`CT_ForkBuff` rows `buff_GoldRecord_AtkUp`, `buff_GoldRecord_QteCritDmaUp`,
`buff_GoldRecord_QCritDmaUp` and `buff_GoldRecord_CD`. The December 1.5 tables
retain the same tooltip source text and rank values. Their linear curves omit
some intermediate keys and interpolate to the values above at integer tiers.

## Base stats and scaling

Level 1 starts at 37 Base ATK and 9.60% Crit Rate. The table shows each
breakthrough at its level cap.

| Breakthrough | Level cap | Level ATK | Breakthrough ATK | Total Base ATK | Crit Rate |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 128 | 0 | 128 | 9.60% |
| 1 | 30 | 176 | 26 | 202 | 12.00% |
| 2 | 40 | 224 | 51 | 275 | 14.40% |
| 3 | 50 | 272 | 77 | 349 | 16.80% |
| 4 | 60 | 320 | 102 | 422 | 19.20% |
| 5 | 70 | 368 | 128 | 496 | 21.60% |
| 6 | 80 | 416 | 154 | 570 | 24.00% |

`DT_ForkItemData` selects `upgrade_pack_Fork_rank5_1` and
`Breakthrough_pack_fork_GoldRecord`. `DT_ForkUpgradeData` and
`DT_ForkBreakthroughData` select the `DT_ForkModifyData` rows for level ATK,
breakthrough ATK and the `CritBase` secondary stat. The compiled loadout
adds the Arc's Base ATK to the wearer's Base ATK.

## Client evidence

All five ranks add
`AtkUp` and add `CritDamageBase` separately for `State.Damage.QTE` and
`Ability.Player.Linko.XiaozhenDamage`. The December Linko exports show the
latter tag on four Synced Strike damage effects: `GE_Player_Radio072_LTE_Damage`,
`GE_Player_Radio072_LTE_Xiaozhen_Damage`, `GE_Player_Radio072_Skill1_ThrowXiaozhen_Damage`
and `GE_Player_Radio072_Skill1_ThrowXiaozhen_Damage2`.

`Buff_Fork_GoldRecord_Effect` adds `CritDamageBase` for
`State.Damage.UltraSkill`. It uses the three-second duration curve and
aggregates by source with a three-stack limit. The refinement buffs add this
effect on `BUFF_EVENT_QTE_BEGIN_ALL_PLAYER` through `Con_Fork_GoldRecord` and
remove it on `BUFF_EVENT_FINISH`. The condition's Blueprint allows the add
when the source player's main character is Linko and `IsServerOrStandalone`
is false.

## Checks and calculations

With 1,000 starting ATK, 50% Crit DMG and zero defense and resistance, Nanally's
Support level 1 crits for `2 * 1240 * (1 + .50 + .66) = 5356.8` per dummy at
T1 and `2 * 1480 * (1 + .50 + 1.32) = 8347.2` at T5. Three T1 stacks give an
Ultimate crit factor of `1 + .50 + 3 * .22 = 2.16`. The
[Cat source](../../../../examples/nanally-cat-support.nte) uses the summon
generation's captured Burst level 10. Its T1 critical result is
`2.999 * 1240 * 1.5 = 5578.14`.
