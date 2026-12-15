# Call of the Twisted City

`weapon:fork_Castle` is an A-rank Liquid Arc (Purple, Group Two) with no
exclusive wearer. `DT_ForkItemData` binds it to
`upgrade_pack_Fork_rank4_3` and `Breakthrough_pack_fork_Castle`.

## Simulator behavior

The simulator grants the wearer Healing Bonus for **50 seconds** when it accepts a Redirect Skill. See the [duration discrepancy](#client-evidence).

Recasting during the window leaves the original deadline unchanged. A new cast at expiry can grant a fresh instance before same-time callbacks. Switching preserves the deadline. Edgar's Wake reads Edgar's outgoing bonus on each tick, including ticks that heal an active ally.

## Open questions

The listener uses Skill finish. The simulator uses admission in `weapons.call_of_the_twisted_city_v1` because the finish event lacks a verified binding across eligible wearers, including Edgar and Mint.

## Refinement scaling

Cardboard Castle's tooltip grants 12/14/16/18/20% Healing Bonus at T1–T5
for 10 seconds after the wearer casts a Redirect Skill and specifies that it
does not stack. `DT_ForkUpgradeStarDataTable` binds the description to the ratio
`buff_Castle_HealUp` and duration `buff_Castle_CD`. [NTE DB tooltip](https://nte-db.pages.dev/en/forks/fork_Castle/)

## Base stats and scaling

Level 1 starts at 25 Base ATK and 15% HP. The table shows each
breakthrough at its level cap.

| Breakthrough | Level cap | Level ATK | Breakthrough ATK | Total Base ATK | HP |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 88 | 0 | 88 | 15% |
| 1 | 30 | 121 | 18 | 139 | 18.75% |
| 2 | 40 | 154 | 36 | 190 | 22.5% |
| 3 | 50 | 187 | 54 | 241 | 26.25% |
| 4 | 60 | 220 | 72 | 292 | 30% |
| 5 | 70 | 253 | 90 | 343 | 33.75% |
| 6 | 80 | 286 | 109 | 395 | 37.5% |

`DT_ForkUpgradeData` and `DT_ForkBreakthroughData` select the two groups of
`DT_ForkModifyData` rows. The Arc's final Base ATK adds to the wearer's Base
ATK, and `HPMaxUp` adds to the wearer's HP percentage.

## Client evidence

The timed effect uses `buff_Crowbar_CD` at a scale of 1, giving 50 s. The tooltip reads the separate `buff_Castle_CD` curve. Ending the listener also removes the bonus. Live timing remains unverified.

## Checks and calculations

The [A0 continuing source](../../../../examples/castle-healing-cycles.nte) uses
two natural Skill/Burst cycles, refilling the second Burst with thirty-five ordinary
inputs. Each Skill grants one new Key and Burst consumes it at field spawn,
so both Wakes produce 11 ticks within their respective buff windows. The
second field continues after switching. At 20,000 source Max HP,
`0.011 * 20000 + 350 = 570` base field healing becomes
638/650/661/673/684 at T1–T5 after one rounding. The second tap selects Mint's
lower absolute HP and heals from a base of `0.014 * 20000 + 300 = 580`.
Mint then receives ten buffed Wake ticks and ends at
`1000 + buffed_skill + 10 * buffed_field` HP in the controlled oracle.
