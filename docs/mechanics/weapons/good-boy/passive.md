# Good Boy's Grand Adventure — passive

- Native identity: `weapon:fork_mofeikesi`.
- Responsibility: this card owns the item's combat passive behavior in the frozen Global package.
- Weapon Quality: `EItemQuality::ITEM_QUALITY_ORANGE`; Group: `ECharacterGroupType::CHARACTER_GROUP_TYPE_FOUR`.

## Base stats and scaling

`DT_ForkItemData` binds `upgrade_pack_Fork_rank5_3` in `DT_ForkUpgradeData` and `Breakthrough_pack_fork_mofeikesi` in `DT_ForkBreakthroughData`. The `DT_ForkModifyData` rows `Fork_rank5_3_lv1` through `lv80` supply level ATK. The `fork_mofeikesi_rank5_stage0` through `stage6` rows supply the stage's base ATK and `AtkUp` additions. The Arc starts at 31 base ATK and 18% ATK at level 1.

| Breakthrough stage | Level cap | Level ATK at cap | Breakthrough ATK | Base ATK at cap | ATK secondary |
|---|---|---|---|---|---|
| 0 | 20 | 108 | 0 | 108 | 18% |
| 1 | 30 | 149 | 21 | 170 | 22.5% |
| 2 | 40 | 189 | 41 | 230 | 27% |
| 3 | 50 | 230 | 62 | 292 | 31.5% |
| 4 | 60 | 270 | 82 | 352 | 36% |
| 5 | 70 | 311 | 103 | 414 | 40.5% |
| 6 | 80 | 351 | 123 | 474 | 45% |

## Refinement scaling

**Passive Name**: Morphix

> Increases Charge Efficiency by <lv>{0}</>. Increases Team ATK by <lv>{2}</> for <lv>{1}</>s after the wearer casts an Ultimate. Increases Team ATK by an additional <lv>{3}</> if enemies are controlled by the Ultimate. Effects with the same name do not stack.

Parameters across refinement ranks T1 to T5 from `DT_ForkUpgradeStarDataTable` and `CT_ForkBuff`:

| Rank | `buff_mofeikesi_ChargeGetEfficiency` | `buff_mofeikesi_CD` | `buff_mofeikesi_Atk` | `buff_mofeikesi_Up` |
|---|---|---|---|---|
| T1 | 18% | 20 s | 10% | 6% |
| T2 | 21% | 20 s | 11.5% | 7% |
| T3 | 24% | 20 s | 13% | 8% |
| T4 | 27% | 20 s | 14.5% | 9% |
| T5 | 30% | 20 s | 16% | 10% |

## Client effect bindings

The Global PC 1.4.0 exports bind `Buff_Fork_mofeikesi_1_1` at T1 and `Buff_Fork_mofeikesi_2` through `_5` at T2–T5. Each adds `ChargeGetEfficiencyBase` and grants `Buff_Fork_mofeikesi_1_3` on `BUFF_EVENT_Q_SKILL_BEGIN`. The `Cau_Fork_mofeikesi1_1`, `1_2` and `1_3` calculations select the Charge Efficiency, base ATK bonus and additional ATK bonus curves by the wearer's equipped effect. The global `_1_3` and `_1_4` ATK effects both use additive `AtkUp`, the 20-second curve and a one-stack limit per target. The base `_1_3` effect removes the additional `_1_4` effect on finish.

The expansion exports also contain `TagCheck/Buff_Fork_mofeikesi_<tier>_2`. These effects grant `_1_3` on begin and try to grant `_1_4` before skill-hit damage calculation. `Con_Fork_mofeikesi_1` checks for the `_1_5` marker on `SourceActor`. Each TagCheck has `NeverRefresh`, and T2–T5 remove and block lower-rank TagChecks. The serialized equipped effects grant `_1_3` directly. The exports leave the runtime activation of the TagChecks and the producer and timing of `_1_5` unresolved.

## Activation and trigger mechanics

The executable unconditional slice uses `weapons.good_boy_v3`. Both native build compilation and Studio/DSL stat projection add the frozen 18/21/24/27/30 percentage points to the wearer's existing Charge Efficiency once. The resulting generic received-energy multiplier is visible to the build UI and shared by ordinary hits, off-field team receipts and weapon callbacks. Projection preserves fractional carry, capacity, overflow and spending; switching does not remove this permanent stat. Other recipients retain their own efficiency.

The existing admitted-Ultimate model grants one shared, nonstacking team ATK-percent window for 20 seconds. ATK percentages sum against each recipient's own base ATK, separate from compiled flat ATK. Recasting refreshes the same named effect; the world-time window continues after switching and expires before equal-time hits.

The additional 6/7/8/9/10% team ATK ratio consumes the typed successful-control receipt from the wearer's same admitted Ultimate. Sakiri Suppress supplies the receipt. The first qualifying receipt upgrades the single named team window to the sum of both ratios across all recipients. It retains the original cast's 20-second deadline and remains latched when the shorter control status ends. Damage from the control-producing packet settles before the upgrade in this model.

A receipt from another actor/command, ordinary Ultimate damage, a preexisting airborne deadline or Boss classification cannot substitute for successful control. A later wearer replacing the shared named snapshot prevents the older wearer's pending control from upgrading it. Repeated recipient controls do not stack or refresh the bonus. Control at or after the original deadline cannot restart the window. Legacy explicit TeamAtk-only API procs omit the additional ratio and retain zero; native parameter projection binds it for every refinement.

Projection marks execution validated for this stationary-dummy model. Native control dispatch for other characters, the control-producing hit's ATK capture, and cross-wearer replacement and recast behavior require runtime confirmation.

## Complete implementation handoff

- The level 80/stage 6 values enter build stats once. The conditional team ATK bonus uses the recipient's live base ATK.
- Independent efficiency example: an authored +.50 and T1 +.18 produce 1.68, not 1.50*1.18=1.77. T2–T5 produce 1.71/1.74/1.77/1.80. With the 12% two-piece set stat instead, T1 gives 1.30: two 9-energy grants deliver 11 then 12 whole energy and retain 2/5 fractional carry.
- `examples/good-boy-energy-cycles.nte` runs A0 Sakiri's two continuing Skill/Burst visits, normal chains and real off-field Mint energy generation at all five refinements. The same pool spends 240 energy without resets. `simulation/tests/good_boy_cycles.rs` checks the additive multiplier, each recipient's grant accounting, off-field receipts and deterministic replay. The five public sources cross CLI/WASM/actual Worker comparison, aggregation and replay.
- Native build tests retain replacement of authored efficiency, reject duplicate/invalid multipliers and exercise the set-plus-weapon carry example. Parameter projection rejects changed unit hints and additional/missing dependencies. Legacy explicit TeamAtk-only API procs do not invent an unevaluated static build bonus.

`examples/good-boy-control-cycles.nte` repeats the two continuing visits with an immune first dummy and a controllable second dummy. Independent normalized stats use 2000 compiled ATK and 1000 base ATK: the upgrade changes 2100→2160, 2115→2185, 2130→2210, 2145→2235 and 2160→2260 at T1–T5. These distinguish addition to base ATK from scaling compiled ATK or multiplying percentage zones. The first control-producing hit precedes the new bonus; later packets and living allies consume it. `simulation/tests/good_boy_control.rs` checks these values, multi-recipient nonduplication, persistence after control expiry, original-deadline expiry, stale same-/cross-wearer control, successful control with zero rounded HP loss and replay. CLI/WASM/actual Worker compare all five public controlled sources and the separate immune sources, including aggregation/replay.
