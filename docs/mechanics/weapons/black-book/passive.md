# Youthful Fantasy — Black Tome

`weapon:fork_BlackBook` is an orange Group Two Arc. Its item row binds `upgrade_pack_Fork_rank5_1`, `Breakthrough_pack_fork_BlackBook`, and `upgradestar_pack_fork_BlackBook`.

## Simulator behavior

**Unsealing.** The model accepts two admitted team Support Skills after summon expiry, then observes the 0.6-second delay. A skipped Support or non-Support entry earns no charge.

**Startup.** The model starts the half-open 20-second summon window after the 0.2-second startup and uses its end as the charging boundary. An explicit startup interruption releases recovery, preserves the unlock, and applies the cancel cooldown. Wearer defeat during startup prevents the summon.

**Linked target.** The model treats dummies as in range, starts with the lowest living index, and checks designation on each five-second tick. A living designated target stays linked. A defeated target is replaced at the next tick. The wearer's Chaos hits against the linked dummy gain the refinement bonus.

**Break follow-up.** Each delivered Break HP contribution on the linked dummy queues one immediate Chaos packet from the wearer using the refinement ratio, live ATK, and ordinary Chaos damage zones. The model permits off-field follow-ups and stops designation and owner packets on wearer defeat.

## Open questions

Native activation-effect timing relative to avatar spawn remains unverified.

Native target priority, callback ordering, and damage capture timing remain open.

## Refinement scaling

Each refinement row in `DT_ForkUpgradeStarDataTable` grants the corresponding `Buff_Fork_BlackBook_Lv1` through `Lv5` and binds these `CT_ForkBuff` curves.

| Rank | Break Intensity points (`Unbal`) | Summon (`CD`) | Designation (`CD2`) | Chaos DMG bonus (`DamageUpChaosBase`) | Follow-up ATK ratio (`SkillDamage`) |
| --- | ---: | ---: | ---: | ---: | ---: |
| T1 | 60 | 20 s | 5 s | 20% | 200% |
| T2 | 67 | 20 s | 5 s | 24% | 230% |
| T3 | 74 | 20 s | 5 s | 28% | 260% |
| T4 | 81 | 20 s | 5 s | 32% | 290% |
| T5 | 88 | 20 s | 5 s | 36% | 320% |

All five curves use the `buff_BlackBook2_` prefix. `Cau_Fork_BlackBook_Main` reads the Break Intensity curve for the wearer's unconditional `UnbalIntensityBase`. The [live Break model](../../shared/content-break-model.md#live-break-hp-contributions) applies those points once at Break generation. `Cau_Fork_BlackBook_Link` reads the Chaos bonus curve for the wearer's additive `DamageUpChaosBase` against targets with `Ability.ForkSkill.BlackBook.Linked`.

## Base stats and scaling

`DT_ForkUpgradeData`, `DT_ForkBreakthroughData`, and `DT_ForkModifyData` supply the level ATK, breakthrough bonus, and `AtkUp`. At level 1 the Arc gives 37 base ATK and 12% ATK. At level 80 with stage 6 it gives 570 base ATK and 30% ATK.

| Stage | Level cap | Level ATK at cap | Breakthrough ATK | Total base ATK at cap | ATK bonus |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 128 | 0 | 128 | 12% |
| 1 | 30 | 176 | 26 | 202 | 15% |
| 2 | 40 | 224 | 51 | 275 | 18% |
| 3 | 50 | 272 | 77 | 349 | 21% |
| 4 | 60 | 320 | 102 | 422 | 24% |
| 5 | 70 | 368 | 128 | 496 | 27% |
| 6 | 80 | 416 | 154 | 570 | 30% |

## Client evidence

`Buff_Fork_BlackBook_Lv1` through `Lv5` grant `GA_ForkTrigger_BlackBook` on input 18. The all-player QTE start event adds a `Buff_BlackBook_Chains` stack. Two stacks apply the 0.6-second `Buff_BlackBook_UsedReady`, which removes the seal when it ends. `Buff_BlackBook_Used` lasts 20 seconds and restores the seal and clears accumulated stacks on expiry.

`GA_ForkTrigger_BlackBook` configures a 0.2-second delayed spawn, zero normal cooldown, and a 30-second cancel cooldown.

The spawn configuration applies the linked target effect to at most one target.

`DT_SkillDamageData` records `GE_Fork_BlackBook_damage` as Chaos with zero Charge and Unbalance and no inline ATK array.

## Checks and calculations

The [two-cycle script](../../../../examples/black-tome-cycles.nte) covers automatic Support unlocks, two activation windows, and off-field follow-ups. At 1,000 live ATK with zero crit and other bonuses, independent T1–T5 follow-up damage is 2,400 / 2,852 / 3,328 / 3,828 / 4,352. The Break contribution uses its own damage formula. Rust coverage also exercises startup interruption, half-open expiry, retargeting, and wearer defeat. Each follow-up keeps the Arc admission's command index through aggregation and replay. [ADR-0012](../../../decisions/0012-admitted-arc-input-identity.md)
