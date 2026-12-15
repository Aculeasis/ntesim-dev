# Fluff of Ferocity

Native identity `weapon:fork_KnightCandy`. The frozen Global item row is Orange,
Group FIVE, with no character exclusivity. The Global 1.4 Circle Bounty offered
it in Arc-light Trove II through Elite Hunter Supplies. [Official patch notes](https://nte.perfectworld.com/en/article/news/gamenews/20260929/264409.html)

## Simulator behavior

`weapons.knight_candy_v1` admits one positive connected critical hit per wearer
every 0.3 seconds. Each admitted hit adds a stack and refreshes the shared
10-second duration, including at cap. The group expires together and persists
off-field, where wearer-owned hits can still trigger it. Hits at the same
timestamp use prior stacks.

## Open questions

Callback order, world-clock mapping and off-field attribution remain modeled.

## Refinement scaling

**Knight's Candy**

> Increases wearer's CRIT DMG by `{0}` for `{1}`s after landing a critical hit, up to 10 stacks. Resets the duration when triggered again.

`DT_ForkUpgradeStarDataTable` binds `Buff_Fork_KnightCandy_Lv1` through `Lv5`
and the two curves in `CT_ForkBuff`.

| Rank | CRIT DMG per stack (`buff_KnightCandy_CritDamageUp`) | Stack duration (`buff_KnightCandy_CD`) |
| --- | --- | --- |
| T1 | 4.00% | 10 s |
| T2 | 4.80% | 10 s |
| T3 | 5.60% | 10 s |
| T4 | 6.40% | 10 s |
| T5 | 7.20% | 10 s |

## Base stats and scaling

`DT_ForkUpgradeData` binds levels to `Fork_rank52_1` and
`DT_ForkBreakthroughData` binds stages to `fork_KnightCandy_rank5` modifiers in
`DT_ForkModifyData`. Lv 1 starts at 33 base ATK and 11% ATK. The table shows
each stage at its level cap.

| Stage | Cap | Level ATK | Stage ATK | Total base ATK | ATK% |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 116 | 0 | 116 | 11.00% |
| 1 | 30 | 160 | 21 | 181 | 13.75% |
| 2 | 40 | 203 | 43 | 246 | 16.50% |
| 3 | 50 | 247 | 66 | 313 | 19.25% |
| 4 | 60 | 290 | 89 | 379 | 22.00% |
| 5 | 70 | 334 | 112 | 446 | 24.75% |
| 6 | 80 | 377 | 135 | 512 | 27.50% |

## Client evidence

All five ranks route `BUFF_EVENT_CRIT` to the
wearer through `Con_Fork_KnightCandy`. The condition checks that the wearer
has no `Buff_Fork_KnightCandy_CD` marker. The event applies that marker for
0.3 seconds and adds `Buff_Fork_KnightCandy_Effect`, a source-stacked,
ten-stack additive `CritDamageBase` modifier. `Cau_Fork_KnightCandy` selects
the curve value using the wearer's refinement buff. `StackLimitCount` caps stacks at ten, matching
both the English and Chinese `buff_fork_KnightCandy_effect` strings.

## Checks and calculations

The [continuing source](../../../../examples/knight-candy-critical-cycles.nte)
uses legal A0 Adler/Iroi builds, two native Skills and two dummies. Each
train has three initial packets and ten periodic packets per dummy, giving 52
receipts. Ordinary CRIT Rate is 100%, and Adler's native periodic row sets it to
50%. Each packet's critical multiplier is `1.5 + prior_stacks * refinement_ratio`.
