# Reality Refuge — Swallowtail

Reality Refuge (`weapon:fork_Butterfly`) contributes 570 base ATK and
30% ATK at level 80 and breakthrough 6. See
[weapon progression](../../shared/equipment-builds.md).

| Refinement | Anima damage | Attachment damage | Attachment damage after Ultimate |
| --- | ---: | ---: | ---: |
| T1 | 15% | 10% | 20% |
| T2 | 17.5% | 11.25% | 22.5% |
| T3 | 20% | 12.5% | 25% |
| T4 | 22.5% | 13.75% | 27.5% |
| T5 | 25% | 15% | 30% |

## Combat model

The wearer's Anima and Attachment bonuses add in the ordinary damage bonus
zone. An Anima packet with the Attachment tag gets both. This includes
[Jiuyuan's Rose Pact ticks and settlements](../../characters/jiuyuan/action-damage.md#rose-pact).

An admitted wearer Ultimate replaces the base Attachment bonus with the
higher value for six world seconds. A recast refreshes the window without
stacking. Switching preserves it. Off-field damage samples the bonus on
delivery, and a hit at exact expiry uses the base Attachment bonus.

## Evidence

Refinement values come from `DT_ForkUpgradeStarDataTable` and `CT_ForkBuff`.
Cast admission and the exact expiry boundary are simulator timing rules.
See the [combat test](../../../../crates/content/src/simulation/tests/butterfly_cycles.rs)
and [continuing Pact example](../../../../examples/reality-refuge-cycles.nte).
