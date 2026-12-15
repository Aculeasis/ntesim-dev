# The Good, The Bad, The Bitter

`weapon:fork_BitterCake` · `EItemQuality::ITEM_QUALITY_PURPLE` · `ECharacterGroupType::CHARACTER_GROUP_TYPE_FIVE`

## Simulator behavior

The simulator's `weapons.bittercake_damage_event_v1` opens the wearer-only
window after positive HP loss settles, including on an off-field wearer or
a fatal hit. Activation starts the 20 s cooldown. Switching preserves both
deadlines, and the 10 s DEF window expires before equal-time events. The passive
adds its percentage of base DEF alongside other DEF percentages and flat DEF. The
[incoming damage harness](../../shared/incoming-damage-harness.md) settles the
triggering event before this grant. A later event explicitly configured for
incoming DEF mitigation can sample the live bonus.

## Open questions

The asset data leaves native shielded-hit eligibility, defeat handling, the timing of the DEF sample for the triggering hit, and the circumstances of `BUFF_EVENT_FINISH` unresolved.

## Refinement scaling

**Bittercake**

> Increases wearer's DEF by `{0}` for `{1}`s when taking damage. Triggers at most once every `{2}`s.

`DT_ForkUpgradeStarDataTable` binds these parameters to the `CT_ForkBuff` curves.

| Rank | `buff_BitterCake_DefUp` | `buff_BitterCake_CD` (s) | `buff_BitterCake_CD2` (s) |
| --- | ---: | ---: | ---: |
| T1 | 26% | 10 | 20 |
| T2 | 31% | 10 | 20 |
| T3 | 36% | 10 | 20 |
| T4 | 41% | 10 | 20 |
| T5 | 46% | 10 | 20 |

## Base stats and scaling

`DT_ForkItemData`, `DT_ForkUpgradeData` and `DT_ForkBreakthroughData` select
the `Fork_rank4_1_lv*` and `fork_BitterCake_rank4_stage*` modifiers in
`DT_ForkModifyData`. The level and selected breakthrough each add `AtkBase`
to character base ATK. The breakthrough adds `HPMaxUp` to the HP-percent
zone. Level 1 at stage 0 grants 31 ATK and 10% HP.

| Breakthrough | Level cap | Level ATK at cap | Breakthrough ATK | Total Arc ATK at cap | HPMaxUp |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 108 | 0 | 108 | 10% |
| 1 | 30 | 149 | 21 | 170 | 12.5% |
| 2 | 40 | 189 | 41 | 230 | 15% |
| 3 | 50 | 230 | 62 | 292 | 17.5% |
| 4 | 60 | 270 | 82 | 352 | 20% |
| 5 | 70 | 311 | 103 | 414 | 22.5% |
| 6 | 80 | 351 | 124 | 475 | 25% |

## Client evidence

`Buff_Fork_BitterCake_1_1` through `Buff_Fork_BitterCake_5_1` apply wearer effects on
`BUFF_EVENT_BESKILL_HIT_BEFORE_CALC`. `Con_Fork_BitterCake_1` checks for the
absence of cooldown effect `Buff_Fork_BitterCake_1_2`. That effect lasts 20 s.
`Buff_Fork_BitterCake_1_3` adds `DefUp` for 10 s, with `Cau_Fork_BitterCake`
selecting the curve value using the wearer's tier effect. Both timed effects
have a one-stack cap and never refresh through stacking. The tier effect
removes the DEF effect on `BUFF_EVENT_FINISH`.

The English
`buff_fork_BitterCake_effect` says “when taking damage” and the Chinese
text says “when attacked” (受到攻击时). The event name suggests an earlier
check than the simulator uses. Neither the name nor the wording establishes
whether a fully absorbed attack qualifies or when the incoming calculation
samples DEF. The simulator retains the settled HP loss rule.

## Checks and calculations

The [continuing Adler/Iroi script](../../../../examples/bittercake-defense-cycles.nte)
casts three native Skills between swaps without resetting state. Its
[Rust oracle](../../../../crates/content/src/simulation/tests/bittercake_cycles.rs)
uses 1,000 base DEF, 240 flat DEF and 200 DEF from Righteous Heart. Through
T1–T5 the active-window DEF is 1,700/1,750/1,800/1,850/1,900, the level-one
Skill deals 1,190/1,225/1,260/1,295/1,330, and Blessing absorbs
2,360/2,400/2,440/2,480/2,520. With the Arc window expired, those values are
1,440 DEF, 1,008 damage and 2,152 shield. Losses at 0 s and 20 s open the
windows, the 19 s loss is on cooldown, and a fully absorbed hit at 45 s
leaves the ready proc unused. Focused cases cover exact expiry and cooldown,
equal-time event ordering, off-field and fatal loss, and source units.
