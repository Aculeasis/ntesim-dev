# Clear Skies

`weapon:fork_PaperPlane` is a Purple, Group Two Arc in the frozen Global tables.

## Simulator behavior

`weapons.paper_plane_v1` uses each delivered packet's Anima (`NATURE`) element
and E/Q damage source category as the eligibility check. The exported E/Q
packets for Mint and Iroi carry the corresponding damage tags. Their category-H
Support packets carry `State.Damage.QTE`. Category is a proxy for the native tags.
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

The October PC 1.4 buff assets add `DamageUpNatureBase` through separate
source-tag requirements for `State.Damage.Skill` and `State.Damage.UltraSkill`.
`Cau_Fork_PaperPlane` selects the highest matching refinement buff class on the
owner and reads `buff_PaperPlane_Up` at that tier. The five buffs inherit
`Buff_Fork_Base`'s infinite duration policy and one-instance stack limit.
The serialized `buff_bogetedeliwu_CD` duration magnitude is inactive under
that policy.

## Checks and calculations

The [shared Mint script](../../../../examples/clear-skies-mint-cycles.nte)
retains legal A0 builds, two paid Bursts, forty intervening Normal inputs and
explicit Support recovery waits. Its two Skills and two seven-packet Bursts
deliver 36 eligible hits across two anonymous dummies. Rust independently
checks T1–T5 bonuses of .20/.2375/.275/.3125/.35 added to the authored .25
damage bonus: the relative factors are 1.16/1.19/1.22/1.25/1.28, with every
Normal and allied packet unchanged. Earlier tests retain wrong-element,
unknown-category and off-field delivery boundaries. Native/WASM/actual Worker
compare source compilation, reports, aggregation and replay at every rank.
The Mint timing model remains scoped to its documented branches.
