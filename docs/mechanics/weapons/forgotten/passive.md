# The Forgotten

`weapon:fork_wuhuakuang` · `EItemQuality::ITEM_QUALITY_PURPLE` · `ECharacterGroupType::CHARACTER_GROUP_TYPE_ONE`

## Simulator behavior

At **50% HP or higher**, the wearer gains the equipped tier's ATK% on base
ATK. Below 50%, the wearer gains DEF% on base DEF instead. The simulator
compares twice the wearer's current HP to effective Max HP at each stat
read, including after a Max HP change. The same rule applies to delayed and
off-field packets, ATK-based healing, and opt-in `before_defense` incoming
damage. Externally mitigated incoming events use their authored amount. From
1600 compiled DEF and 1000 base DEF, T1 below half raises DEF to 1800, so
1000 incoming damage from an Lv 80 dummy becomes `1000*1080/(1080+1800)` = 375.

## Open questions

The order of simultaneous HP and Max HP notifications relative to damage remains unverified.

## Refinement scaling

**Picture Frame**

> Increases ATK by `{0}` when the wearer’s HP is above 50%; increases DEF by `{1}` when HP is below 50%.

| Rank | buff_kudangao_Atk | buff_kudangao_Def |
| --- | --- | --- |
| T1 | 20.00% | 20.00% |
| T2 | 24.00% | 24.00% |
| T3 | 28.00% | 28.00% |
| T4 | 32.00% | 32.00% |
| T5 | 36.00% | 36.00% |

## Base stats and scaling

`DT_ForkItemData` binds `upgrade_pack_Fork_rank4_1` and
`Breakthrough_pack_fork_wuhuakuang`. `DT_ForkUpgradeData` and
`DT_ForkBreakthroughData` select additive `DT_ForkModifyData` rows for each
level and stage. At Lv 1, the weapon has 31 Base ATK and 10% Max HP.

| Breakthrough | Level cap | Level ATK at cap | Breakthrough ATK | Total Base ATK at cap | Max HP |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 108 | 0 | 108 | 10% |
| 1 | 30 | 149 | 21 | 170 | 12.5% |
| 2 | 40 | 189 | 41 | 230 | 15% |
| 3 | 50 | 230 | 62 | 292 | 17.5% |
| 4 | 60 | 270 | 82 | 352 | 20% |
| 5 | 70 | 311 | 103 | 414 | 22.5% |
| 6 | 80 | 351 | 124 | 475 | 25% |

## Client evidence

Each rank emits its tier's
`GameplayCue.Common.Fork.Kudangao.{tier}` cue and removes both of its child
effects on finish. `Buff_Fork_Dangao_1_{tier}` adds `AtkUp` and
`Buff_Fork_Dangao_2_{tier}` adds `DefUp`. Both children have infinite duration
and a one-stack limit per source. Their `Cau_Fork_Dangao_1` and
`Cau_Fork_Dangao_2` calculators use the wearer's active child class to select
the corresponding `CT_ForkBuff` tier value. The parent inherits infinite duration from `Buff_Fork_Base`.

The tier cues map to `GC_Buff_Fork_DanGao` and variants 1–4. Each
`ExecuteUbergraph` checks the owner on activation and listens for
`OnHPChange` and `OnHPMaxChange`. With nonzero Max HP, all five compare
`GetHP() / GetHPMax() >= 0.5` using `GreaterEqual_DoubleDouble`. The true
branch removes the DEF child and applies the ATK child. The false branch
does the reverse. The English and Chinese `buff_fork_wuhuakuang_effect`
tooltips both say “above 50%”. The simulator follows the bound comparison
because it explicitly selects the ATK child at equality.

## Checks and calculations

The [continuing script](../../../../examples/forgotten-hp-cycles.nte) pairs
A0 Haniel and Iroi. In a normalized case with 1,000 Max HP, Haniel starts
at 501 HP. Two losses of 1 HP take her to 500 and then 499. Iroi heals her
to full, a loss of 501 returns her to 499, and a second heal fills her HP.

With 1,000 base and total ATK before buffs, Haniel's Normal 1 deals
`0.419 × 1,000 × (1 + tier bonus)` at both 501 and 500 HP. This gives
**502.8 / 519.56 / 536.32 / 553.08 / 569.84** at T1–T5. At 499 HP the
same hit deals 419 at every tier.

[Iroi's Skill](../../characters/iroi/actions.md#tap-skill) grants Haniel
200 flat ATK for 20 s from Iroi's 1,000 base ATK. The high-HP T1 hit is
`0.419 × (1,000 + 200 + 200) = 586.6`. The low-HP hit in that window is
`0.419 × 1,200 = 502.8`. Recasting replaces the grant. Iroi excludes
herself from it, so each level-one heal starts at `0.943 × 1,000 = 943`
before healing modifiers and the missing-HP cap.
