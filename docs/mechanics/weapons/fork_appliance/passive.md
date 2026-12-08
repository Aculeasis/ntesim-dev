# Real Music

`weapon:fork_appliance` is a Blue, Group Two Arc in the frozen Global tables.

## Base stats and scaling

Level 1 starts at 24 Base ATK and 8% ATK. The table shows each breakthrough
at its level cap.

| Breakthrough | Level cap | Level ATK | Breakthrough ATK | Total Base ATK | ATK bonus |
|---:|---:|---:|---:|---:|---:|
| 0 | 20 | 84 | 0 | 84 | 8% |
| 1 | 30 | 116 | 17 | 133 | 10% |
| 2 | 40 | 147 | 35 | 182 | 12% |
| 3 | 50 | 179 | 53 | 232 | 14% |
| 4 | 60 | 210 | 71 | 281 | 16% |
| 5 | 70 | 242 | 89 | 331 | 18% |
| 6 | 80 | 273 | 107 | 380 | 20% |

`DT_ForkItemData` binds `upgrade_pack_Fork_rank3_1` and
`Breakthrough_pack_fork_appliance`. `DT_ForkUpgradeData` and
`DT_ForkBreakthroughData` select the level `AtkBase` and breakthrough
`AtkBase`/`AtkUp` modifiers in `DT_ForkModifyData`. A wearer with 600 native
Base ATK reaches 980 Base ATK and gains 20 percentage points of ATK at level 80.

## Refinement scaling

Haunted Record increases the wearer's Redirect Skill DMG. Each refinement
row in `DT_ForkUpgradeStarDataTable` selects its wearer-local
`Buff_Fork_Appliance_<rank>_1` and the percent curve `CT_ForkBuff:buff_appliance_Up`.

| Rank | Redirect Skill DMG bonus |
|---|---:|
| T1 | 12% |
| T2 | 13% |
| T3 | 14% |
| T4 | 15% |
| T5 | 16% |

## Native evidence and simulation

In the PC 1.4 client exports, all five carrier buffs inherit infinite duration
and a per-source stack limit of one from `Buff_Fork_Base`. The serialized
`buff_bogetedeliwu_CD` duration magnitude is inactive under that policy. The
carriers each require source tag `State.Damage.Skill` for an additive
`DamageUpGeneralBase` modifier. `Cau_Fork_Appliance_1` checks the owner's tier
buff classes from highest to lowest and reads `buff_appliance_Up` at the
chosen rank, defaulting to T1.

`weapons.appliance_v1` applies the bonus at packet delivery, including delayed
off-field hits. It uses native category E as a proxy for the Skill tag, with
exceptions from the decoded packet assets and their parent classes. Iroi's
Syringe Sheep Support packets carry `State.Damage.Skill.OneirSheep` and match
the required parent tag. Syringe Sheep's A2 assist also carries this child
tag. Iroi's tap Skill resource carrier, Gun and Trumpet A2 assists, and
Lacrimosa's historical stolen-hit preview asset lack the Skill tag. Mint's
category-Q Burst packets carry `State.Damage.UltraSkill` and receive zero
bonus. [Unreal Gameplay Tag matching](https://dev.epicgames.com/documentation/unreal-engine/API/Runtime/GameplayTags/FGameplayTagContainer)

The [shared Mint script](../../../../examples/real-music-redirect-cycles.nte)
delivers two Skills for eight eligible hits across two dummies. At 1,000 ATK
with a .900 coefficient and .25 existing general damage bonus, each Skill hit
deals 1,233/1,242/1,251/1,260/1,269 damage at T1–T5. The 28 paid Burst hits
use `1000 * coefficient * 1.25`. Rust checks the additive zone, wearer
ownership, late delivery after switching, the Iroi packet exceptions and
invalid classifications. Native, WASM and Worker parity coverage uses the
Mint script at all five ranks. Global release availability and live-client
effect application remain unverified.
