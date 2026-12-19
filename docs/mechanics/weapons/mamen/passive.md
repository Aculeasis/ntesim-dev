# Contemplative Cat

`weapon:fork_mamen` · `EItemQuality::ITEM_QUALITY_ORANGE` · `ECharacterGroupType::CHARACTER_GROUP_TYPE_FOUR`

## Simulator behavior

The executable `weapons.contemplative_cat_v1` model reads the wearer's explicit `fons` input from the equipped `fork_mamen` at damage delivery. It grants the wearer `min(10, floor(Fons / 100000))` stacks, each adding the selected refinement's Cosmos ratio to the ordinary damage-bonus zone. Zero is valid. A missing input produces a diagnostic when the passive is reached. This is a continuous stat predicate with no ICD, duration, refresh or switch reset. Other elements and other party members receive no passive damage bonus.

The authored Fons count is fixed for the whole run. Chiz's combat Grain, loans and Ultimate Energy cannot replace or mutate it. No native combat currency gain/spend or account farming is inferred for the stationary-dummy scenario. Frozen Global release applicability remains unverified; the accepted model is explicit in projection and combat provenance.

## Open questions

The native path that reads the wallet and applies or updates effect stacks remains unverified.

## Refinement scaling

Mammon's tooltip grants one Cosmos DMG stack per 100,000 Fons held, up to ten
stacks. [NTE DB tooltip](https://nte-db.pages.dev/en/forks/fork_mamen/)

See [refinement parameters](../../shared/weapon-refinement-values.md) for the tier values.

## Client evidence

The PC 1.4.0 build 566459 exports bind each refinement to its own wearer-only
`Buff_Fork_Mamen_Lv1` through `Lv5` carrier. `Buff_Fork_Mamen_Effect` adds
`DamageUpCosmosBase` and caps at ten stacks per source. Its `Cau_Fork_Mamen`
calculation checks the wearer's refinement carrier and returns that tier's
`buff_mamen_CosmosUp` per-stack ratio. The carriers and effect inherit infinite
duration, leaving the serialized `buff_haokewu_CD2` magnitude unused for timing.

The tooltip and `buff_mamen_fons` curve supply the 100,000-Fons threshold.
`CurrencySlotDataTable` identifies Fons as its own currency item.

## Checks and calculations

- The level 80 weapon contributes 512 base ATK and 44 percentage points of crit damage once through the shared build compiler. A character with 600 base ATK therefore has 1112 combined base ATK before percentage and flat bonuses.
- At 250,000 Fons, two T1 stacks alongside an authored 10% general damage bonus give `(1 + .10 + 2 * .025) / (1 + .10) = 23/22` relative damage. The continuing-cycle test checks this and the T2–T5 ratios of 58/55, 117/110, 59/55 and 119/110 on the wearer's Cosmos hits. Separate tests check exact Fons thresholds, the ten-stack cap and omitted input. [Cycle test](../../../../crates/content/src/simulation/tests/mamen_cycles.rs) · [Boundary tests](../../../../crates/content/src/simulation/tests/mamen.rs)
- The [continuing-cycle example](../../../../examples/contemplative-cat-cycles.nte) uses 250,000 authored Fons for two stacks. Chiz's two Normal chains grant 4,500 Grain, tracked separately from the account balance. [Chiz finance](../../characters/chiz/grain-and-market-source-findings.md)
