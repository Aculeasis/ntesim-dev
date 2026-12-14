# Fluff of Finesse

`DT_ForkItemData` identifies `weapon:fork_ThiefCandy` as an Orange, Group FOUR
Arc with no character exclusivity. Global Version 1.4 Circle Bounty offered
it in Arc-light Trove II through Elite Hunter Supplies from September 30 after
the update through November 10, 2026 at 23:59 (UTC+8).
[Official Version 1.4 patch notes](https://nte.perfectworld.com/en/article/news/gamenews/20260929/264409.html)

## Simulator behavior

Thief's Candy applies one wearer-only stack for each admitted
`dash[critical=true]`. The duration resets to 10 seconds on every trigger,
including at the cap, and all stacks expire together. Switching preserves
the window. Each stack joins the additive general damage bonus zone
(`M_bonus`), giving `1 + 3 × 0.08 = 1.24` at the T1 cap with no other bonus.
Critical Dodge success is an explicit scenario input.

## Open questions

Native success timing and engine-internal effect application order remain unverified.

## Refinement scaling

**Thief's Candy**

The tooltip grants the wearer a damage bonus after a Critical Dodge, up to
three stacks, and refreshes the duration on every trigger.
`DT_ForkUpgradeStarDataTable` binds `Buff_Fork_ThiefCandy_Lv1` through `Lv5`
and the two `CT_ForkBuff` curves.

| Rank | Damage bonus per stack (`buff_ThiefCandy_Up`) | Duration (`buff_ThiefCandy_CD`) |
| --- | ---: | ---: |
| T1 | 8.00% | 10 s |
| T2 | 9.60% | 10 s |
| T3 | 11.20% | 10 s |
| T4 | 12.80% | 10 s |
| T5 | 14.40% | 10 s |

## Base stats and scaling

Lv 1 starts at 33 base ATK and +11% ATK. `DT_ForkUpgradeData` and
`DT_ForkBreakthroughData` each bind additive modifiers in `DT_ForkModifyData`.
The table shows each breakthrough stage at its level cap.

| Stage | Level cap | Level ATK | Stage ATK | Weapon base ATK | ATK% |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 116 | 0 | 116 | 11.00% |
| 1 | 30 | 160 | 21 | 181 | 13.75% |
| 2 | 40 | 203 | 43 | 246 | 16.50% |
| 3 | 50 | 247 | 66 | 313 | 19.25% |
| 4 | 60 | 290 | 89 | 379 | 22.00% |
| 5 | 70 | 334 | 112 | 446 | 24.75% |
| 6 | 80 | 377 | 135 | 512 | 27.50% |

## Client evidence

In the PC 1.4 build 566459 exports, all five rank buffs inherit their infinite
duration policy from `Buff_Fork_Base`. Each listens for the wearer's
`BUFF_EVENT_PERFECT_EVADE` and applies `Buff_Fork_ThiefCandy_Effect` to the
wearer. The rank buff removes the effect on `BUFF_EVENT_FINISH`. The event
has no serialized cooldown or application requirement. The timed effect uses
`buff_ThiefCandy_CD`, caps at three stacks per source, and adds
`DamageUpGeneralBase`. The `Cau_Fork_ThiefCandy` bytecode selects
`buff_ThiefCandy_Up` using the rank buff present on the owner.

## Checks and calculations

The continuing Sakiri test checks all five refinements against a run with the
weapon passive removed. A plain Dodge leaves the window unchanged. A Critical
Dodge at cap refreshes the window, and the wearer's switch-in Support uses the
preserved stacks. Normal hits between windows lose the bonus, Mint stays
unboosted, and serialized replay reproduces the result. The scenario exercises
the weapon trigger without a stamina profile or a Sakiri Riposte.
[Scenario](../../../../examples/thief-candy-dodge-cycles.nte)
