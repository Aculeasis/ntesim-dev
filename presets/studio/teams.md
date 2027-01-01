# Curated team comparison assumptions

## Shared profile

Team and solo comparisons use 1,000 seeds starting at 42, random crit and 120 relative
combat seconds. Every selectable Team list script uses
[`strict=false`](../../docs/NTE_DSL.md#when-an-input-fails) and declares
`swap_delay=200ms` for explicit and implicit switches after the first press.
Characters and Arcs are level 80/80. All four purchased talents are level 8
(`talent=8`). Rust applies earned Resonance upgrades to the applicable talents. Baseline awakening counts
are A0 limited S, A1 standard S and A6 A-rank/Chiz/Zero. Individual selected
nodes are explicit in each script. A count of one does not require selecting
awakening node 1.

Use T5 Contemplative Cat (`fork_mamen`) in both team and solo builds because
the Arc and its copies are available for free, like Chiz and her copies.
Declare `fons=1000000` for ten stacks. Other S-rank Arcs use T1.
A-rank Arcs may use T1 or T5. All remaining Arcs use T1.

The common target is a level-80 stationary Boss dummy: current/max HP
1,000,000,000; DEF/base DEF 1080; all elemental resistances 20%; original ATK
1000 for Haniel's Nova extraction; initial/original Break gauge 30, Broken
duration 10 seconds and Discord reduction fraction 0.1. The dummy inherits
control immunity from `boss=true`. There are
no incoming attacks, movement, forced successful parries or Critical Dodges.
Energy starts at each character's cap. Resources and cooldowns continue
between rotation rounds. Absolute playback continues during Time Stop; the
relative duration and ordinary World timers pause under the current timer policy.

## Solo DPS

Each solo script starts with a single character and uses their own attacks,
resources and buffs for the full fight. The score measures personal damage
against the shared boss. It does not measure a support's contribution to a party.
Rank [male Zero](solo-zero.nte) and [female Zero](solo-zero-female.nte) separately
because their [hits and timing](../../docs/mechanics/characters/zero/action-damage.md) differ.

Compare compatible Arcs, including other characters' signatures, with one
cartridge at a time. Evaluate both two and four pieces. For two pieces, use
`plan-console --count 2` to free the other two shape requirements for
specialization. Do not combine two sets. Recheck the rotation after changing
equipment, especially if Ultimate availability changes.

Choose the main and individual rolls within the [same budget](#console-substats).
For `recipe=custom`, omit the planner's `--recipe` option and add the rolls
listed in the script's allocation comment. Compare finalists on common seeds.
The ranking describes the selected builds and rotations without claiming a
global optimum.

## Console substats

Use [`plan-console`](../../docs/RUNBOOK.md#console-planning) with the character
and cartridge slugs from the script. For `--main`, take the stat name before
the colon and omit any trailing `%`. For example, Haniel's
`recipe=support; main=atk%:.375` in [Aurelia Nova](aurelia-nova.nte) maps to
`plan-console haniel speedyhedgehog --recipe support --main atk`.

The planner fits the requested shapes, maximizes matching modules for
the character and prefers Type II modules to break ties.
All 20 cells contribute 420 flat ATK and 5600 HP in total.
The simulator applies character, Arc and declared set stats separately.

Each module contributes **two useful substats** and the S cartridge contributes
**three**. The total is `3 + 2 × module count`, with no cap. Module size
determines each line's value. Script comments list the allocation and any
substitutions. The table gives comparison values. It does not establish
which rolls can occur together in the game.

| One useful line | S cartridge | Type II | Type III | Type IV |
| --- | ---: | ---: | ---: | ---: |
| HP | 1000 | 200 | 300 | 400 |
| HP or ATK percentage | 12.5% | 2.5% | 3.75% | 5% |
| Flat ATK or DEF | 80 | 16 | 24 | 32 |
| DEF percentage | 17.5% | 3.5% | 5.25% | 7.5% |
| Crit Rate | 10% | 2% | 3% | 4% |
| Crit DMG | 20% | 4% | 6% | 8% |
| General damage | 10% | 2% | 3% | 4% |
| Cycle or Break Intensity | 60 | 12 | 18 | 24 |

### Comparison recipes

Each module gets both stats in its recipe. For these five recipes, the
value of each module roll scales with its cell count. A full board covers
20 cells, so the substat totals below hold for any mix of sizes before
substitutions. For example, `crit` gives 10% CR on the cartridge plus
`2 × 2% + 4 × 3% + 1 × 4% = 20%` on a board of two II, four III and one IV.

| Recipe | S cartridge | Each module | Total substat additions |
| --- | --- | --- | --- |
| `crit` | CR, CD, general damage | CR, CD | CR 30%, CD 60%, damage 10% |
| `support` | ATK%, CR, general damage | ATK%, CR | ATK 37.5%, CR 30%, damage 10% |
| `ci` | CI, CR, general damage | CI, ATK% | CI 180, ATK 25%, CR 10%, damage 10% |
| `bi` | BI, CR, general damage | BI, ATK% | BI 180, ATK 25%, CR 10%, damage 10% |
| `hp-bi` | BI, CR, general damage | BI, HP% | BI 180, HP 25%, CR 10%, damage 10% |

The cartridge main adds a separate stat such as CD 60%, CR 30%, ATK 37.5%,
DEF 52.5%, an elemental bonus of 37.5%, or CI/BI 180. These level-20 orange
main values come from the frozen `CT_EquipmentBaseAttribute` source. The chosen
main and recipe appear beside every character declaration. Specialization,
mains and automatic set bonuses do not consume useful lines.

### Console specialization

Each matching module grants its character's bonus. In the client table
`DT_CharacterEquipmentSlotsData`, `OwnerGridCount` identifies the module type
and `ModifyPropID` selects the row in `DT_EquipmentModifySlotsEffect`.
Multiply that row's `ModifyData` value by the number of matching modules and
include the result once in [`add stats`](../../docs/NTE_DSL.md#additional-stats).

| Characters | Matching type | Per module |
| --- | --- | --- |
| Jiuyuan, Nanally | II | 6% CR |
| Fadia | II | 6% HP |
| Nitsa | II | 7.5% ATK |
| Baicang, Mint | III | 7.5% CR |
| Blackbird, Elyms, Exe, Linko | III | 8% CR |
| Chaos, Shinku, Zankou | III | 16% CD |
| Akane Rin, Aurelia, Haniel, Hathor, Iroi, Skia, Zero | III | 10% ATK |
| Adler | III | 12% DEF |
| Edgar | III | 10% HP |
| Daffodill, Lacrimosa | III | 10% Chaos DMG |
| Chiz, Hotori | III | 10% Cosmos DMG |
| Sakiri | III | 9% Incantation DMG |

For [Elyms](shinku-elyms.nte), `EquipmentSlots_elyms` selects
`SlotsEffect_elyms`. The `crit` recipe and four Type III modules give
`cr%=0.62` from `0.30 + 4 × 0.08`.

In [Akane Stain](akane-stain.nte) and [Akane Sakiri](akane-sakiri.nte),
Elyms wears Speedy Hedgehog with six Type III modules. The default `crit`
recipe would bring her static CR to 107%. Keep the CD main and replace CR
with general damage on three Type III modules. This trades 9 percentage
points of CR for 9% general damage, leaving 98% CR including her character
and Arc.

The script's `add stats` is the sum of the chosen recipe, cartridge main,
module main contributions and explicit specialization. For example, a
[Cycle-built Zero](nanally-blossom.nte) with Speedy Hedgehog has one Type II
and six Type III modules. His CI is `60 + 12 + 6 × 18 + 180 = 360`. His ATK
percentage is `0.025 + 6 × 0.0375 + 6 × 0.1 = 0.85`. Rust then adds his
character/Arc/set values once. Flat `ci`/`bi` are intensity points, not damage
percentages.

### Four-piece module requirements

`DT_EquipmentSuitData.SuitGeometryCondition` lists the four required shapes.
The table omits the `EquipmentGeometry_` prefix and groups shapes by their cell
count in `DT_EquipmentShapeFeatureData`. Both `Z3` and `Z4` occupy four cells.

| Cartridge | Type II | Type III | Type IV |
| --- | --- | --- | --- |
| Diabolos | Shu2 | ZhiJiao2, ZhiJiao4 | Hen4 |
| Fireflies and the Forest | Hen2 | Shu3, ZhiJiao1 | Z4 |
| Devil's Blood: Curse | Shu2 | Shu3, ZhiJiao2 | Z4 |
| Crimson: Twin Butterflies | Shu2 | Hen3, ZhiJiao4 | Z3 |
| Street Boxer | Hen2 | Hen3, ZhiJiao3 | Z3 |
| Lost Radiance | Hen2 | ZhiJiao1, ZhiJiao3 | Shu4 |
| Kingdom's Guard | — | Hen3, Shu3, ZhiJiao3, ZhiJiao4 | — |
| Shadow Creed | Hen2, Shu2 | — | Hen4, Z4 |
| Thea's Night Tavern | — | Hen3, Shu3, ZhiJiao1, ZhiJiao2 | — |
| Tiny Big Adventure | Hen2, Shu2 | — | Hen4, Z3 |
| Speedy Hedgehog | — | ZhiJiao1, ZhiJiao2, ZhiJiao3, ZhiJiao4 | — |
| Quiet Manor | Hen2, Shu2 | — | Shu4, Z4 |

Shadow Creed, Tiny Big Adventure and Quiet Manor require two Type IV modules.
Each cartridge leaves eight cells for additional modules. The planner uses
four more II for Type II specialization or two III and one II for Type III
specialization. It allows [repeated shapes](../../docs/mechanics/shared/equipment-builds.md#planning-a-console).

Repeated personal sets are intentional. Fireflies stacks, Diabolos's Chaos
resistance ignore, Lost Radiance's DEF ignore and Shadow Creed's ATK belong to
their wearer. Two Diabolos damage dealers do not duplicate a shared party buff.
Speedy Hedgehog supplies the shared ATK effect and has one assigned owner in each party.

## Writing Team list rotations

Write a rotation a skilled player can learn and repeat. Keep the swap order
predictable. Prefer a fixed opener followed by one repeating loop or alternating
loops. Allow local decisions such as filling Cycle with Normals or using an
Ultimate every other round. Keep extra branches only where the team needs them.

### Player cues and timing

- **On field** — use Skill and Ultimate readiness, cooldowns, energy, Cycle,
  visible stacks and form timers. Gauge thresholds can approximate practiced inputs.
- **Off field** — prefer a planned swap, then check the incoming character's
  Skill. Use Cycle, QTE and Ultimate indicators when needed. Assume the Ultimate
  indicator means enough energy and no cooldown. Use other resources sparingly
  and only when visible. Never read or predict hidden cooldowns or resource values.
- **Timing** — never schedule inputs by the simulation clock or hidden timers.
  Avoid precisely timed swaps. Fill gaps with Normals when useful or take one
  deliberate pause. Skip micro-wait loops such as `wait(20ms)`. Waiting for a
  visible cooldown or stack count is fine. Shinku can check Menacing Gaze every
  100 ms until six stacks because attacking interrupts buildup.

### From DPS search to a playable script

1. Use the full DSL to find the best rotation you can for the same builds.
2. Run [`flatten-script --compact`](../../docs/RUNBOOK.md#concrete-rotation-scripts)
   on several seeds. Compare visits and turn recurring sequences into loops.
3. Compare mean DPS on matching seeds under the [shared profile](#shared-profile).
   Aim as high as possible, ideally within 5% of the best result found. Treat
   this as a team-specific guideline. Check that small input delays and longer
   fights preserve the rotation. Avoid special finishers tied to the cutoff.

## Composition and rotation choices

The [manifest](index.json) selects the default and available team and solo scripts. Read the corresponding script for the roster, selected nodes, equipment and inputs. Keep each script's allocation comments beside its build. For [saved scores and refresh](../../docs/DEVELOPMENT.md#studio-team-list-generation), use the recorded source and engine identities. Editing a script does not refresh its score.

- [Nitsa with Hotori](nitsa-hotori.nte) spends one awakening on Hotori's node `[5]` for [All-Seeing](../../docs/mechanics/characters/hotori/time-stop-resource-and-cooldown.md#passives-awakenings-and-resonance) against the single boss.
- [Zankou Insight](zankou-insight.nte) and [Zankou Blackbird](zankou-blackbird.nte) invest in Daffodill nodes `[3,4,5]` for Insight and Sakiri `[4]` for the extra ATK carrier. The three selected nodes cost three awakenings. [Break](zankou-break.nte) instead buys Zankou `[5]` and Daffodill `[3,5]` for their Break interactions.
- In Insight, earn Phantom Step returns and Black Tome readiness through real entries. Preserve the uninterrupted Illusion window through enhanced Soulcross and use the earned free Inferno before its deadline. Refresh supports at lawful boundaries through the end, even when the last action will be clipped. In Blackbird, avoid empty Daffodill entries immediately before the handoff.

## Model limits

These are scenario comparisons under the [owner models](../../docs/mechanics/README.md). With no incoming attacks, exclude successful counters, dodges and parry finishers. Paid Phantom Step returns can still occur. Support reactions require a full outgoing Cycle pool. Zankou's finite clocks, spread and armor model and the incomplete Shinku Rage sequence limit comparisons. Earlier [pilot measurements](../../reviews/team-curation/historical-pilots.md) explain build choices and use their original conditions.
