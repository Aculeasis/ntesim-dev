# Reality Refuge — Swallowtail

Reality Refuge (`weapon:fork_Butterfly`) is an Arc with separate Anima and Attachment bonuses.

## Simulator behavior

The wearer's Anima and Attachment bonuses add in the ordinary damage bonus
zone. An Anima packet with the Attachment tag gets both. This includes
[Jiuyuan's Rose Pact ticks, timeout and Bud Boom](../../characters/jiuyuan/action-damage.md#rose-pact).
Her breakthrough 4 Pistil follow-up requires a Pact but lacks the Attachment
damage tag, so it only receives the Anima bonus.

An admitted wearer Ultimate replaces the base Attachment bonus with the
higher value for six world seconds. An overlapping cast preserves the existing
window and its deadline. A cast after expiry opens a new window. Switching
preserves the window. Off-field damage samples the bonus on delivery, and a
hit at exact expiry uses the base Attachment bonus.

## Timing assumptions

Cast admission, World-clock sampling and exact expiry are simulator timing rules.

## Refinement scaling

| Refinement | Anima damage | Attachment damage | Attachment damage after Ultimate |
| --- | ---: | ---: | ---: |
| T1 | 15% | 10% | 20% |
| T2 | 17.5% | 11.25% | 22.5% |
| T3 | 20% | 12.5% | 25% |
| T4 | 22.5% | 13.75% | 27.5% |
| T5 | 25% | 15% | 30% |

## Base stats and scaling

The weapon contributes 37 base ATK and 12% ATK
at level 1 and breakthrough 0. At level 80 and breakthrough 6, it contributes
570 base ATK (416 from levels and 154 from breakthroughs) and 30% ATK. See
[weapon progression](../../shared/weapon-progression.md).

## Client evidence

`DT_ForkUpgradeData`, `DT_ForkBreakthroughData` and `DT_ForkModifyData` supply
the level and breakthrough stats. `DT_ForkUpgradeStarDataTable` supplies the
English tooltip and binds refinements to `Buff_Fork_Butterfly_Lv1` through
`Lv5`. The parent buffs add
`DamageUpNatureBase` and use `State.Damage.Attachment` to select the
conditional Attachment modifier. Their `Q_SKILL_BEGIN` event applies the
wearer-only `Buff_Fork_Butterfly_Effect`, which reads the six-second duration
from `CT_ForkBuff` and sets a per-source cap of one with `NeverRefresh`.

## Checks and calculations

With 1,000 live ATK and all other factors neutral, the 15% ATK Pistil
follow-up at T1 deals `1,000 × 0.15 × 1.15 = 172.5` before rounding both
inside and outside the Ultimate window. A tagged Anima packet instead
uses `1 + 0.15 + 0.20 = 1.35` during that window.

See the
[overlap test](../../../../crates/content/src/simulation/tests/butterfly.rs),
[combat test](../../../../crates/content/src/simulation/tests/butterfly_cycles.rs)
and [continuing Pact example](../../../../examples/reality-refuge-cycles.nte).
