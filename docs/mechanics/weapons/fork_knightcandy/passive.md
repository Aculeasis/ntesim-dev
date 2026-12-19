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

See [refinement parameters](../../shared/weapon-refinement-values.md) for the tier values.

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
