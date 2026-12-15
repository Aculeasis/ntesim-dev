# Clear Skies

`weapon:fork_PaperPlane` is a Purple, Group Two Arc in the frozen Global tables.

## Simulator behavior

`weapons.paper_plane_v1` uses each delivered packet's Anima (`NATURE`) element
and E/Q damage source category as the eligibility check. Category is a proxy
for the native tags. Mint's Skill and Ultimate carry the corresponding tags,
and her Support carries `State.Damage.QTE`.
Linko's category-A Branch carries `State.Damage.Skill`, and his Group Three
loadout is incompatible with Clear Skies. The bonus adds to the wearer's
damage-bonus zone at delivery, including delayed packets after a switch.
Category-A Normal packets, category-H Support packets, other elements and
allied packets are excluded.

## Open questions

Release availability and live-client effect application remain unverified.

## Refinement scaling

Paper Squadron increases the wearer's Anima Redirect Skill and Ultimate DMG.
`DT_ForkUpgradeStarDataTable` binds each tier to a wearer-local
`Buff_Fork_PaperPlane_LvN` and the `CT_ForkBuff` curve `buff_PaperPlane_Up`.

| Rank | buff_PaperPlane_Up |
| --- | --- |
| T1 | 20.00% |
| T2 | 23.75% |
| T3 | 27.50% |
| T4 | 31.25% |
| T5 | 35.00% |

## Base stats and scaling

Level 1 starts at 31 Base ATK and 10% ATK. The table shows each breakthrough
at its level cap.

| Breakthrough | Level cap | Level ATK | Breakthrough ATK | Total Base ATK | ATK bonus |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 108 | 0 | 108 | 10% |
| 1 | 30 | 149 | 21 | 170 | 12.5% |
| 2 | 40 | 189 | 41 | 230 | 15% |
| 3 | 50 | 230 | 62 | 292 | 17.5% |
| 4 | 60 | 270 | 82 | 352 | 20% |
| 5 | 70 | 311 | 103 | 414 | 22.5% |
| 6 | 80 | 351 | 124 | 475 | 25% |

`DT_ForkItemData` binds `upgrade_pack_Fork_rank4_1` and
`Breakthrough_pack_fork_PaperPlane`. `DT_ForkUpgradeData` and
`DT_ForkBreakthroughData` select the level `AtkBase` and breakthrough
`AtkBase`/`AtkUp` modifiers in `DT_ForkModifyData`. A wearer with 600 native
Base ATK reaches 1,075 Base ATK and gains 25 percentage points of ATK at level 80.

## Client evidence

The buffs add `DamageUpNatureBase` through separate
source-tag requirements for `State.Damage.Skill` and `State.Damage.UltraSkill`.
`Cau_Fork_PaperPlane` selects the highest matching refinement buff class on the
owner and reads `buff_PaperPlane_Up` at that tier. The five buffs inherit
`Buff_Fork_Base`'s infinite duration policy and one-instance stack limit.
The serialized `buff_bogetedeliwu_CD` duration magnitude is inactive under
that policy.

Iroi's packet tags can differ from their categories. In `DT_SkillDamageData`, `GE_Damage_sheep_gun_awaken2`
and `GE_Damage_sheep_trumpet_awaken2` are Anima E packets. Their exported
asset tags inherit `State.Damage.Summon` from `GE_Oneiroi_DamageBase` without
an explicit Skill tag. Conversely, the Guang and Zhou variants of
`GE_Player_Oneiroi_SyringeAI_QTE` are Anima H packets whose
`InheritableAssetTags.CombinedTags` include both `State.Damage.QTE` and
`State.Damage.Skill.OneirSheep`. The simulator includes the two E packets
and excludes both H packets. Which source tags reach the native modifier
during damage settlement remains unverified.

## Checks and calculations

The [A0 Mint rotation](../../../../examples/clear-skies-mint-cycles.nte) includes forty intervening Normal inputs and explicit Support recovery waits. Two Skills and two paid seven-packet Bursts deliver 36 eligible hits across two dummies. Adding .20/.2375/.275/.3125/.35 to the authored .25 damage bonus gives relative factors of 1.16/1.19/1.22/1.25/1.28 at T1–T5. Normal and allied damage stay unchanged.
