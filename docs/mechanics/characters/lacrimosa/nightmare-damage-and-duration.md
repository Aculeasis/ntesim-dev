# Lacrimosa Nightmare

[Combat reference](action-damage.md) · [Limits](#unknown-execution-policies)

## Multi-target execution extension

Nightmare persists off field. We assume defeat clears all stacks and cancels future Blood ticks, so revival requires a fresh application. The source model attaches it to living recipients of eligible hits. Morning Tomato and the ranged Burst slam apply five stacks per recipient. The five melee Burst flurries apply one stack each. Normals, Flavor Variation, the melee projectile explosion, Critical Riposte and plunge apply one stack per eligible connected damage packet. The three `B_Melee3_1` packets are excluded. Support has no Blood producer entry.

Each Lacrimosa–target pair has a ten-stack cap, a one-second tick grid and a refreshable deadline. The first tick is one second after application. While stacks remain, reapplication keeps the grid and refreshes the deadline to 3 s (6 s with A4). Expiry removes one stack and advances the deadline by the same duration before evaluating a coincident tick. A tick's coefficient is live stack count times the effective Normal-talent Blood coefficient. At Normal 8, five stacks use 51.5% ATK at A0 and 68.5% ATK with A1. Blood packets have a fixed 50% crit chance and carry zero Energy, Cycle and Break.

The admitted raw schedule-only research option keeps its cast-coordinate and target-zero application. The source path uses effective Normal talent and recipient contact. Both use the same cap, tick train and A1 row.

## Unknown execution policies

The native tick clock and hybrid-server variant selection remain unresolved. [Shared World clocks](../../shared/clocks-and-action-timing.md)

## Source and unresolved execution

- `GC_Lacrimosa_MeleeTotal.DamageBloodGEMap` binds exact hit classes and reads the owner's Normal level. Runtime Skill1 and UltraSkill2 entries are five, replacing the Skill1 map default of three. UltraSkillModB2 is one. The English and Chinese descriptions state one stack per Normal damage instance. The producer returns if the exact class is absent. It includes `B_Melee3` and `B_Melee3_Explode`. The distinct `B_Melee3_1` class fails the lookup, and the two runtime map writes update only Skill1 and UltraSkill2. In the [source sequence](action-damage.md#actions), the three extra contacts in melee section two add no stacks. Section three contributes two stacks from the shatter and the direct hit. At Normal 8 and A0 these stacks contribute 2 × 10.3% = 20.6% ATK on a tick before expiry. Spell and projectile delivery remain subject to the action model.
- Both Blood effects carry `State.Damage.Dot.Blood` and `State.Damage.Melee`. Plunge also carries `State.Damage.Melee` alongside `State.Damage.Branch.AirAttack` despite its X source category. The Blood effects declare `StackLimitCount=10`, `NeverReset` and `RemoveSingleStackAndRefreshDuration`. Their coefficient calculator separately clamps the added-stack term at 20. Native initial-tick, saturation refresh and same-time event ordering remain uncertain. The sim resolves existing hits before contact-driven refresh.
- Effect1 names the enhanced `Blood_Damage_LV6` row. The sim selects one variant by A1. The native producer requests both; their complementary carrier predicates both pass through the hybrid-server shortcut, so final native selection there is unresolved.

## A3 detonation

The English and Chinese `GA_Lacrimosa_star3_des` descriptions specify immediate settlement on the fifth Normal stage. The ranged and melee effect lists place `GE_Lacrimosa004_SettleRemainingDam_Lv3` after the direct damage and displacement effects on `Melee5` and `B_Melee8` respectively. The earlier melee contacts only build stacks. `SettleRemainingDamageGEComp` queries `State.Damage.Dot.Blood`, which covers both Nightmare variants.

[Player comparisons](https://forum.gamer.com.tw/C.php?bsn=80679&snA=2611) suggest that A4 roughly doubles detonation damage and A5 applies. [One test description](https://www.bilibili.com/video/BV1u8jW6ZEVy/) reports five critical hits and one ordinary hit in the same detonation. These observations support separate hits but leave the exact count and ordering uncertain. A [reported stance difference on PC](https://forum.gamer.com.tw/C.php?bsn=80679&page=1&snA=2651&tnum=23) has no confirmation for the current client.

We assume the finisher applies its stack and refreshes the duration before settlement. Each surviving target takes three immediate ticks, or six with A4, at its refreshed stack count capped at ten. Each tick uses the usual independent 50% crit chance in both stances, equipment effects and [A5](#a5-maxhp-reduction-and-healing-source-chain). At effective Normal 8, five stacks followed by the finisher give six stacks and three hits of 61.8% ATK each without A1 or A4. Already due ticks resolve normally. Detonation cancels subsequent ticks, excludes later decay extensions and consumes all settled stacks. The next application starts a new grid.

## A5 MaxHP reduction and healing source chain

### Client evidence

- The English and Chinese `GA_Lacrimosa_star5_des` descriptions agree with the [effect parameters](../../../../crates/content/src/characters/lacrimosa/a5.rs) from `DT_LacrimosaEffectFigure`. The client specifies a MaxHP reduction of 200% of each tick and self-healing every 3 s for 1.5% of the total Nightmare damage in that period. `1004AwakenEffect.Effect5` grants `Buff_Lacrimosa004_Level5`. Its `HTReduceTargetTempMaxHPAfterAttackGEComp` requires the source's own Blood damage and lists both the ordinary and A1 effects.
- The awakening applies a periodic Cure buff with no expiry and removes it when the awakening ends. The controlled and reserve branches use the same execution. The reserve effect hides the floating number. `Player_004_Lacrimosa` binds the Blood tag and recovery rate on `LacrimosaLogicObj`. The calculation reads `StatisticalTotalBloodDamVal`, and `BP_LacrimosaCureLevel5Execution` calls `GetRecoverHPValFromBloodDam` and rounds the product with the rate upward.
- Both Blood variants request removal of one stack on target treatment. `Con_Lacrimosa_TargetGotTreatment` rejects removal when the source has A5. Dummies receive no healing, so this distinction has no effect in current scripts. Healing Lacrimosa herself never removes target stacks.

### Modeled settlement

For each tick from a living Lacrimosa in combat, the simulator uses the rounded damage `D` after defenses and crit. The recovery total includes overkill. If the target survives, the tick also reduces its current MaxHP `M` by `2 × D` down to 1. Let `H` be the HP left after the hit. Current HP becomes `max(1, round(H × newMaxHP / M))` with ties upward. This also applies to boss dummies. A target starting at 50000/100000 takes a 1000 hit and ends at 48020/98000. Only 1000 counts toward damage and DPS. The additional 980 HP loss appears in the structural HP record and affects subsequent thresholds and survival.

Proportional settlement follows [player measurements on Bopp](https://www.reddit.com/r/LacrimosaMains/comments/1txti2v) and the [Chinese mechanics discussion](https://tieba.baidu.com/p/10751915549). The client data alone does not establish the order, limits, rounding, or reversal. Each source retains its own reduction alongside [Fadia's extraction](../fadia/action-damage.md#nova-maxhp-extraction). Field switches, stack expiry and defeat leave reductions in place. Explicit combat exit restores only this source's share of MaxHP without healing. A5 is inactive until reentry.

Lacrimosa accumulates damage across all targets in 3-second windows starting at combat entry on the [World clock](../../shared/clocks-and-action-timing.md). Ticks due at the boundary count toward the closing window. The base heal is `ceil(sum(D) × 0.015)` before [ordinary healing modifiers and settlement](../../shared/damage-and-stat-zones.md). Empty windows do nothing. Field switches and stack refreshes preserve the window. Defeat discards pending healing. Exit clears it and reentry starts a fresh window. The damage basis, native getter/reset, phase, pause policy and final healing modifiers are assumptions.
