# Curated team comparison assumptions

## Shared profile

New teams use 1,000 seeds starting at 42, random crit and 120 relative
combat seconds. Every selectable Team list script declares `swap_delay=200ms`
for explicit and implicit switches after the first press. Characters and Arcs
are level 80/80. Purchased Normal, Skill and Burst levels are 8/8/8.
Every Team list character declares
`qte=8`. Rust applies earned Resonance upgrades to the applicable talents. Baseline awakening counts
are A0 limited S, A1 standard S and A6 A-rank/Chiz/Zero. Individual selected
nodes are explicit in each script. Arcs use T1 unless an entry declares an
exception. A count of one does not require selecting awakening node 1.

The common target is a level-80 stationary Boss dummy: current/max HP
1,000,000,000; DEF/base DEF 1080; all elemental resistances 20%; original ATK
1000 for Haniel's Nova extraction; initial/original Break gauge 30, Broken
duration 10 seconds and Discord reduction fraction 0.1. Control susceptibility
is an explicit scenario assumption, independent of Boss eligibility. There are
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
percentages. Each team has at most one Speedy Hedgehog wearer.

Repeated personal sets are intentional: Fireflies stacks, Diabolos's Chaos
resistance ignore, Lost Radiance's DEF ignore and Shadow Creed's ATK belong to
their wearer. Two Diabolos damage dealers do not duplicate a shared party buff.
Speedy Hedgehog supplies the shared ATK effect and has one assigned owner.

## Research and rotation interpretation

The reference team roster and character kits were evaluated on 2026-11-13. They supply starting
team/build ideas; native owner models and actual complete runs decide what the
scripts can execute. Labels describe playstyles, not a claim of global
optimality. Scores remain subject to the native model assumptions retained in
the generated catalog and the owning [mechanics references](../../docs/mechanics/README.md).

- Nanally, Hotori and Jiuyuan:
  use their complementary Blossom passives, Zero's instant cycling and
  sustainable personal-damage windows. Zero owns Speedy Hedgehog; Hotori can
  use Lost Radiance without duplicating the team buff.
- Zankou and Daffodill:
  combine persistent Scorch/DoTs, Sakiri/Iroi buffs and Insight before Break.
  The mandatory Daffodill is explicitly A3 with nodes `[3,4,5]` and a BI build.
  Sakiri selects exactly node4: ordinary Burst grants30% of her source base ATK to other living teammates, and A4 separately adds another30% for twenty seconds.
- Lacrimosa and Baicang:
  retain off-field damage, alternate damage windows and earned Support
  switches; no automatic successful Phantom Step parry is assumed.
- Shinku, Chaos, Chiz and Aurelia:
  build real Remora/Blossom/Charge chains and check continuing energy.
  Dummy-target scripts do not claim the dodge opportunities of real combat.
- Blackbird and Linko:
  distinguish form windows, Nova/Stain support and follow-up ownership from
  the main damage dealer's field time.

Excluded from standalone slot-table proof: Elyms's `DT_CharacterEquipmentSlotsData` row is absent from `cache/`, so `shinku-elyms` and `akane-stain` apply the standard Lv80 offensive specialization (`+40%` ATK). Akane Rin's cached `EquipmentSlots_akane` / `SlotsEffect_akane` confirms Type III `+40%` ATK specialization, paired with canonical `weapon:fork_prism`. Alternative Arcs recommended on owner pages are not automatically excluded if they belong to another available character.

Raw source acquisitions, exact-source trial outputs and before/after
comparisons stay in `cache/team-curation/`. Final Team list values are
generated through the current Rust/WASM trial session and include source and
engine identities; no separate hand-authored score table is used.

## Composition and rotation choices

Each source declares all four builds and a continuing rotation. The simulator
ends the run at 120 relative seconds.

| Source / roster | Equipment roles and repeating plan |
| --- | --- |
| [Nanally Blossom](nanally-blossom.nte): Nanally / Hotori / Zero / Jiuyuan | Record Zero's opening Skill and Jiuyuan's Blossom entry. Use Time Stop between Underboss windows. Zero carries CI and Hedgehog, and Jiuyuan/Nanally use Fireflies. |
| [Zankou Insight](zankou-insight.nte): Zankou / Iroi / Sakiri / Daffodill | Zankou's real entry Cycle enables the Daffodill Scorch opener. Daffodill `[3,4,5]` spends earned Phantom Step returns around Sakiri `[4]` and Iroi's Burst-before-Skill setup. Held-enhanced entry leads through uninterrupted Illusion to enhanced Soulcross, Bloodfeast and the free Inferno; another Illusion chain spreads Vile Ash to ten stacks. Only observed Support entries remove Black Tome seals. Iroi owns Hedgehog; builds and the comparison profile are unchanged. |
| [Zankou Blackbird](zankou-blackbird.nte): Zankou / Blackbird / Sakiri / Daffodill | Blackbird uses ordinary Skill and transformation Burst, then later returns for finisher → Skill → transformation when she has enough energy. Her full Cycle goes to Daffodill for Nova. That Support entry can fund Black Tome outside an active summon. Daffodill can cast on either visit after two eligible Supports and the unseal delay. Sakiri owns Hedgehog. Daffodill A3 `[3,4,5]` uses BI and Zankou uses crit. |
| [Nanally Hexed](nanally-hexed.nte): Nanally / Sakiri / Linko / Zero | Sakiri enables Hexed and takes Linko's Skill selection. Oversync calls Sakiri, Nanally and Zero. Support refreshes wait for Underboss to end. |
| [Nanally Dream](nanally-dream.nte): Nanally / Sakiri / Iroi / Zero | Replace Linko with Iroi's Dream support; use Shadow Creed on Iroi because Zero already owns Hedgehog. Preserve the same earned Blossom/Hexed windows. |
| [Hotori Blossom](hotori-blossom.nte): Hotori / Iroi / Jiuyuan / Zero | Record Jiuyuan and Zero's Skills and Iroi's Blossom entry in the opener. Reopen recording on a support pass when Hotori and Jiuyuan's Skills are ready and the previous recording has been spent. Zero supplies CI/Hedgehog and Iroi uses Shadow Creed. |
| [Mint Blossom](mint-blossom.nte): Mint / Hotori / Jiuyuan / Zero | Record Zero's opening Skill and Jiuyuan's Blossom entry, then use Time Stop when Energy is full. A6 Mint drives between Time Stops. Zero carries CI and Hedgehog. |
| [Zankou Break](zankou-break.nte): Zankou / Daffodill / Adler / Sakiri | BI Zankou `[5]` and BI Daffodill `[3,5]` are explicit low-awakening investment exceptions. Adler uses BI/Kingdom's Guard; Sakiri carries Hedgehog. After the support pass, use Zankou's held entry, enhanced Soulcross and Bloodfeast into free Inferno. |
| [Zankou Hexed](zankou-hexed.nte): Zankou / Sakiri / Iroi / Linko | Switch directly from Zankou to Linko for earned Hexed. Linko selects Zankou for Skill and calls Zankou, Sakiri and Iroi in Oversync. Zankou enters Illusion via the held attack chain, casts enhanced Soulcross and follows Bloodfeast with the free Inferno. |
| [Lacrimosa Quickswap](lacrimosa-quickswap.nte): Lacrimosa / Haniel / Sakiri / Daffodill | During Tomato Devil, switch to Sakiri when she has a ready Skill, Burst or earned Support entry. Use her Burst before her Skill when both are ready. Lacrimosa's earned Chaos Cycle → Haniel enables Nova. Haniel carries Shadow Creed and Sakiri carries Hedgehog. No assumed Phantom Step counter. |
| [Lacrimosa Scorch](lacrimosa-scorch.nte): Lacrimosa / Zankou / Sakiri / Haniel | During Tomato Devil, switch to Sakiri when she has a ready Skill, Burst or earned Support entry. Zankou spends his field time on held entry, enhanced Soulcross and Bloodfeast into free Inferno. Haniel enables Nova after Chaos Cycle is earned. Sakiri carries Hedgehog. |
| [Baicang Scorch](baicang-scorch.nte): Baicang / Adler / Sakiri / Daffodill | Baicang → Daffodill is the Scorch handoff; Adler's BI/Kingdom's Guard adds Break pressure. Sakiri refreshes Hedgehog. Build Power Words with actual Normals and spend only available Bursts. |
| [Baicang Linko](baicang-linko.nte): Baicang / Sakiri / Linko / Daffodill | Daffodill receives Baicang's earned Cycle for Scorch. Linko selects Baicang for Skill and calls Baicang, Sakiri and Daffodill in Oversync during Domain. Baicang's selections generate Silence. |
| [Blackbird Nova](blackbird-nova.nte): Blackbird / Daffodill / Haniel / Sakiri | Blackbird's instant Cycle → Chaos Daffodill enables Nova before Haniel/Sakiri buffs. Delay the finisher until late in Blackbird's form. Sakiri carries Hedgehog. |
| [Exe Nova](exe-nova.nte): Exe / Blackbird / Sakiri / Linko | Sakiri `[4]` opens with the ATK buff and carries Hedgehog. Linko selects Exe for Redirect and calls him last in Oversync for Chaos RES reduction. Blackbird unlocks enhanced Redirect with her full modeled Normal chain and finishes the old form before casting ordinary Redirect on the same visit. This prepares Nova for Exe's SS Rating. Blackbird transforms before Exe's Shader Compile window. Exe uses Dotted Horizon and Diabolos, branches into Network Penetration from the fourth Normal, stays through Shader Compile, and hands earned Cycle to Sakiri for Scorch and Discord. [Prydwen rotation](https://www.prydwen.gg/neverness-to-everness/characters/exe#teams) · [Icy Veins synergy notes](https://www.icy-veins.com/neverness-to-everness/exe-teams) |
| [Blackbird Stain](blackbird-stain.nte): Blackbird / Iroi / Daffodill / Chaos | Blackbird → Lakshana Chaos spends real Cycle on Stain; Daffodill and Iroi then support the next transformed window. Iroi is the Hedgehog owner. |
| [Blackbird Hathor](blackbird-hathor.nte): Blackbird / Sakiri / Lacrimosa / Hathor | Blackbird → Hathor enables Stain. Lacrimosa casts Tomato Devil and swaps early to Sakiri for Skill or Basic, then Blackbird takes the field. Hathor taps Skill to shorten her visit. Support passes wait for Blackbird's form to end. |
| [Akane Rin Stain](akane-stain.nte) · Akane Rin / Blackbird / Elyms / Linko | Elyms uses Skill1 → Skill2 → Ultimate before handing off to Akane for Remora, and carries Hedgehog. Elyms and Blackbird refresh between Solo Cadenza windows. The next support pass opens 18 seconds after the last one. Blackbird visits when her Skill or Burst is ready and hands her Skill's Cycle to Akane for Stain. Linko prioritizes Oversync and calls Akane for String Energy. Akane uses Overtone on the single dummy, spends full String Energy on Synced Resonance and finishes Sonic Boom late in Solo Cadenza. The rotation follows the team roles in the [Elyms guide](https://www.prydwen.gg/neverness-to-everness/characters/elyms#teams) and adapts the swap priorities in the [Akane Rin guide](https://www.prydwen.gg/neverness-to-everness/characters/akane-rin#teams). |
| [Chaos Remora](chaos-remora.nte): Chaos / Zero / Hathor / Haniel | Chaos → Haniel enables Stain; Zero Skill → Hathor supplies Remora, then return to Chaos for actual Crime/held-attack conversions. Zero carries CI/Hedgehog; Haniel Shadow Creed. |
| [Shinku Charge](shinku-charge.nte): Shinku / Zero / Hathor / Iroi | Shinku spends earned Cycle on Hathor's Remora with at most five seconds left on her Burst cooldown. Zero and Iroi use ready Bursts during the support pass, and Zero's Skill funds Iroi's Blossom. Shinku returns during Charge and stays through Surging Crimson. Zero owns Hedgehog and Iroi Shadow Creed. |
| [Shinku · Charge / Akane / Elyms](shinku-elyms.nte): Shinku / Akane Rin / Elyms / Iroi | Elyms uses Skill1 → Skill2 → Ultimate on a Weak entry and hands full Cycle to Hedgehog Iroi (`Blossom → Charge`). Akane opens Cadenza before Shinku's Surging Crimson when her Burst is ready. Shinku uses the `Do You Get Deja Vu` team buff during Surging Crimson. After Shinku hands off, Akane uses available Skills and finishes Cadenza late while building energy for Elyms. Elyms can Burst at Medium after a qualified QTE entry when Akane triggers Remora. |
| [Shinku · Charge / Non-limited Supports](shinku-standard-charge.nte): Shinku / Hathor / Jiuyuan / Zero | Shinku starts with the Beyond the Rails Menacing Gaze stacks and earns Cycle for Hathor's Remora. Zero's Skill funds Jiuyuan's Blossom. Shinku returns during Charge and stays through Surging Crimson. She uses a Crit Rate main and Blushing Mirage. Zero wears Speedy Hedgehog and Blow up the Crowd with a crit build. |
| [Chiz Charge](chiz-charge.nte): Chiz / Jiuyuan / Zero / Hathor | Alternate Jiuyuan's Blossom and Hathor's Remora outside Grain Market, using Chiz's earned Cycle or Zero's Skill as available. Hathor opens with a held Skill and uses all three Emergency Delivery stages at six Power. Chiz stays on field for Market and chains up to three Skill stages. Zero owns Hedgehog. |
| [Aurelia Charge](aurelia-charge.nte): Aurelia / Hathor / Jiuyuan / Zero | Hathor earns Cycle for Remora on the switch to Zero. Zero's Skill funds Jiuyuan's Blossom, then Aurelia takes the field during Charge. Jiuyuan keeps personal Fireflies. |
| [Skia Charge](skia-charge.nte): Skia / Zero / Haniel / Jiuyuan | After Haniel's visit, Skia earns Cycle for Remora on the switch to Zero. Zero's Skill funds Jiuyuan's Blossom, then Skia returns during Charge. Zero carries CI/Hedgehog and Haniel carries Shadow Creed. |
| [Hathor Charge](hathor-charge.nte) · Hathor / Mint / Edgar / Haniel | Hathor spends her Burst before handing earned Cycle to Edgar for Remora. Mint hands her own Cycle to Edgar for Blossom, then Hathor returns for Edgar's Gentle Edge energy grant. Her first held Skill fills Power for a full Cyclone Strike combo. Later taps build Power for the affordable stages. Edgar opens and refreshes Hedgehog with his healing field. [Edgar team guide](https://www.icy-veins.com/neverness-to-everness/edgar-teams) |
| [Aurelia Triple Psyche Nova](aurelia-nova.nte) · Aurelia / Daffodill / Haniel / Fadia | Aurelia hands earned Cycle to CI Daffodill for Nova. Natural expiry triggers Aurelia's Harmonics and the stat drains from Fadia and Haniel. Fadia carries The Great Thief for the three Psyche characters and takes short Break passes when her Burst is ready. Haniel owns Hedgehog. [Fadia team guide](https://mobalytics.gg/neverness-to-everness/characters/fadia-build-guide#best-teams), [Fadia Arc guide](https://www.prydwen.gg/neverness-to-everness/characters/fadia#build) |

The mandatory Daffodill A3 selection buys three nodes, not a prefix A5. The
separate Break variant deliberately buys Zankou A1 node 5 and Daffodill A2
nodes 3/5 to exercise their Break interactions. These are the only departures
from the shared awakening-count baseline. Every Arc remains T1, including the
accessible characters; no hidden refinement advantage is used.

Pilot comparisons use the same first 25 seeds, builds and target. Support-refresh
intervals (12/15 versus 20 seconds, or 16 versus 20 for the mandatory Blossom
team), measured after the support pass, screen longer personal-damage windows
against more frequent buff setup. For Blackbird, interval/finisher-threshold
changes produced identical outcomes in the pilot; the useful alternative was
an ordinary Skill before the first handoff and before transformation. That
enabled earlier reaction spending and was retained in all three rosters. These
screens are not proof of a global optimum or statistical significance.
Additional retained comparisons cover the mandatory Daffodill BI versus direct
build, Hotori's paid recording window, Nanally's Underboss held attack and
reaction-routing order. Invalid or incomplete variants cannot win. Final
1,000-seed runs use the selected exact sources and current engine; diagnostic
samples verify actual reactions rather than inferring them from roster names.

Exe's paired 25-seed pilot varied when Blackbird finished her form and who
received Exe's full Cycle. The highest comparable mean came from
handing Cycle to Sakiri and moving Blackbird's finisher after Exe's field window.

For Shinku's non-limited support team, single-seed screens varied the Remora
and Blossom owners, the fourth slot, reaction order, support and Burst timing,
and gear. The selected rotation and gear led the 25-seed and 128-seed reruns.
A separate one-node screen and 42-seed rerun selected node `[2]` for both Hathor
and Jiuyuan. Hathor's modeled 12-second Remora and Jiuyuan's Buds keep Charge
active during Shinku's field time. The catalog score uses the shared
1,000-trial profile.

### Historical Zankou Insight measurements

The earlier owner audit found a missing ordinary Sakiri Burst carrier: it grants
30% of her source base ATK to other living teammates for twenty seconds. A4
adds a separate 30% carrier. The preset keeps one selected node, replacing
`[6]` with `[4]`; Daffodill stays exactly `[3,4,5]`.

These receipts predate `relative-combat-v1` / `paused-world-v1`. Their DPS and
absolute packet times are historical, not current rankings. All bundled old
calculations are unavailable until an explicit current refresh.

Matched native trials over seeds 42–49 on that engine gave 18496.03 mean
DPS for the new rotation versus 15546.86 for the old rotation. On the new
rotation, Sakiri `[]` and `[6]` each gave 18191.29; `[4]` added 304.74 DPS
(1.68%). This tap-Skill rotation does not invoke A6's multi-target Eating Mode;
the six-node resonance bonus is separate from selecting node6 alone. These are
an eight-seed comparison, not a required uplift or an optimum.
At seed 42, source base ATK 1094 grants 328.2 ATK per carrier to Zankou, Iroi and
Daffodill, excluding Sakiri. Two twenty-second windows cover 40 of 120 seconds;
direct and ATK-scaled periodic damage change, while Break damage is unchanged.
The first ten-stack Vile Ash tick lands at 45.463464s. Two paid Phantom Step
returns and one unsealed Black Tome activation execute without a parry success.
Exact sources, engine identities, complete paired receipts and damage-channel
calculations were retained in `cache/complete-zankou/`. That historical source
completed1000 trials at120 absolute seconds with18722.78 mean DPS. The current
relative-time source reads Black Tome readiness from the engine after switching to Daffodill.
The late-support correction removes duration reserves and terminal carry-only
fillers from the curated compositions. Their normal team decisions
continue until the shared engine stops at 120 relative seconds, including when
the final action or wait would otherwise continue longer. Support handoffs still
respect form boundaries. In Insight seed 42, the old final Iroi Skill at relative
70.070 (absolute 119.292) is followed by further team windows, including Skills
from all three supports after relative 90 seconds. Builds and resources retain
their original assumptions. Loading or editing the source does not regenerate
catalog scores.

## Model limits

All scores use explicitly selected research hypotheses, not game measurements.
Zero's cast-time Skill fill and Lacrimosa's native connected-packet Cycle binding
were missing and are corrected with owner tests. The latter follows the frozen
Global values, which supersede the older sampled Cycle column in its mechanics
reference. No incoming attacks means no assumed successful counter, dodge or Phantom Step parry finisher. Daffodill's paid Burst can still fund her ordinary charged-entry returns. Support reaction admission requires an actually full outgoing
Cycle pool.

Zankou's owner derives both forms, enhanced Soulcross and paid/free Ultimates from actual inputs and continuing state. Its finite clocks, spread/stack rules and normalized armor fixture retain explicit bounded assumptions in the mechanics reference. Shinku's full public Rage input sequence exceeds the current bindings. These compositions are executable research candidates
within those limits. Their numbers must not be presented as complete live-game
ceilings, and their ordering may change when those owner models expand. S5 has
different historical assumptions and remains a separate control.
