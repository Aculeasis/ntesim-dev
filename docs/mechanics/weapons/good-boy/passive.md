# Good Boy's Grand Adventure

`weapon:fork_mofeikesi` · `EItemQuality::ITEM_QUALITY_ORANGE` · `ECharacterGroupType::CHARACTER_GROUP_TYPE_FOUR`

## Simulator behavior

`weapons.good_boy_v3` adds the tier's Charge Efficiency once in both native and Studio/DSL builds. The displayed multiplier applies to ordinary hits, off-field grants and weapon callbacks across switches. Each recipient keeps their own efficiency, carry, capacity, overflow and spending.

An admitted Ultimate grants one team ATK bonus for 20 World seconds. Recasting refreshes it, switching preserves it and expiry precedes equal-time hits. Each recipient adds the bonus against their own live base ATK.

The first successful control from the same wearer and cast adds the second tier ratio after the triggering hit, even at zero rounded HP loss. [Sakiri's Suppress](../../characters/sakiri/action-damage.md#ultimate-control-and-impish-trick-executable-model) qualifies. Damage alone, Boss status and prior airborne state do not. The upgrade lasts to the original deadline, even after control expires. Further controls cannot stack, refresh or revive it. A new wearer's cast replaces the window and invalidates pending upgrades from the previous wearer.

Native projection binds both ratios and marks the stationary-dummy model validated. Legacy TeamAtk-only procs supply neither static efficiency nor an upgrade. Native control dispatch for other characters, triggering-hit order and cross-wearer replacement remain unverified.

## Open questions

The exports leave the runtime activation of the TagChecks and the producer and timing of `_1_5` unresolved.

## Refinement scaling

**Morphix**

> Increases Charge Efficiency by `{0}`. Increases Team ATK by `{2}` for `{1}`s after the wearer casts an Ultimate. Increases Team ATK by an additional `{3}` if enemies are controlled by the Ultimate. Effects with the same name do not stack.

| Rank | `buff_mofeikesi_ChargeGetEfficiency` | `buff_mofeikesi_CD` | `buff_mofeikesi_Atk` | `buff_mofeikesi_Up` |
| --- | --- | --- | --- | --- |
| T1 | 18% | 20 s | 10% | 6% |
| T2 | 21% | 20 s | 11.5% | 7% |
| T3 | 24% | 20 s | 13% | 8% |
| T4 | 27% | 20 s | 14.5% | 9% |
| T5 | 30% | 20 s | 16% | 10% |

## Base stats and scaling

`DT_ForkItemData` binds `upgrade_pack_Fork_rank5_3` in `DT_ForkUpgradeData` and `Breakthrough_pack_fork_mofeikesi` in `DT_ForkBreakthroughData`. The `DT_ForkModifyData` rows `Fork_rank5_3_lv1` through `lv80` supply level ATK. The `fork_mofeikesi_rank5_stage0` through `stage6` rows supply the stage's base ATK and `AtkUp` additions. The Arc starts at 31 base ATK and 18% ATK at level 1.

| Breakthrough stage | Level cap | Level ATK at cap | Breakthrough ATK | Base ATK at cap | ATK secondary |
| --- | --- | --- | --- | --- | --- |
| 0 | 20 | 108 | 0 | 108 | 18% |
| 1 | 30 | 149 | 21 | 170 | 22.5% |
| 2 | 40 | 189 | 41 | 230 | 27% |
| 3 | 50 | 230 | 62 | 292 | 31.5% |
| 4 | 60 | 270 | 82 | 352 | 36% |
| 5 | 70 | 311 | 103 | 414 | 40.5% |
| 6 | 80 | 351 | 123 | 474 | 45% |

## Client evidence

Each rank adds `ChargeGetEfficiencyBase` and grants `Buff_Fork_mofeikesi_1_3` on `BUFF_EVENT_Q_SKILL_BEGIN`. The `Cau_Fork_mofeikesi1_1`, `1_2` and `1_3` calculations select the Charge Efficiency, base ATK bonus and additional ATK bonus curves by the wearer's equipped effect. The global `_1_3` and `_1_4` ATK effects both use additive `AtkUp`, the 20-second curve and a one-stack limit per target. The base `_1_3` effect removes the additional `_1_4` effect on finish.

All five tiers bind `GameplayCue.Common.Fork.mofeikesi`. The matching `GC_Buff_Fork_Mofeikesi` starts `AsyncTaskCharacterControlEffect` on the wearer. Its `GameplayTagContainers` list Stun, Frozen, Imprison and Stone under `State.ControlState`, plus Float and Suppress under `State.AniState`. The control callback checks that `UseAbility` is valid and has `Ability.UltraSkill` before applying `Buff_Fork_mofeikesi_1_4`. This supports the modeled Sakiri trigger. The cue does not establish when the native control notification arrives relative to damage.

The expansion exports also contain `TagCheck/Buff_Fork_mofeikesi_<tier>_2`. These effects grant `_1_3` on begin and try to grant `_1_4` before skill-hit damage calculation. `Con_Fork_mofeikesi_1` checks for the `_1_5` marker on `SourceActor`. Each TagCheck has `NeverRefresh`, and T2–T5 remove and block lower-rank TagChecks. The serialized equipped effects grant `_1_3` directly.

## Checks and calculations

At level 80, stage 6, apply build stats once. An authored +50% efficiency gives 1.68/1.71/1.74/1.77/1.80 at T1–T5. Multiplying at T1 would give `1.50 × 1.18 = 1.77`. With the 12% two-piece bonus instead, T1 gives 1.30. Two 9-energy grants deliver 11 then 12 and leave 2/5 carry.

In the [energy rotation](../../../../examples/good-boy-energy-cycles.nte), A0 Sakiri spends 240 Energy across two Skill/Burst visits funded by Normal chains and off-field Mint grants. The [control variant](../../../../examples/good-boy-control-cycles.nte) uses an immune first dummy and a controllable second one. At 2,000 compiled and 1,000 base ATK, the upgrade gives 2100→2160, 2115→2185, 2130→2210, 2145→2235 and 2160→2260 across T1–T5.

[Build projection](../../../../crates/content/src/simulation/tests/good_boy_cycles.rs) rejects duplicate or invalid multipliers, changed unit hints and missing or extra dependencies. See [control timing](../../../../crates/content/src/simulation/tests/good_boy_control.rs) for overlapping casts.
