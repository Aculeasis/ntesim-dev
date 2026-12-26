# Youthful Fantasy — Black Tome

`weapon:fork_BlackBook` is an orange Group Two Arc. Its item row binds `upgrade_pack_Fork_rank5_1`, `Breakthrough_pack_fork_BlackBook`, and `upgradestar_pack_fork_BlackBook`.

## Simulator behavior

**Unsealing.** The model accepts two admitted team Support Skills after summon expiry, then observes the 0.6-second delay. A skipped Support or non-Support entry earns no charge.

**Startup.** The model starts the half-open 20-second summon window after the 0.2-second startup and uses its end as the charging boundary. During Daffodil's charged Support or Phantom Step the model uses the owner's switch lock as a fallback for book activation. Observed activations overlap entry, but the exact opening is uncertain. Startup gates further player actions while an earned [Phantom Step](../../characters/daffodil/action-damage.md#executable-phantom-step-and-qualified-support-parry) can still begin. An explicit startup interruption releases the book lock, preserves any independent recovery and the unlock, and applies the cancel cooldown. Wearer defeat during startup prevents the summon.

**Linked target.** The model treats dummies as in range, starts with the lowest living index, and checks designation every five World seconds. A living designated target stays linked. A defeated target is replaced at the next tick. The wearer's Chaos hits against the linked dummy gain the refinement bonus. Under the [shared clock policy](../../shared/clocks-and-action-timing.md), active Time Stop pauses the checks while the summon ages. The link ends and charging can resume when the summon expires.

**Break follow-up.** Each delivered Break HP contribution on the linked dummy queues one Chaos packet from the wearer after 0.5 s. The packet keeps the original target and Arc command. It samples live ATK and ordinary Chaos damage zones at delivery, including the link bonus only while the link is active. The model permits off-field follow-ups and skips delivery if the wearer or target has died.

## Open questions

Native activation-effect timing relative to avatar spawn remains unverified. The model uses a single summon deadline for the link and charging boundary. Whether the native 20-second Used buff and 20.5-second avatar age together in Time Stop is unknown.

Native target priority, simultaneous link count and first designation time remain open. The simulator keeps the existing Arc packet clock and one pending hit per Break contribution. Native clock behavior, coalescing of overlapping latent calls, cancellation on link expiry and damage capture timing remain unverified.

## Refinement scaling

Each refinement row in `DT_ForkUpgradeStarDataTable` grants the corresponding `Buff_Fork_BlackBook_Lv1` through `Lv5` and binds the `CT_ForkBuff` curves.

All five curves use the `buff_BlackBook2_` prefix. `Cau_Fork_BlackBook_Main` reads the Break Intensity curve for the wearer's unconditional `UnbalIntensityBase`. The [live Break model](../../shared/content-break-model.md#live-break-hp-contributions) applies those points once at Break generation. `Cau_Fork_BlackBook_Link` reads the Chaos bonus curve for the wearer's additive `DamageUpChaosBase` against targets with `Ability.ForkSkill.BlackBook.Linked`.

See [refinement parameters](../../shared/weapon-refinement-values.md) for the tier values.

## Client evidence

`Buff_Fork_BlackBook_Lv1` through `Lv5` grant `GA_ForkTrigger_BlackBook` on input 18. The all-player QTE start event adds a `Buff_BlackBook_Chains` stack. Two stacks apply the 0.6-second `Buff_BlackBook_UsedReady`, which removes the seal when it ends. `Buff_BlackBook_Used` lasts 20 seconds and restores the seal and clears accumulated stacks on expiry.

`GA_ForkTrigger_BlackBook` configures a 0.2-second delayed spawn, zero normal cooldown, and a 30-second cancel cooldown.

`DamageTriggerActorDataTable.ForkBlackBook_avatar` has `TriggerOnSpawn` enabled, `DelayTriggerTime` 0.8 s, `Period` 5 s and actor duration 20.5 s. These fields do not establish when the first link lands. `LockRange_BlackBook_Link` selects at most one target per search and excludes targets tagged as linked. `GC_Buff_BlackBook_Display` adds the target to a list, and `Fork_BlackBook_avatar` removes links by iterating the list. This leaves open whether later searches can add further targets while the first is alive.

When a linked target takes damage tagged `State.Damage.Unbalance`, the debuff waits 0.5 s before requesting the instigator's attack. The refinement tier sets its damage coefficient.

`DT_SkillDamageData` records `GE_Fork_BlackBook_damage` as Chaos with zero Charge and Unbalance and no inline ATK array.

## Checks and calculations

The [two-cycle script](../../../../examples/black-tome-cycles.nte) covers automatic Support unlocks, two activation windows, and off-field follow-ups. At 1,000 live ATK with zero crit and other bonuses, independent T1–T5 follow-up damage is 2,400 / 2,852 / 3,328 / 3,828 / 4,352. With no pauses, a Break at 16.7 s lands its follow-up at 17.2 s. A Break at 66.1 s queues a hit for 66.6 s, after the second link ends at 66.3 s. At T1 that hit deals `1000 × 2 = 2000` under the same assumptions. The Break contribution uses its own damage formula. Rust coverage also exercises startup interruption, half-open expiry, retargeting, and wearer defeat. Each follow-up keeps the Arc admission's command index through aggregation and replay. [ADR-0012](../../../decisions/0012-admitted-arc-input-identity.md)
