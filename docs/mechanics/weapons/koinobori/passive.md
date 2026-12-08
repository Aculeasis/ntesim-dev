# A Time Will Come — passive

- Native identity: `weapon:fork_koinobori`.
- Responsibility: this card owns the item's combat passive behavior in the frozen Global package.
- Weapon Quality: `EItemQuality::ITEM_QUALITY_PURPLE`; Group: `ECharacterGroupType::CHARACTER_GROUP_TYPE_FIVE`.

## Base stats and scaling

The Arc adds its level's `Fork_rank4_1_lv*` ATK and the selected
`fork_koinobori_rank4_stage*` ATK to character base ATK. The breakthrough
also adds `CritBase` as Crit Rate. The bindings come from `DT_ForkItemData`,
`DT_ForkUpgradeData`, `DT_ForkBreakthroughData` and `DT_ForkModifyData`.
Level 1 at stage 0 grants 31 ATK and 8% Crit Rate.

| Breakthrough | Level cap | Level ATK at cap | Breakthrough ATK | Total Arc ATK at cap | Crit Rate |
|---|---:|---:|---:|---:|---:|
| 0 | 20 | 108 | 0 | 108 | 8% |
| 1 | 30 | 149 | 21 | 170 | 10% |
| 2 | 40 | 189 | 41 | 230 | 12% |
| 3 | 50 | 230 | 62 | 292 | 14% |
| 4 | 60 | 270 | 82 | 352 | 16% |
| 5 | 70 | 311 | 103 | 414 | 18% |
| 6 | 80 | 351 | 124 | 475 | 20% |

## Refinement scaling

**Passive Name**: Tidal Ascension

> Grants the wearer <lv>{0}</> ATK, <lv>{1}</> DEF, and <lv>{2}</> HP when the team has at least <lv>3</> different Esper Types.

Parameters across refinement ranks T1 to T5 from `DT_ForkUpgradeStarDataTable` and `CT_ForkBuff`:

| Rank | buff_koinobori_AtkUp | buff_koinobori_DefUp | buff_koinobori_HpMaxUp |
|---|---|---|---|
| T1 | 10.00% | 10.00% | 10.00% |
| T2 | 12.00% | 12.00% | 12.00% |
| T3 | 14.00% | 14.00% | 14.00% |
| T4 | 16.00% | 16.00% | 16.00% |
| T5 | 18.00% | 18.00% | 18.00% |

## Activation and trigger mechanics

The PC 1.4.0 build 566459 client exports link each refinement to its own
`Buff_Fork_Koinobori_Lv1` through `Lv5` carrier. Each carrier declares the
`GameplayCue.Common.Fork.koinobori` cue and removes `Buff_Fork_Koinobori_Effect`
from the wearer on finish. The effect adds `AtkUp`, `DefUp` and `HPMaxUp` in
one stack per source. Its three `Cau_Fork_Koinobori_*` calculations read the
wearer's carrier and evaluate the matching `CT_ForkBuff` curves above.
Both the carriers and the effect inherit an infinite duration policy, leaving
the serialized 20-second `buff_haokewu_CD2` magnitude unused for timing.
The tooltip supplies the three-type threshold. Native effect application and
the treatment of defeated party members remain unverified.

`weapons.koinobori_v2` grants the wearer the three frozen stat percentages when the **deployed party composition** contains at least three distinct Esper types. Count distinct types, not members; duplicates do not help. Composition remains authored when an ally is defeated. Field switching neither transfers the bonuses nor creates stacks, clocks or resets.

- ATK% scales native base ATK and is available to damage and source healing queries.
- DEF% scales native base DEF and is available to damage, Adler Blessing's existing admission snapshot, and its separate live A4 overflow mitigation. It sums with other percentages and precedes flat DEF. It never applies a damage/crit/target multiplier to a shield.
- MaxHP% settles once in build projection against native base HP. Preserve authored current HP unless the existing full-HP build rule fills the new capacity. Runtime consumers must not add this already compiled HP bonus again.

The new DEF source reader shares the same gear percentage used by damage and the existing pure DEF formula; the prior shield paths had omitted this equipment contribution. Living-source timed buffs remain queried by the owner at its existing snapshot/depletion boundary. Shield state is not resnapshotted on switching. Other Adler party-interception/lifecycle branches retain the [owner card's limits](../../characters/adler/action-damage.md).

## Complete implementation handoff

[The public three-element source](../../../../examples/koinobori-shield-cycles.nte) admits two native Adler Skills and Normal chains separated by Mint field ownership. It preserves continuing HP, energy, periodic damage and cooldowns. Rust checks all five refinements, a legal two-type party, an off-field defeated ally, base-versus-compiled DEF, shield snapshots and actual A4 overflow. Native/WASM/actual Worker compare the source and supplemental explicit incoming-damage API fixtures, complete reports, aggregation and replay. The API fixtures use the existing declared incoming-damage model; no enemy damage or mitigation is inferred.

The Skill level 1 fixture uses 1,000 base DEF and Adler's B4 +20% base DEF.
T1 gives 1,300 DEF, 2,040 Blessing capacity (`1000 + 0.8 × 1300`) and a 650 A4
cap. T5 gives 1,380 DEF, 2,104 Blessing capacity and a 690 A4 cap. At T1, a
3,000-damage hit costs 960 HP without A4 or 310 HP with A4. A two-type team
has 1,960 shield capacity and a 600 A4 cap. With an additional 50% DEF and
100 flat DEF, the T1 fixture gives `1000 × (1 + 0.20 + 0.50 + 0.10) + 100 = 1900`
DEF and a 2,520 shield. An existing 1,000 Max HP with 800 native base HP
becomes 1,080 at T1 and 1,144 at T5.

Level80 weapon475 base ATK and secondary Crit Rate20% remain compiled stats; authors do not enter them again as console stats. The deployed-party predicate and existing Adler clocks are explicit models, not full native-kit certification or a statement about Global release availability.
