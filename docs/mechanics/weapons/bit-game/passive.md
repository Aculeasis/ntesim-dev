# Blow up the Crowd — Beat King

Native identity `weapon:fork_BitGame`. The frozen Global item row is Orange,
Group ONE, with no character exclusivity.

## Simulator behavior

- While the wearer is off-field, their baseline ATK% bonus and up to four earned
  stacks apply to the current active character. A connected wearer-owned
  damage packet can add a stack once per 2 s, shared across recipients.
  Switching to the wearer clears their off-field bonus and stacks.
- The wearer's first field entry activates the Psyche bonus. Psyche Basic
  Attack packets while active can add up to ten stacks, once per 0.3 s.
  Packet category A identifies Basic Attack damage, with the declared Normal
  role used for packets lacking a category. The base and earned Psyche
  bonuses still apply to wearer-owned damage after departure. Re-entry
  clears the earned stacks. A wearer starting on the bench has no Psyche
  bonus from this weapon until entering combat on field. Defeat clears
  both bonuses, earned stacks and pending grants.
- Eligible contacts schedule a stack check 0.1 s later. Same-time hits share
  the cooldown. The simulator retains cooldown deadlines across switches.
- ATK bonuses add `base_atk × rate` to compiled ATK. Psyche bonuses add
  their rates to the matching damage bonus zone. At T1, 1250 compiled ATK
  and 1000 base ATK become 1370 with one off-field stack. One on-field stack
  gives 14% Psyche DMG before other damage bonuses.

## Open questions

The model uses World time for both delays and cooldowns. Eligibility follows
the damage-time field state. A pending front grant can finish after departure.
Return discards pending grants from the previous visit. The native delay
clock, switches during a pending grant, latent callback coalescing and
interactions between multiple wearers remain unresolved.

## Refinement scaling

`DT_ForkUpgradeStarDataTable` binds `Buff_Fork_BitGame2_Lv1` through
`Lv5` and maps five `CT_ForkBuff` rows in this order.

See [refinement parameters](../../shared/weapon-refinement-values.md) for the tier values.

## Client evidence

The rank buffs apply additive `DamageUpPsycheBase` through
`Buff_Fork_BitGame2_FrontEffectMain` and `FrontEffect`. They inherit an
infinite duration, the stack effect has a cap of ten, and finishing the main
effect clears its stacks. The root cue
`GC_Buff_Fork_BitGame2` removes front effects on cleanup and initializes
a benched wearer separately. On `PlayerChanged`, the owner-return branch
activates `FrontEffectMain` and removes `FrontEffect` and `BackEffectShare`.
The other-player branch transfers ally bonuses without clearing the front
effects. `BackEffectShare` is a one-stack, aggregate-by-target effect with
no serialized stat modifier.

Both cues check cooldowns after `HTDelay(0.1)`. Neither switch branch explicitly clears them.

- `GC_Buff_Fork_BitGame2` requires the off-field wearer as instigator. After checking `Buff_Fork_BitGame2_CD`, it grants `BackEffect2` to the active ally and starts the wearer's 2 s cooldown. Baseline `BackEffect1` and earned `BackEffect2` aggregate by target at caps of one and four. Switching allies transfers stacks. Returning to the wearer clears both bonuses.
- `GC_Buff_Fork_BitGame2_FrontEffect` checks `IsUsingMelee` before the delay, then `CD2` and `GetGEDamageType` before granting the stack and 0.3 s cooldown. Both localized descriptions require Psyche Basic Attacks. Native classification of delayed and secondary hits remains unclear.

## Checks and calculations

In the [Hootie rotation](../../../../examples/bitgame-hootie-cycles.nte), Ensemble earns one off-field stack per two-target packet. Haniel's return clears them. [Paranormal Ace](../../../../examples/haniel-ace-ensemble.nte) illustrates the Psyche bonus on her Skill and Ultimate packets.
