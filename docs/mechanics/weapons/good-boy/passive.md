# Good Boy's Grand Adventure

`weapon:fork_mofeikesi` · `EItemQuality::ITEM_QUALITY_ORANGE` · `ECharacterGroupType::CHARACTER_GROUP_TYPE_FOUR`

## Simulator behavior

`weapons.good_boy_v3` adds the tier's Charge Efficiency once in both native and Studio/DSL builds. The displayed multiplier applies to ordinary hits, off-field grants and weapon callbacks across switches. Each recipient keeps their own efficiency, carry, capacity, overflow and spending.

An admitted Ultimate grants one team ATK bonus for 20 World seconds. Recasting refreshes it, switching preserves it and expiry precedes equal-time hits. Each recipient adds the bonus against their own live base ATK.

The first [Suppress attempt from Sakiri's Ultimate](../../characters/sakiri/action-damage.md#ultimate-control-and-impish-trick-executable-model) upgrades the team bonus **after** the triggering hit, even when HP loss rounds to zero. Both participants must survive the hit. An immune target still triggers the weapon upgrade while receiving neither Suppress nor the Impish Trick DEF reduction. Damage alone, boss status and a prior airborne state do not trigger it.

The upgrade keeps the original deadline. Later attempts cannot stack, refresh or revive it. Another wearer's cast replaces the window and invalidates pending upgrades from the previous wearer. Legacy TeamAtk-only procs supply neither static efficiency nor an upgrade.

## Measured exception on immune targets

**Likely game bug.** The tooltip requires successful control. In a recorded fight against Mammon with refinement 4, the damage numbers matched the additional 9% of each recipient's base ATK despite the boss's Suppress restriction. On a fixed rotation, applying the upgrade after the first hit reproduced all 14 affected comparison values exactly at displayed precision. The first hit stayed at the initial bonus. Simulating successful control and its accompanying DEF reduction overshot the observed damage.

These measurements establish the damage pattern. The native notification that drives the weapon remains unconfirmed. The simulator applies this interpretation to Sakiri's Suppress against immune targets at every refinement, using each tier's own bonus. Other refinements and cross-wearer replacement remain unverified in live combat.

## Open questions

The exports leave the runtime activation of the TagChecks and the producer and timing of `_1_5` unresolved.

## Refinement scaling

**Morphix**

> Increases Charge Efficiency by `{0}`. Increases Team ATK by `{2}` for `{1}`s after the wearer casts an Ultimate. Increases Team ATK by an additional `{3}` if enemies are controlled by the Ultimate. Effects with the same name do not stack.

See [refinement parameters](../../shared/weapon-refinement-values.md) for the tier values.

## Client evidence

Each rank adds `ChargeGetEfficiencyBase` and grants `Buff_Fork_mofeikesi_1_3` on `BUFF_EVENT_Q_SKILL_BEGIN`. The `Cau_Fork_mofeikesi1_1`, `1_2` and `1_3` calculations select the Charge Efficiency, base ATK bonus and additional ATK bonus curves by the wearer's equipped effect. The global `_1_3` and `_1_4` ATK effects both use additive `AtkUp`, the 20-second curve and a one-stack limit per target. The base `_1_3` effect removes the additional `_1_4` effect on finish.

All five tiers bind `GameplayCue.Common.Fork.mofeikesi`. The matching `GC_Buff_Fork_Mofeikesi` starts `AsyncTaskCharacterControlEffect` on the wearer. Its `GameplayTagContainers` list Stun, Frozen, Imprison and Stone under `State.ControlState`, plus Float and Suppress under `State.AniState`. The control callback checks that `UseAbility` is valid and has `Ability.UltraSkill` before applying `Buff_Fork_mofeikesi_1_4`. This supports the modeled Sakiri trigger. The cue does not establish when the native control notification arrives relative to damage.

The expansion exports also contain `TagCheck/Buff_Fork_mofeikesi_<tier>_2`. These effects grant `_1_3` on begin and try to grant `_1_4` before skill-hit damage calculation. `Con_Fork_mofeikesi_1` checks for the `_1_5` marker on `SourceActor`. Each TagCheck has `NeverRefresh`, and T2–T5 remove and block lower-rank TagChecks. The serialized equipped effects grant `_1_3` directly.

## Checks and calculations

At level 80, stage 6, apply build stats once. An authored +50% efficiency gives 1.68/1.71/1.74/1.77/1.80 at T1–T5. Multiplying at T1 would give `1.50 × 1.18 = 1.77`. With the 12% two-piece bonus instead, T1 gives 1.30. Two 9-energy grants deliver 11 then 12 and leave 2/5 carry.

In the [energy rotation](../../../../examples/good-boy-energy-cycles.nte), A0 Sakiri spends 240 Energy across two Skill/Burst visits funded by Normal chains and off-field Mint grants. The [control variant](../../../../examples/good-boy-control-cycles.nte) uses an immune first dummy and a controllable second one. At 2,000 compiled and 1,000 base ATK, the upgrade gives 2100→2160, 2115→2185, 2130→2210, 2145→2235 and 2160→2260 across T1–T5.

[Build projection](../../../../crates/content/src/simulation/tests/good_boy_cycles.rs) rejects duplicate or invalid multipliers, changed unit hints and missing or extra dependencies. See [control timing](../../../../crates/content/src/simulation/tests/good_boy_control.rs) for overlapping casts.
