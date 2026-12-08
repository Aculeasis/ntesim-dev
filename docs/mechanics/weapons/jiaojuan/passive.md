# Shiny Days — Film - MANISH

`weapon:fork_jiaojuan` is a purple Group Two (Liquid) Arc. Its item row binds `upgrade_pack_Fork_rank4_1`, `Breakthrough_pack_fork_jiaojuan`, and `upgradestar_pack_fork_jiaojuan`.

## Progression

`DT_ForkUpgradeData`, `DT_ForkBreakthroughData`, and `DT_ForkModifyData` supply the level ATK, breakthrough ATK, and `AtkUp`. At level 1 the Arc gives 31 base ATK and 10% ATK. At level 80 with stage 6 it gives 475 base ATK and 25% ATK. [Public stat and tooltip cross-check](https://mythossian.com/games/neverness-to-everness/arcs/shiny-days)

| Stage | Level cap | Level ATK at cap | Breakthrough ATK | Total base ATK at cap | ATK bonus |
|---|---:|---:|---:|---:|---:|
| 0 | 20 | 108 | 0 | 108 | 10% |
| 1 | 30 | 149 | 21 | 170 | 12.5% |
| 2 | 40 | 189 | 41 | 230 | 15% |
| 3 | 50 | 230 | 62 | 292 | 17.5% |
| 4 | 60 | 270 | 82 | 352 | 20% |
| 5 | 70 | 311 | 103 | 414 | 22.5% |
| 6 | 80 | 351 | 124 | 475 | 25% |

## Refinement scaling

> Increases Break Intensity by <lv>{0}</>. Increases DMG by <lv>{1}</> against Broken units.

`DT_ForkUpgradeStarDataTable` binds one non-global buff per refinement, from `Buff_Fork_Quantao1` at T1 to `Buff_Fork_Quantao5` at T5. Its parameter list orders the two `CT_ForkBuff` curves.

| Rank | Break Intensity points (`buff_oulaquantao_Unbal`) | Broken DMG bonus (`buff_oulaquantao_Up`) |
|---|---:|---:|
| T1 | 48 | 10% |
| T2 | 57 | 12% |
| T3 | 66 | 14% |
| T4 | 75 | 16% |
| T5 | 84 | 18% |

## Passive behavior

The PC 1.4.0/566459 exports in `client-2026-10-16/bundle-v1/exports.zip` show that each tier inherits the infinite, one-stack-per-source `Buff_Fork_Base`. Its `Cau_Fork_quantao1_*` calculator reads the fixed refinement key for the unconditional additive `UnbalIntensityBase` modifier. The `Cau_Fork_quantao2_*` calculator reads the corresponding damage ratio for additive `DamageUpGeneralBase`. That modifier uses `Con_Fork_Quantao_1`, which requires valid source and target ability components and checks the target's `GetBalancedState() == 1`. The English tooltip identifies that target state as Broken.

The [live Break model](../../shared/content-break-model.md#live-break-hp-contributions) includes the points in `1 + total BI/300 + Break bonus` for the wearer's own Break HP contribution, including while off field. The ordinary damage calculation adds the matching ratio only for the wearer's packets against a target with an active Broken status. The packet that empties the gauge settles before the status applies. Recovery ends the status at its exclusive deadline and restores the original gauge capacity. Native settlement timing and Break units retain the shared combat-model assumptions.

## Continuing scenario

The [three-cycle script](../../../../examples/film-break-cycles.nte) exercises Edgar's Normal chains, Mint's field transitions, and one dummy starting at half of its one-point gauge. The test checks 18 Edgar chain packets, six Break contributions, three recoveries, one Mint Support packet, and five Blossoms. The source is included in native, WASM and Worker parity coverage at all five refinements.

With ATK normalized to 1,000, no crit, zero DEF and RES, and 50% general DMG, a packet with 390 base damage after Break deals `390 × (1 + 0.50 + 0.10) = 624` at T1 and `390 × (1 + 0.50 + 0.18) = 655.2` at T5. For a level-80 wearer and original capacity 1, the T1 Break contribution is `3,603 × (1 + 48/300) / 3 = 1,393.16`. T5 gives 1,537.28 and Mint's independent contribution stays 1,201.
