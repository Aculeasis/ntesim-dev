# Marching Beyond Time

`weapon:fork_Time` is an orange Group ONE Arc. `DT_ForkItemData` limits
Hotori's exclusivity to a weapon skin change.

## Simulator behavior

The simulator uses admitted casts for the wearer and allied Redirect
events, Support begin and the Ultimate conversion, with the 70-second
effects on the World clock. Category Q proxies for the Ultimate tag when
the packet metadata does not expose it directly. Modifiers affect only
the wearer, survive switching and clear at the next wearer Redirect or
at expiry. Base and per-stack Crit DMG apply to eligible damage during
the window. DEF Ignore
requires a three-stack conversion and applies to the same eligible damage.

## Open questions

The cue's timing relative to the first damage packet and the native clock behavior remain unverified.

## Refinement scaling

**Time Beyond Time**

> Increases ATK by `{0}`. Enters Wastelab and clears current Wastetime when the wearer casts a Redirect Skill. While in Wastelab, allies gain 1 stack of Wastetime each time they use a Redirect or Support Skill, up to 3 stacks. When the wearer uses their Ultimate in Wastelab, they exit Wastelab and consume all Wastetime, increasing Ultimate Crit DMG by `{1}`, plus an additional `{2}` per Wastetime consumed. Consuming 3 Wastetime stacks at once grants an extra `{3}` DEF Ignore for `{4}`s.

| Rank | buff_Time_AtkUp | buff_Time_stateCritDamageUp | buff_Time_CritDamageUp | buff_Time_DefIgnore | buff_Time_DefIgnore_Dur (s) |
| --- | --- | --- | --- | --- | --- |
| T1 | 16.00% | 24.00% | 8.00% | 12.00% | 70.00 |
| T2 | 20.00% | 30.00% | 10.00% | 15.00% | 70.00 |
| T3 | 24.00% | 36.00% | 12.00% | 18.00% | 70.00 |
| T4 | 28.00% | 42.00% | 14.00% | 21.00% | 70.00 |
| T5 | 32.00% | 48.00% | 16.00% | 24.00% | 70.00 |

## Base stats and scaling

`DT_ForkUpgradeData` selects the `Fork_rank5_1_lv*` modifiers in
`DT_ForkModifyData`, starting at 37 base ATK at level 1.
`DT_ForkBreakthroughData` selects the `fork_Time_rank5_stage*` modifiers.

| Stage | Level cap | Upgrade ATK at cap | Breakthrough ATK | Base ATK at cap | CRIT Rate (`CritBase`) |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 128 | 0 | 128 | 9.60% |
| 1 | 30 | 176 | 26 | 202 | 12.00% |
| 2 | 40 | 224 | 51 | 275 | 14.40% |
| 3 | 50 | 272 | 77 | 349 | 16.80% |
| 4 | 60 | 320 | 102 | 422 | 19.20% |
| 5 | 70 | 368 | 128 | 496 | 21.60% |
| 6 | 80 | 416 | 154 | 570 | 24.00% |

## Client evidence

The five `Buff_Fork_Time_Lv*` assets add `AtkUp` and open Wastelab on
the wearer's `SKILL_REALFINISH`. That event clears stored Wastetime and all
three prior Ultimate effects. The main effect listens for allied
`SKILL_REALFINISH_ALL_PLAYER` and `QTE_BEGIN_ALL_PLAYER`. `Con_Fork_Time`
checks that the listener's source has Wastelab and differs from the event's
other actor. `Buff_Fork_Time_Save` stores up to three stacks on the wearer.
`Buff_Fork_Time_State` responds to `Q_SKILL_BEGIN` by applying
`Buff_Fork_Time_Use`, which advertises `GameplayCue.Common.Fork.Time.Effect`.

Both languages of `buff_fork_Time_effect` specify a three-stack cap and threshold.
The matching `GC_Buff_Fork_Time` cue checks authority and Wastelab, applies
`CritDamUp2` and removes Wastelab even at zero stacks. If `Save` is present,
the cue reads its stack count, passes it to `CritDamUp`, checks for exactly
three before applying `DefIgnore`, then clears `Save`. The 0.5 s duration
on `Use` belongs to the cue trigger.

`Buff_Fork_Time_CritDamUp`, `Buff_Fork_Time_CritDamUp2` and
`Buff_Fork_Time_DefIgnore` all use the 70-second curve and require the
damage tag `State.Damage.UltraSkill`. Their calculation assets bind the
per-stack Crit DMG, base Crit DMG and DEF Ignore curves respectively.
Hotori's initial Burst and Katana hits have category Q. Both plunges have
category X, but only the Time Stop plunge carries `State.Damage.UltraSkill`
and qualifies for the Ultimate bonuses. The ordinary plunge carries
`State.Damage.Melee`.

## Checks and calculations

The [shared script](../../../../examples/marching-beyond-time-cycles.nte)
uses A0 Hotori, two public Support admissions and Hathor's Redirect to
consume three stacks in the first Burst. Hotori's next Redirect clears the
prior modifiers. Zero's second Support grants one stack for the next Burst.

With 1000 combined base ATK and 0.50 baseline CRIT DMG, T1 uses
1160 live ATK and critical multipliers of 1.98 and 1.82 for the two Bursts.
T5 uses 1320 ATK and multipliers of 2.46 and 2.14. Against DEF 1080 at level
80, the first Burst's factor is `1 / (2 - ignore)`. The second Burst and
ordinary packets use `1 / 2`.
