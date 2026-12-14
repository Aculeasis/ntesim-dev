# Blow up the Crowd — Beat King

Native identity `weapon:fork_BitGame`. The frozen Global item row is Orange,
Group ONE, with no character exclusivity.

## Simulator behavior

- While the wearer is off-field, their baseline ATK% bonus and up to four earned
  stacks apply to the current active character. A connected wearer-owned
  damage packet can add a stack once per 2 s, shared across recipients.
  Switching to the wearer clears their off-field bonus and stacks.
- While active, the wearer gains the matching-element Psyche bonus. Psyche
  Basic Attack packets can add a stack after damage, once per 0.3 s, up to
  ten. Packet category A identifies Basic Attack damage, with the declared
  Normal role used for packets lacking a category. Switching away clears
  the on-field stacks. The simulator keeps ICD deadlines across switches.
- ATK bonuses add `base_atk × rate` to compiled ATK. Psyche bonuses add
  their rates to the matching damage bonus zone. At T1, 1250 compiled ATK
  and 1000 base ATK become 1370 with one off-field stack. One on-field stack
  gives 14% Psyche DMG before other damage bonuses.

## Open questions

The shared main cue leaves native off-field hit attribution, multiple-wearer behavior and ICD handling on switches unresolved.

## Refinement scaling

`DT_ForkUpgradeStarDataTable` binds `Buff_Fork_BitGame2_Lv1` through
`Lv5` and maps five `CT_ForkBuff` rows in this order.

| Rank | Off-field ATK base | ATK per stack | Off-field ICD | On-field Psyche base | Psyche per stack |
| --- | ---: | ---: | ---: | ---: | ---: |
| T1 | 10% | 2.0% | 2 s | 12% | 2.0% |
| T2 | 11% | 2.3% | 2 s | 14% | 2.3% |
| T3 | 12% | 2.6% | 2 s | 16% | 2.6% |
| T4 | 13% | 2.9% | 2 s | 18% | 2.9% |
| T5 | 14% | 3.2% | 2 s | 20% | 3.2% |

## Base stats and scaling

`DT_ForkUpgradeData` binds levels to `Fork_rank52_1` and
`DT_ForkBreakthroughData` binds stages to `fork_BitGame_rank5` modifiers in
`DT_ForkModifyData`. Lv 1 starts at 33 ATK and 11% ATK. The table shows each
stage at its level cap.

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

The PC_140 / logic 566459 assets apply additive `DamageUpPsycheBase` through
`Buff_Fork_BitGame2_FrontEffectMain` and `FrontEffect`. They inherit an
infinite duration, the stack effect has a cap of ten, and finishing the main
effect clears its stacks. The active refinement's root cleans up both front
effects and `BackEffectShare`. The latter is a one-stack, aggregate-by-target
effect with no serialized stat modifier. `weapons.bit_game_v1` uses the description and its 0.3 s
literal for those modeled trigger and reset rules.

## Checks and calculations

The [continuing Hootie fixture](../../../../examples/bitgame-hootie-cycles.nte)
checks that two-target Ensemble packets each grant a single off-field stack
and re-entering Haniel clears the first cycle's stacks. The
[Haniel Ace fixture](../../../../examples/haniel-ace-ensemble.nte) also
exercises the matching-element bonus on owned Skill and Ultimate packets.
