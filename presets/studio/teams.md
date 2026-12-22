# Curated team comparison assumptions

## Shared profile

New teams use 1,000 seeds starting at 42, random crit and 120 relative
combat seconds. Every selectable Team list script uses
[`strict=false`](../../docs/NTE_DSL.md#when-an-input-fails) and declares
`swap_delay=200ms` for explicit and implicit switches after the first press.
Characters and Arcs are level 80/80. Purchased Normal, Skill and Burst levels are 8/8/8.
Every Team list character declares
`qte=8`. Rust applies earned Resonance upgrades to the applicable talents. Baseline awakening counts
are A0 limited S, A1 standard S and A6 A-rank/Chiz/Zero. Individual selected
nodes are explicit in each script. Arcs use T1 unless an entry declares an
exception. A count of one does not require selecting awakening node 1.

The common target is a level-80 stationary Boss dummy: current/max HP
1,000,000,000; DEF/base DEF 1080; all elemental resistances 20%; original ATK
1000 for Haniel's Nova extraction; initial/original Break gauge 30, Broken
duration 10 seconds and Discord reduction fraction 0.1. The dummy inherits
control immunity from `boss=true`. There are
no incoming attacks, movement, forced successful parries or Critical Dodges.
Standard teams that equip Contemplative Cat declare `fons=1000000` on `fork_mamen` for ten stacks.
Energy starts at each character's cap. Resources and cooldowns continue
between rotation rounds. Absolute playback continues during Time Stop; the
relative duration and ordinary World timers pause under the current timer policy.

S5 remains a separate historical control outside the Team list. Its duplicate support
sets, missing Arcs and different HP assumptions are intentionally preserved;
its score is the outcome of its own script. Its rotation uses actual switch
reaction readiness and the ensuing owner recovery.

## Fifteen useful lines

The historical comparison convention specifies fifteen useful substat lines **per character**, across the whole console. The [Mint reference](../../docs/mechanics/characters/mint/build-candidate-context.md)
retains that budget. Values below recover the historical published-value
hypothesis from the earlier equipment substat table.
They are comparison inputs, not a certification of native roll-pool legality.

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

Use the same authored contribution convention throughout: one S cartridge,
two Type II, four Type III and one Type IV equivalent. Their module main
contributions sum to flat ATK 420 and HP 5600. This twenty-cell-equivalent
budget names stat categories only; the simulator neither packs a layout nor
proves its obtainability. Per-character specialization is included explicitly
from the frozen `DT_CharacterEquipmentSlotsData`/`DT_EquipmentModifySlotsEffect`
source values: two matching Type II or four matching Type III contributions.
Character, Arc and declared set stats remain automatic and are excluded from
these authored additions.

| Recipe | Cartridge's three lines | Each of four Type III | Type IV | The two Type II | Total substat additions |
| --- | --- | --- | --- | --- | --- |
| `crit` | CR, CD, general damage | CR, CD | CR, CD | CR / CD | CR 28%, CD 56%, damage 10% |
| `support` | ATK%, CR, general damage | ATK%, CR | ATK%, CR | ATK% / CR | ATK 35%, CR 28%, damage 10% |
| `ci` | CI, CR, general damage | CI, ATK% | CI, ATK% | CI / ATK% | CI 168, ATK 22.5%, CR 10%, damage 10% |
| `bi` | BI, CR, general damage | BI, ATK% | BI, ATK% | BI / ATK% | BI 168, ATK 22.5%, CR 10%, damage 10% |
| `hp-bi` | BI, CR, general damage | BI, HP% | BI, HP% | BI / HP% | BI 168, HP 22.5%, CR 10%, damage 10% |

Every row allocates `3 + 4*2 + 2 + 1 + 1 = 15` lines. A cartridge main is
additional to those lines: CD 60%, CR 30%, ATK 37.5%, DEF 52.5%, an elemental
bonus 37.5%, or CI/BI 180. These level-20 orange main values come from the
frozen `CT_EquipmentBaseAttribute` source. The chosen main and recipe appear
beside every character declaration. Specialization, mains and automatic set
bonuses do not consume or duplicate the fifteen useful lines.

The script's `add stats` is the sum of the chosen recipe, cartridge main,
module main contributions and explicit specialization. For example, a
Cycle-built Zero has authored CI `168+180=348`, ATK `420`, HP `5600`, CR `0.1`,
general damage `0.1` and ATK percentage `0.225+4*0.1=0.625`. Rust then adds his
character/Arc/set values once. Flat `ci`/`bi` are intensity points, not damage
percentages.

Repeated personal sets are intentional: Fireflies stacks, Diabolos's Chaos
resistance ignore, Lost Radiance's DEF ignore and Shadow Creed's ATK belong to
their wearer. Two Diabolos damage dealers do not duplicate a shared party buff.
Speedy Hedgehog supplies the shared ATK effect and has one assigned owner.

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

The [manifest](index.json) selects the default and available teams. Read the corresponding script for the roster, selected nodes, equipment and inputs. Keep each script's allocation comments beside its build. Preserve the separate S5 control. For [saved scores and refresh](../../docs/DEVELOPMENT.md#studio-team-list-generation), use the recorded source and engine identities. Editing a script does not refresh its score.

- [Zankou Insight](zankou-insight.nte) and [Zankou Blackbird](zankou-blackbird.nte) invest in Daffodill nodes `[3,4,5]` for Insight and Sakiri `[4]` for the extra ATK carrier. The three selected nodes cost three awakenings. [Break](zankou-break.nte) instead buys Zankou `[5]` and Daffodill `[3,5]` for their Break interactions.
- In Insight, earn Phantom Step returns and Black Tome readiness through real entries. Preserve the uninterrupted Illusion window through enhanced Soulcross and use the earned free Inferno before its deadline. Refresh supports at lawful boundaries through the end, even when the last action will be clipped. In Blackbird, avoid empty Daffodill entries immediately before the handoff.
- [Shinku Charge](shinku-elyms.nte) and [Akane Stain](akane-stain.nte) assume the standard level-80 offensive specialization (+40% ATK) for Elyms because her slot-table row was unavailable. Akane Rin's `EquipmentSlots_akane` and `SlotsEffect_akane` confirm the Type III bonus for Akane herself.

## Model limits

These are scenario comparisons under the [owner models](../../docs/mechanics/README.md). With no incoming attacks, exclude successful counters, dodges and parry finishers. Paid Phantom Step returns can still occur. Support reactions require a full outgoing Cycle pool. Zankou's finite clocks, spread and armor model and the incomplete Shinku Rage sequence limit comparisons. Earlier [pilot measurements](../../reviews/team-curation/historical-pilots.md) explain build choices and use their original conditions.
