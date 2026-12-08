# The Rain That Shook the World — Hypervortex

`weapon:fork_Worldrain` is an S-rank Solid Arc (Orange, Group One).
`DT_ForkItemData/fork_worldrain` assigns Zero's two variants an exclusive
weapon appearance. The combat passive is available to other Solid wearers.
Global players reported obtaining the Arc from the Limited Press Arc Pack.
[Global acquisition report](https://portaldopixel.com.br/obter-arc-rain-that-shook-the-world-esper-zero-nte/)

## Progression

`DT_ForkUpgradeData` and `DT_ForkBreakthroughData` join
`upgrade_pack_Fork_rank52_1` and `Breakthrough_pack_fork_worldrain` to
`DT_ForkModifyData`. Lv. 1 starts at 33 base ATK and 8.80% CRIT Rate. Each row
shows the stage at its level cap.

| Stage | Level cap | Level ATK | Stage ATK | Total base ATK | CRIT Rate (`CritBase`) |
|---|---:|---:|---:|---:|---:|
| 0 | 20 | 116 | 0 | 116 | 8.80% |
| 1 | 30 | 160 | 21 | 181 | 11.00% |
| 2 | 40 | 203 | 43 | 246 | 13.20% |
| 3 | 50 | 247 | 66 | 313 | 15.40% |
| 4 | 60 | 290 | 89 | 379 | 17.60% |
| 5 | 70 | 334 | 112 | 446 | 19.80% |
| 6 | 80 | 377 | 135 | 512 | 22.00% |

The Arc adds both stats to the wearer. For example, 600 character base ATK
becomes 1,112 with the maxed Arc.

## Refinement

`DT_ForkUpgradeStarDataTable` binds Hypervortex to the three `CT_ForkBuff`
curves below and assigns each tier its corresponding
`Buff_Fork_Worldrain_Lv1` through `Lv5` listener. The October and December
client tables give the same values. [English tooltip](https://nte-db.pages.dev/en/forks/fork_worldrain/)

| Tier | Cosmos Skill and Ultimate damage (`buff_worldrain_CosmosUp`) | CI points (`buff_worldrain_Mag`) | Duration (`buff_worldrain_CD`) |
|---|---:|---:|---:|
| T1 | 30% | 36 | 15 s |
| T2 | 33% | 45 | 15 s |
| T3 | 36% | 54 | 15 s |
| T4 | 39% | 63 | 15 s |
| T5 | 42% | 72 | 15 s |

## Native effects and simulator behavior

The PC 1.4.0 build 566459 rank assets add `DamageUpCosmosBase` under the source
tags `State.Damage.Skill` and `State.Damage.UltraSkill`.
`Cau_Fork_WorldRain` binds the refinement's Cosmos curve. The simulator uses
the delivered Cosmos packet's native E or Q category for these tags, including
off-field delivery by the wearer. Zero's extra Skill damage packets
(`Skill_Kill_Damage_lv1/lv2` for both 046 and 051) are category E and inherit
`GE_Female_DamageBase` without the Skill tag. They receive no bonus. The
modifier adds in the ordinary damage bonus zone. A missing or unknown Cosmos
packet category diagnoses when reached.

Each listener adds `Buff_Fork_Worldrain_Effect` to the wearer on
`BUFF_EVENT_SKILL_REALFINISH` and removes it when the listener ends. The child
uses the 15-second curve, allows one stack per source and adds `MagBase` via
`Cau_Fork_WorldRain_Effect`. The tooltip specifies a duration reset on
reapplication. The exported child has no explicit refresh-policy override.

`weapons.worldrain_v1` uses successful wearer Redirect Skill admission as a
proxy for native real finish. Hotori's ability declares
`Ability.Skill.LogicHandleRealFinish` without establishing the timestamp of
the native emission. A cast interrupted before native finish can therefore
already have granted CI in the simulator. The wearer receives one refreshing
window in world time. Switching preserves it, and it expires before an
equal-time CI read. Cycle Intensity feeds reaction calculations through their
own stat readers.

## Verification

The [continuing Hotori script](../../../../examples/worldrain-cycle-intensity.nte)
grants CI at 11 s. The reactions at 13 s and 25 s capture it. Another Skill at
26.65 s refreshes the window, so the reaction at 33 s still selects Hotori.
Moving that reaction to the exact 41.65 s expiry selects outgoing Iroi in the
zero-CI tie. Each reaction spends a distinct outgoing Cycle pool.

Rust tests compare all five tiers to zero-CI controls using the independent
Blossom factor `1 + CI / 600`. They check exact expiry, retained factors on
previously admitted packets, damage bonus category and element exclusions,
off-field delivery and replay. Zero's damage check covers the tagged Skill hit
and the untagged awakening follow-up. Native, WASM and Worker parity include
both continuing rotations.
