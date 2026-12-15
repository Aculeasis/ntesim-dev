# Song of the Whale

`weapon:fork_Whale` · `EItemQuality::ITEM_QUALITY_ORANGE` · `ECharacterGroupType::CHARACTER_GROUP_TYPE_THREE`

## Simulator behavior

Rust adds the secondary and passive ATK percentages on combined character
and weapon base ATK. It adds the Broken bonus to the ordinary damage bonus
sum while the target carries the active Broken status. The model credits
wearer-attributed defeats and retains the wearer's cooldown across switches. The Broken tag mapping and detailed heal settlement are also
model assumptions.

## Open questions

The native event's delivery to off-field wearers on teammate defeats remains unverified.
All five tier buffs use
`BUFF_EVENT_KILL_ALL_PLAYER` with `BySelf` for the heal and cooldown.
This identifies the recipient, but leaves defeat attribution open. The
separate `GC_Buff_Fork_Whale` cue checks the damaged character's HP and
Broken state. The tier buffs do not register that cue, so its checks do
not establish a second heal trigger.

## Refinement scaling

**Deep Blue Sorrow**

> Increases ATK by `{0}`. Increases the wearer's damage to Broken enemies by `{1}`. Restores `{2}` HP to the wearer if a Broken enemy is defeated. Triggers at most 1 every `{3}`s.

| Rank | buff_Whale_AtkUp | buff_Whale_Up | buff_Whale_Hp | buff_Whale_CD (s) |
| --- | --- | --- | --- | --- |
| T1 | 12.00% | 12.00% | 30.00% | 30.00 |
| T2 | 14.00% | 14.00% | 30.00% | 30.00 |
| T3 | 16.00% | 16.00% | 30.00% | 30.00 |
| T4 | 18.00% | 18.00% | 30.00% | 30.00 |
| T5 | 20.00% | 20.00% | 30.00% | 30.00 |

## Base stats and scaling

At Lv 1 and stage 0 the Arc has 33 base ATK and 11% ATK. The
`DT_ForkUpgradeData` pack `upgrade_pack_Fork_rank52_1` selects level ATK
independently of breakthrough. `DT_ForkBreakthroughData` selects the level
cap and the stage's additive `AtkBase` and `AtkUp` in `DT_ForkModifyData`.

| Breakthrough | Level cap | Level ATK at cap | Breakthrough ATK | Total base ATK at cap | ATK secondary |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 116 | 0 | 116 | 11% |
| 1 | 30 | 160 | 21 | 181 | 13.75% |
| 2 | 40 | 203 | 43 | 246 | 16.50% |
| 3 | 50 | 247 | 66 | 313 | 19.25% |
| 4 | 60 | 290 | 89 | 379 | 22% |
| 5 | 70 | 334 | 112 | 446 | 24.75% |
| 6 | 80 | 377 | 135 | 512 | 27.50% |

## Client evidence

All five ranks add `AtkUp` and conditionally
add `DamageUpGeneralBase`. The calculation assets select the respective tier
from the wearer's buff and read the matching curve. `Con_Equipment_Chaos_4`
checks that the target's `GetBalancedState()` returns 1 for the damage bonus.

The tier buffs subscribe to `BUFF_EVENT_KILL_ALL_PLAYER` and apply the heal
and cooldown to self. `Con_Fork_Whale` checks the same target state and
requires the source to have no `Buff_Fork_Whale_CD`. The instant
`Buff_Fork_Whale_Heal` uses `MaxHPRecoverHPExecution` and the
`buff_Whale_Hp` coefficient. The cooldown uses `buff_Whale_CD`, with one
stack per source and no duration refresh. [The public Arc catalog corroborates the stats and tooltip.](https://www.prydwen.gg/neverness-to-everness/arcs)

## Checks and calculations

The [shared script](../../../../examples/whale-break-defeat-cycles.nte) equips
A0 Hathor/Song of the Whale. Its four anonymous dummies declare current gauge1/2,
original capacity1 and six-second Broken duration. Connected three-packet Skills
admitted at 0/30 s deplete real gauges at .516245/30.732420 s. Native Break HP
contributions combine with the Skill to defeat two secondary dummies in the
first period and the remaining secondary in the second. The two
simultaneous first defeats share one wearer cooldown; the second heal occurs
exactly at its 30 s deadline. No caller-supplied Broken tag or resource reset is
required.

Independent T1–T5 Rust checks isolate static ATK 1500 and base ATK 1000. The weapon
adds 120/140/160/180/200 live ATK, rather than multiplying the static pool. With
talent-one Normal coefficient .243, Broken hits at 2.216746/32.216746 s use the same
additive 12/14/16/18/20% damage zone; contacts at exact native recovery
6.516245/36.732420 s lose that zone. Explicit source waits account for the native
216746 µs first-Normal contact without overriding its packet/recovery timing. Each
level 80 Break contribution is independently `3603 * (1/3) = 1201` at DEF/RES 0,
without ordinary weapon ATK/damage scaling. Four first-generation and two later
contributions retain owner/target identities and cause the expected defeats.

Native Max HP 15998 and tenth-HP admission give initial HP 1599. Both heals round
`15998*.30` once to 4799, leaving11197 HP at every refinement. Defeats/heals occur
at .982202/30.982202 s, exactly thirty seconds apart. The authored last dummy HP 12500
keeps it alive through the second Break at every tier: even T5 has dealt only
12490.82 exact damage/12491 rounded HP loss by that point; T1 exceeds12500 after
the third Skill packet. A matching scenario
without gauges still defeats ordinary targets but grants no Broken bonus or
healing. Native live source and JSON request replay retain the complete reports
across all refinements. The existing unit boundary
retains live Max HP/healing modifiers, overflow, other-killer and dead-wearer
checks.
