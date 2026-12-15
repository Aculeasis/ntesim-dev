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

The simulator applies stacks after damage at the hit timestamp. The client
cues include a 0.1 s delay before checking each cooldown. The native delay
clock, overlapping callbacks, switches during that delay and interactions
between multiple wearers remain unresolved.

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

The rank buffs apply additive `DamageUpPsycheBase` through
`Buff_Fork_BitGame2_FrontEffectMain` and `FrontEffect`. They inherit an
infinite duration, the stack effect has a cap of ten, and finishing the main
effect clears its stacks. The active refinement's root cleans up both front
effects and `BackEffectShare`. The latter is a one-stack, aggregate-by-target
effect with no serialized stat modifier.

Both cues check cooldowns after `HTDelay(0.1)`. Neither switch branch explicitly clears them.

- `GC_Buff_Fork_BitGame2` requires the off-field wearer as instigator. After checking `Buff_Fork_BitGame2_CD`, it grants `BackEffect2` to the active ally and starts the wearer's 2 s cooldown. Baseline `BackEffect1` and earned `BackEffect2` aggregate by target at caps of one and four. Switching allies transfers stacks. Returning to the wearer clears both bonuses.
- `GC_Buff_Fork_BitGame2_FrontEffect` checks `IsUsingMelee` before the delay, then `CD2` and `GetGEDamageType` before granting the stack and 0.3 s cooldown. Both localized descriptions require Psyche Basic Attacks. Native classification of delayed and secondary hits remains unclear.

## Checks and calculations

In the [Hootie rotation](../../../../examples/bitgame-hootie-cycles.nte), Ensemble earns one off-field stack per two-target packet. Haniel's return clears them. [Paranormal Ace](../../../../examples/haniel-ace-ensemble.nte) illustrates the Psyche bonus on her Skill and Ultimate packets.
