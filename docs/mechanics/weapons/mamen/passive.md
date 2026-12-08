# Contemplative Cat — passive

- Native identity: `weapon:fork_mamen`.
- Responsibility: this card owns the item's combat passive behavior in the frozen Global package.
- Weapon Quality: `EItemQuality::ITEM_QUALITY_ORANGE`; Group: `ECharacterGroupType::CHARACTER_GROUP_TYPE_FOUR`.

## Base stats and scaling

Level 1 starts at 33 Base ATK and 17.6% Crit DMG. `DT_ForkUpgradeData`
selects the level from `upgrade_pack_Fork_rank52_1`, and
`DT_ForkBreakthroughData` selects the terminal stage from
`Breakthrough_pack_fork_mamen`. The two `DT_ForkModifyData` rows supply the
level ATK and the breakthrough's ATK and `CritDamageBase` additions.

| Breakthrough | Level cap | Level ATK | Breakthrough ATK | Total Base ATK | Crit DMG |
|---|---:|---:|---:|---:|---:|
| 0 | 20 | 116 | 0 | 116 | 17.6% |
| 1 | 30 | 160 | 21 | 181 | 22% |
| 2 | 40 | 203 | 43 | 246 | 26.4% |
| 3 | 50 | 247 | 66 | 313 | 30.8% |
| 4 | 60 | 290 | 89 | 379 | 35.2% |
| 5 | 70 | 334 | 112 | 446 | 39.6% |
| 6 | 80 | 377 | 135 | 512 | 44% |

## Refinement scaling

Mammon's tooltip grants one Cosmos DMG stack per 100,000 Fons held, up to ten
stacks. [NTE DB tooltip](https://nte-db.pages.dev/en/forks/fork_mamen/)

Parameters across refinement ranks T1 to T5 from `DT_ForkUpgradeStarDataTable` and `CT_ForkBuff`:

| Refinement | Fons per stack (`buff_mamen_fons`) | Cosmos DMG per stack (`buff_mamen_CosmosUp`) |
|---|---:|---:|
| T1 | 100,000 | 2.5% |
| T2 | 100,000 | 3% |
| T3 | 100,000 | 3.5% |
| T4 | 100,000 | 4% |
| T5 | 100,000 | 4.5% |

## Activation and trigger mechanics

The PC 1.4.0 build 566459 exports bind each refinement to its own wearer-only
`Buff_Fork_Mamen_Lv1` through `Lv5` carrier. `Buff_Fork_Mamen_Effect` adds
`DamageUpCosmosBase` and caps at ten stacks per source. Its `Cau_Fork_Mamen`
calculation checks the wearer's refinement carrier and returns that tier's
`buff_mamen_CosmosUp` per-stack ratio. The carriers and effect inherit infinite
duration, leaving the serialized `buff_haokewu_CD2` magnitude unused for timing.

The tooltip and `buff_mamen_fons` curve supply the 100,000-Fons threshold.
`CurrencySlotDataTable` identifies Fons as its own currency item. The native
path that reads the wallet and applies or updates effect stacks remains unverified.

The executable `weapons.contemplative_cat_v1` model reads the wearer's explicit `fons` input from the equipped `fork_mamen` at damage delivery. It grants the wearer `min(10, floor(Fons / 100000))` stacks, each adding the selected refinement's Cosmos ratio to the ordinary damage-bonus zone. Zero is valid. A missing input produces a diagnostic when the passive is reached. This is a continuous stat predicate with no ICD, duration, refresh or switch reset. Other elements and other party members receive no passive damage bonus.

The authored Fons count is fixed for the whole run. Chiz's combat Grain, loans and Ultimate Energy cannot replace or mutate it. No native combat currency gain/spend or account farming is inferred for the stationary-dummy scenario. Frozen Global release applicability remains unverified; the accepted model is explicit in projection and combat provenance.

## Reference calculation

- The level 80 weapon contributes 512 base ATK and 44 percentage points of crit damage once through the shared build compiler. A character with 600 base ATK therefore has 1112 combined base ATK before percentage and flat bonuses.
- At 250,000 Fons, two T1 stacks alongside an authored 10% general damage bonus give `(1 + .10 + 2 * .025) / (1 + .10) = 23/22` relative damage. The continuing-cycle test checks this and the T2–T5 ratios of 58/55, 117/110, 59/55 and 119/110 on the wearer's Cosmos hits. Separate tests check exact Fons thresholds, the ten-stack cap and omitted input. [Cycle test](../../../../crates/content/src/simulation/tests/mamen_cycles.rs) · [Boundary tests](../../../../crates/content/src/simulation/tests/mamen.rs)
- The [continuing-cycle example](../../../../examples/contemplative-cat-cycles.nte) uses 250,000 authored Fons for two stacks. Chiz's two Normal chains grant 4,500 Grain, tracked separately from the account balance. [Chiz finance](../../characters/chiz/grain-and-market-source-findings.md)
