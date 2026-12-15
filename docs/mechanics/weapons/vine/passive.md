# Be Happy — Huggy Vines

The frozen Global package lists Be Happy (`weapon:fork_vine`) as a blue-quality Arc in equip group four with no exclusive wearer.

## Simulator behavior

The simulator credits the wearer when a delivered hit defeats a living target, including delayed damage after a swap. It captures live Max HP at defeat and reserves the wearer's cooldown immediately, including when the wearer has full HP. Simultaneous defeats share that cooldown. If the wearer is alive, a callback at the same timestamp applies the live outgoing and incoming healing multipliers, rounds once and caps the heal at missing HP. At exactly 20 world-time seconds the wearer is eligible again. Off-field credit, full-HP reservation, exact event ordering and healing settlement are covered by `weapons.be_happy_v1` and `combat.live_healing_modifiers_v1`.

## Open questions

The static assets leave native kill-credit and healing-execution details, along with Global release availability at the frozen cutoff, unverified.

## Refinement scaling

The English tooltip says the wearer recovers HP upon defeating an enemy, at most once per cooldown. All five `DT_ForkUpgradeStarDataTable` rows order the percent-valued `buff_vine_Hp` before `buff_vine_CD` in seconds. Both curves come from `CT_ForkBuff`.

| Rank | `buff_vine_Hp` (Max HP) | `buff_vine_CD` |
| --- | ---: | ---: |
| T1 | 12% | 20 s |
| T2 | 14% | 20 s |
| T3 | 16% | 20 s |
| T4 | 18% | 20 s |
| T5 | 20% | 20 s |

## Base stats and scaling

`DT_ForkItemData` binds `upgrade_pack_Fork_rank3_3` and `Breakthrough_pack_fork_vine`. The level rows in `DT_ForkUpgradeData` and stage rows in `DT_ForkBreakthroughData` select their respective `DT_ForkModifyData` modifiers. Add the selected level's ATK and the selected stage's ATK. The stage also adds `HPMaxUp` to the wearer's Max HP bonuses.

| Stage | Level cap | Level ATK at cap | Stage ATK | Total base ATK at cap | `HPMaxUp` |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 72 | 0 | 72 | 12% |
| 1 | 30 | 99 | 14 | 113 | 15% |
| 2 | 40 | 126 | 27 | 153 | 18% |
| 3 | 50 | 153 | 41 | 194 | 21% |
| 4 | 60 | 180 | 55 | 235 | 24% |
| 5 | 70 | 207 | 68 | 275 | 27% |
| 6 | 80 | 234 | 82 | 316 | 30% |

At level 1 and stage 0 the Arc adds 21 base ATK and 12 percentage points of Max HP.

## Client evidence

The PC 1.4 build 566459 exports bind each refinement to `Buff_Fork_vine_<tier>_1`. All five assets register `BUFF_EVENT_KILL` on the wearer and apply the same self heal and cooldown effects. `Con_Fork_vine_1` checks the source for `Buff_Fork_vine_1_2`, the single-stack, non-refreshing cooldown effect with duration from `buff_vine_CD`. `Buff_Fork_vine_1_3` has an instant duration policy and calls native `MaxHPRecoverHPExecution`. Its `Cau_Fork_vine` calculator selects `buff_vine_Hp` by checking which refinement effect the owner holds. The `buff_BitterCake_CD` duration field on the instant heal has no role in the cooldown gate.

## Checks and calculations

The [shared script](../../../../examples/be-happy-defeat-cycles.nte) casts Skia's Burst at 0 and 40 seconds. Its spread, three converge bites and Normal attacks reach each living dummy. Two simultaneous defeats from the first spread produce one heal. Normal hits refill Ultimate energy between casts, and the second spread produces another heal.

The [continuing scenario test](../../../../crates/content/src/simulation/tests/be_happy_cycles.rs) projects Skia's 13,332 base HP and the Arc's 30% Max HP into 17,332 Max HP after rounding. Skia begins at 4,333 HP. The T1–T5 heal amounts are 2,080 / 2,426 / 2,773 / 3,120 / 3,466. The test attributes the two heals to targets 1 and 3 at 2.482032 and 42.482032 seconds. With the test's normalized 1,000 ATK, each Burst deals 2,902 + 3 × 699 and six Normal chains deal 6 × 2,586. A dummy starting at 25,515 HP survives with 1 HP and yields no extra heal. The [owner tests](../../../../crates/content/src/simulation/tests/be_happy.rs) exercise teammate and off-field kills, exact cooldown boundaries, full HP, live Max HP capture and healing modifiers.
