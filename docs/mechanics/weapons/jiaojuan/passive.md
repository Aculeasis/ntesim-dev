# Shiny Days — Film - MANISH

`weapon:fork_jiaojuan` is a purple Group Two (Liquid) Arc. Its item row binds `upgrade_pack_Fork_rank4_1`, `Breakthrough_pack_fork_jiaojuan`, and `upgradestar_pack_fork_jiaojuan`.

## Simulator behavior

The [live Break model](../../shared/content-break-model.md#live-break-hp-contributions) includes the weapon’s Break Intensity points in `1 + total BI/300 + Break bonus` for the wearer's own Break HP contribution, including while off field. The ordinary damage calculation adds the matching ratio only for the wearer's packets against a target with an active Broken status. The packet that empties the gauge settles before the status applies. Recovery ends the status at its exclusive deadline and restores the original gauge capacity.

## Timing assumptions

Native settlement timing and Break units retain the shared combat-model assumptions.

## Refinement scaling

> Increases Break Intensity by `{0}`. Increases DMG by `{1}` against Broken units.

`DT_ForkUpgradeStarDataTable` binds one non-global buff per refinement, from `Buff_Fork_Quantao1` at T1 to `Buff_Fork_Quantao5` at T5. Its parameter list orders the two `CT_ForkBuff` curves.

See [refinement parameters](../../shared/weapon-refinement-values.md) for the tier values.

## Build notes

[Public stat and tooltip cross-check](https://mythossian.com/games/neverness-to-everness/arcs/shiny-days)

## Client evidence

The PC 1.4.0/566459 exports in `client-2026-10-16/bundle-v1/exports.zip` show that each tier inherits the infinite, one-stack-per-source `Buff_Fork_Base`. Its `Cau_Fork_quantao1_*` calculator reads the fixed refinement key for the unconditional additive `UnbalIntensityBase` modifier. The `Cau_Fork_quantao2_*` calculator reads the corresponding damage ratio for additive `DamageUpGeneralBase`. That modifier uses `Con_Fork_Quantao_1`, which requires valid source and target ability components and checks the target's `GetBalancedState() == 1`. The English tooltip identifies that target state as Broken.

## Checks and calculations

The [three-cycle script](../../../../examples/film-break-cycles.nte) exercises Edgar's Normal chains, Mint's field transitions, and one dummy starting at half of its one-point gauge.

With ATK normalized to 1,000, no crit, zero DEF and RES, and 50% general DMG, a packet with 390 base damage after Break deals `390 × (1 + 0.50 + 0.10) = 624` at T1 and `390 × (1 + 0.50 + 0.18) = 655.2` at T5. For a level-80 wearer and original capacity 1, the T1 Break contribution is `3,603 × (1 + 48/300) / 3 = 1,393.16`. T5 gives 1,537.28 and Mint's independent contribution stays 1,201.
