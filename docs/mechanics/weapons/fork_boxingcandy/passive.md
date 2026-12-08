# Fluff of Fortitude — passive

Native identity `weapon:fork_BoxingCandy`. The frozen Global item row is Orange,
Group THREE (Plasma), with no character exclusivity. Global 1.4 Circle Bounty
offered it in Arc-light Trove II. [Official patch notes](https://nte.perfectworld.com/en/article/news/gamenews/20260929/264409.html)

## Base stats and scaling

`DT_ForkUpgradeData` binds levels to `Fork_rank52_1` and
`DT_ForkBreakthroughData` binds stages to `fork_BoxingCandy_rank5` modifiers in
`DT_ForkModifyData`. Lv 1 starts at 33 ATK and 11% ATK. The table shows each
stage at its level cap.

| Stage | Cap | Level ATK | Stage ATK | Total base ATK | ATK% |
|---:|---:|---:|---:|---:|---:|
| 0 | 20 | 116 | 0 | 116 | 11.00% |
| 1 | 30 | 160 | 21 | 181 | 13.75% |
| 2 | 40 | 203 | 43 | 246 | 16.50% |
| 3 | 50 | 247 | 66 | 313 | 19.25% |
| 4 | 60 | 290 | 89 | 379 | 22.00% |
| 5 | 70 | 334 | 112 | 446 | 24.75% |
| 6 | 80 | 377 | 135 | 512 | 27.50% |

## Refinement scaling

**Jawbreaker's Candy**

> Increases the wearer's DMG by <lv>{0}</>. Increases this effect to <lv>{1}</> against enemies with HP below 50%.

`DT_ForkUpgradeStarDataTable` binds `Buff_Fork_BoxingCandy_Lv1` through `Lv5`
and the two percentage curves in `CT_ForkBuff`.

| Rank | Ordinary DMG (`buff_BoxingCandy_Up`) | DMG below 50% HP (`buff_BoxingCandy_Up2`) |
|---|---|---|
| T1 | 22.00% | 28.00% |
| T2 | 26.00% | 34.00% |
| T3 | 30.00% | 40.00% |
| T4 | 34.00% | 46.00% |
| T5 | 38.00% | 52.00% |

## Activation and trigger mechanics

All five PC_140 / logic 566459 buff assets have two conditional additive
`DamageUpGeneralBase` modifiers. `Con_Fork_BoxingCandy_0` reads the target's
current and maximum HP and admits the ordinary branch at 50% or above.
`Con_Fork_BoxingCandy_1` admits the enhanced branch strictly below 50%.
`Cau_Fork_BoxingCandy_1` and `_2` evaluate the respective curve at the rank of
the refinement buff on the owner.

In `weapons.boxing_candy_v1`, every wearer-owned hit samples each recipient's
live HP immediately before damage, including off-field delivery. The selected
ratio adds once to other bonuses in the damage bonus zone. The exported
conditions establish the target, threshold and exclusive branches. Native
dispatch timing and off-field attribution remain modeled.

The [continuing source](../../../../examples/boxing-candy-hp-cycles.nte)
uses legal A0 Nanally/Mint builds and two ordinary chains separated by a
switch. Rust sets the primary target to 500,000 of 1,000,000 HP and leaves the
secondary full. With 1,000 ATK and 25% general bonus, the first Normal 1 hit
uses the ordinary ratio on both targets. At T1, 0.296 × 1,000 × (1 + 0.25 +
0.22) gives 435.12 damage. Later primary packets use the enhanced ratio while
the secondary stays above 50%. The test checks every packet at all five ranks,
including all seven Normal 4 pulses and the second chain, with 29 receipts per
target. Additional Rust tests cover a threshold-crossing hit, off-field
delivery, invalid ratios and source units. Native, WASM and Worker parity
fixtures cover full-HP and exact-half starts at all five ranks.
