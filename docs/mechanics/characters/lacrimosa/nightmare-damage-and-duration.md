# Lacrimosa Nightmare

[Combat reference](action-damage.md) · [Limits](#unknown-execution-policies)

## Multi-target execution extension

Nightmare persists off field. The source model attaches it to living recipients of eligible hits. Morning Tomato and the ranged Burst slam apply five stacks per recipient. The five melee Burst flurries apply one stack each. Normals, Flavor Variation, the melee projectile explosion, Critical Riposte and plunge apply one stack per eligible connected damage packet. The three `B_Melee3_1` packets are excluded. Support has no Blood producer entry.

Each Lacrimosa–target pair has a ten-stack cap, a one-second tick grid and a refreshable deadline. The first tick is one second after application. While stacks remain, reapplication keeps the grid and refreshes the deadline to 3 s (6 s with A4). Expiry removes one stack and advances the deadline by the same duration before evaluating a coincident tick. A tick's coefficient is live stack count times the effective Normal-talent Blood coefficient. At Normal 8, five stacks use 51.5% ATK at A0 and 68.5% ATK with A1. Blood packets have a fixed 50% crit chance and carry zero Energy, Cycle and Break.

The admitted raw schedule-only research option keeps its cast-coordinate and target-zero application. The source path uses effective Normal talent and recipient contact. Both use the same cap, tick train and A1 row.

## Unknown execution policies

The native tick clock and hybrid-server variant selection remain unresolved. The simulator stops before an A3 fifth-stage hit or A5 Nightmare tick reaches an unsupported settlement on a living target with Nightmare stacks. [Shared World clocks](../../shared/clocks-and-action-timing.md)

## Source and unresolved execution

- `GC_Lacrimosa_MeleeTotal.DamageBloodGEMap` binds exact hit classes and reads the owner's Normal level. Runtime Skill1 and UltraSkill2 entries are five, replacing the Skill1 map default of three. UltraSkillModB2 is one. The English and Chinese descriptions state one stack per Normal damage instance. The producer returns if the exact class is absent. It includes `B_Melee3` and `B_Melee3_Explode`. The distinct `B_Melee3_1` class fails the lookup, and the two runtime map writes update only Skill1 and UltraSkill2. In the [source sequence](action-damage.md#actions), the three extra contacts in melee section two add no stacks. Section three contributes two stacks from the shatter and the direct hit. At Normal 8 and A0 these stacks contribute 2 × 10.3% = 20.6% ATK on a tick before expiry. Spell and projectile delivery remain subject to the action model.
- Both Blood effects carry `State.Damage.Dot.Blood` and `State.Damage.Melee`. Plunge also carries `State.Damage.Melee` alongside `State.Damage.Branch.AirAttack` despite its X source category. The Blood effects declare `StackLimitCount=10`, `NeverReset` and `RemoveSingleStackAndRefreshDuration`. Their coefficient calculator separately clamps the added-stack term at 20. Native initial-tick, saturation refresh and same-time event ordering remain uncertain. The sim resolves existing hits before contact-driven refresh.
- Effect1 names the enhanced `Blood_Damage_LV6` row. The sim selects one variant by A1. The native producer requests both; their complementary carrier predicates both pass through the hybrid-server shortcut, so final native selection there is unresolved.
- Effect3 requests `GE_Lacrimosa004_SettleRemainingDam_Lv3` on the fifth stage in both stances. The component queries the Blood tag. How it values remaining ticks, orders the triggering hit and consumes or preserves stacks still needs evidence.

## A5 MaxHP reduction and healing source chain

The client describes temporary MaxHP reduction at 200% of each Nightmare hit, self-healing every 3 s at 1.5% of the window's Nightmare damage and retention of stacks when targets receive healing. `Buff_Lacrimosa004_Level5` binds the max-HP modifier to source-owned Blood. The healing execution rounds up after the damage getter and rate multiplication. The damage basis, temporary MaxHP restoration, healing window/reset and final HP settlement remain unverified. Target healing-driven stack removal is unmodeled at all awakenings.
