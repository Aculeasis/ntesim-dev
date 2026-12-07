# Runtime content and authored builds

## Purpose

Defines consumed runtime content, explicit dummy inputs and authored equipment and console contributions.

The [detailed reference](reference.md) retains interface formats, limits and supporting technical detail.

## Requirements

### Requirement: Consumed typed constants

Runtime constants SHALL retain only fields consumed by simulation with concrete numeric or causal checks; raw source acquisitions SHALL remain outside tracked runtime catalogs.

#### Scenario: Unused acquisition field
- **GIVEN** a source export contains an unused field alongside a required coefficient
- **WHEN** content is bound for runtime use
- **THEN** only the consumed coefficient is retained in typed runtime content

### Requirement: Authored console stats

Console stats SHALL enter through authored add stats declarations, while declared two-piece and four-piece set effects apply automatically without duplicating static bonuses.

#### Scenario: Declared set and additive stats
- **GIVEN** a script declares a qualifying set count and explicit console stats
- **WHEN** its build is compiled
- **THEN** the set effect and authored additions are each included once without automatic console specialization or geometry

### Requirement: Lacrimosa connected-packet Cycle accrual

Lacrimosa's reached connected packets SHALL accrue their exact frozen native HeterochromeAdd through the existing positive-HP-loss, living-owner and causal-group policy. Fractional carry SHALL persist across casts, and AoE recipients SHALL NOT multiply one packet's Cycle grant.

#### Scenario: Retain fractional Cycle independently of recipient count
- **WHEN** two Melee1 packets with frozen Cycle 2.376 connect against one or multiple eligible targets
- **THEN** the owner has four whole Cycle and 0.752 fractional carry
- **AND** the existing capacity, efficiency, reaction spending and zero-grant packet rules remain effective

### Requirement: Authored flat intensity contributions

Authored `ci` and `bi` additions SHALL contribute exact flat Cycle Intensity and Break Intensity points respectively. Repeated contributions SHALL sum without replacing innate or equipment bonuses, and shared build projections SHALL preserve these values through execution and inspection.

#### Scenario: Preserve independent intensity zones
- **WHEN** a script adds fractional Cycle and Break Intensity in multiple declarations
- **THEN** each intensity equals its baseline plus its exact authored sum
- **AND** neither addition changes ATK or general damage bonus or silently becomes zero
- **AND** native and WASM execution use the same projected intensity values

### Requirement: Zero Skill Cycle completion

An admitted Zero Skill SHALL fill the owner's Cycle pool to its existing 100-point capacity once, including semantic replay. It SHALL retain previous charge without overgranting and preserve continuing Cycle accounting through subsequent switches and casts.

#### Scenario: Fund continuing Blossom switches
- **GIVEN** Zero starts with zero Cycle and has authored Cycle Intensity
- **WHEN** two legally separated Skills each precede a switch to an Anima teammate
- **THEN** each switch spends 100 actually granted Cycle and creates a Blossom with the appropriate captured owner and Intensity
- **AND** a full pool cannot receive a duplicate fill, and failed Skill admission grants no additional Cycle

### Requirement: Sakiri A4 source-based ATK grant

Selected Sakiri A4 SHALL grant eligible living teammates, excluding Sakiri, flat ATK equal to thirty percent of her source base ATK for twenty unpaused world seconds after the sourced Burst activation event. Source base ATK SHALL include equipped weapon base ATK and exclude console flat ATK, ATK-percent buffs and recipient stats. Only actual node four SHALL enable this contribution.

#### Scenario: Independent flat-ATK arithmetic
- **GIVEN** Sakiri has source base ATK 1000 and exactly node four selected
- **WHEN** an admitted Burst reaches the buff activation event
- **THEN** each eligible teammate receives exactly 300 additional ATK from A4 and Sakiri receives none
- **AND** changing Sakiri's console ATK or a recipient's base ATK does not change that A4 amount
- **AND** a larger equipped weapon base ATK changes the grant by exactly thirty percent of that base difference

#### Scenario: Refresh and actual expiry
- **GIVEN** a teammate carries Sakiri's active A4 grant
- **WHEN** another legally funded Burst refreshes it or its exact deadline is reached
- **THEN** the same source refreshes its twenty-second lifetime without stacking duplicate grants, or removes the expired contribution respectively
- **AND** field exit does not invent a second application or extend the timer
- **AND** source/recipient defeat follows the declared living-carrier lifetime

#### Scenario: Node identity and rejected casts
- **WHEN** Burst admission fails or Sakiri has only unrelated awakening nodes selected
- **THEN** no A4 grant is created or refreshed
- **AND** selecting four nodes without node four cannot substitute for that node

### Requirement: Sakiri ordinary and awakened Burst contributions

Sakiri's ordinary Burst SHALL grant other eligible living teammates thirty percent of her source base ATK for twenty unpaused world seconds. Selected A4 SHALL add a separate thirty-percent contribution with the same duration and source basis. Each carrier SHALL refresh without stacking itself. Damage and live buff observations SHALL use the actual effective grant, recipients and actual world-clock lifetime rather than a synthetic expected team-DPS percentage.

#### Scenario: Compare an identical Burst with and without A4
- **GIVEN** otherwise identical builds, resources, recipients and legal actions with A4 absent or selected
- **WHEN** Burst and ally damage settle inside and outside the buff window
- **THEN** the ordinary Burst contribution remains correct in both cases and the isolated A4 difference equals its sourced flat-ATK contribution
- **AND** non-ATK-scaling damage does not gain a fictional thirty-percent multiplier
- **AND** an observed small total-DPS difference is explained using actual buff uptime and affected damage rather than relabeled as a failed buff

#### Scenario: Sakiri grant survives stopped world time
- **GIVEN** the ordinary and selected A4 grants each have two world seconds remaining
- **WHEN** an Ultimate cinematic or Hotori Time Stop lasts ten absolute seconds without source removal
- **THEN** both grants retain exactly two seconds and their separate source-based ATK contributions throughout the pause
- **AND** neither grant stacks, refreshes or expires solely from that absolute elapsed time

### Requirement: Public character effect projection

Authored scenarios SHALL select supported owner effects with their canonical model provenance and native progression gates. Entry effects SHALL retain actual outgoing state, switch eligibility and qualified Support rules.

#### Scenario: Owner passives without an authored owner cast
- **GIVEN** a public scenario includes Adler with Righteous Heart unlocked or Aurelia with Harmonics unlocked
- **WHEN** Adler's starting DEF is evaluated or an eligible Nova expires with Aurelia in the party
- **THEN** the corresponding owner passive is available without a manual model declaration or prior owner cast

#### Scenario: Mint's field DEF follows field ownership
- **GIVEN** Mint has unlocked her breakthrough-4 passive in an authored scenario
- **WHEN** Mint is assigned to the field initially or enters on a subsequent switch
- **THEN** Mint gains 20 percent DEF while on field, including for authored damage evaluated before DEF mitigation
- **AND** field exit removes the bonus

#### Scenario: Lacrimosa Evade into Baicang entry
- **GIVEN** Lacrimosa is in ordinary Evade recovery and the incoming Baicang qualifies for his ETD-4 entry effect
- **WHEN** `dash[window=swap]` yields at the existing Evade exit gate and the script admits the switch to Baicang before Evade recovery ends
- **THEN** the qualified entry uses the existing Evade exit and JumpZ models with their ordinary costs and deadlines

### Requirement: Character effect activation and thresholds

Reached character effects SHALL use their own cast markers, progression gates and exact target predicates across supported damage and action paths.

#### Scenario: Ultimate and Skill effect producers
- **WHEN** an authored Adler Burst reaches its second volley marker, Aurelia casts Burst, or Blackbird casts the evolved Finisher
- **THEN** Adler receives each selected Burst resource callback once at the marker
- **AND** Aurelia's Burst leaves Cadenza unchanged and Blackbird's Finisher leaves the transformation Burst's team ATK grant unchanged

#### Scenario: Mint's Redirect Skill reaches Display.1
- **GIVEN** Mint has selected all six awakening nodes
- **WHEN** her authored Redirect Skill reaches its Display.1 marker
- **THEN** node 5 grants 25 percentage points of CRIT DMG for six world seconds and Resonance 6 grants two flat points to her own Esper Cycle pool
- **AND** both effects occur once per cast regardless of hit success and are skipped if the cast is interrupted before the marker

#### Scenario: Target damage and resistance conditions
- **WHEN** Chaos hits a target marked by Warrant at Breakthrough 4, Jiuyuan binds a target at Resonance 6, or Mint with node 6 hits a target at exactly 40 percent HP
- **THEN** Chaos receives the 30 percent Warrant damage bonus, Pact reduces the bound target's Anima resistance by 10 percentage points, and Mint receives her low-HP damage bonus respectively
- **AND** selecting Jiuyuan's node 6 alone does not grant the resonance reduction

### Requirement: Adler Temperance on Scorch

Each successful Scorch application or refresh SHALL draw one Temperance outcome for its target when a living Breakthrough 2 Adler is in the party. Each outcome SHALL refresh one independent 15-world-second target status. The timed status SHALL survive source field exit or defeat and end on expiry or target defeat.

#### Scenario: Exact target changes from one seeded outcome
- **WHEN** a qualifying Scorch application draws ATK, resistance or Break acceptance
- **THEN** it reduces the target's authored ATK by 20% of original ATK, reduces Physical, Esper and Mental resistance by 10 percentage points, or adds 10 percentage points to incoming Break efficiency respectively
- **AND** subsequent ticks do not resample the outcome

#### Scenario: Refresh and replay
- **GIVEN** an existing Temperance status and another successful Scorch application on that target
- **WHEN** the same outcome is drawn again or a different outcome is drawn
- **THEN** the same outcome refreshes without stacking, or the distinct outcomes coexist with independent deadlines respectively
- **AND** repeating the scenario with the same seed reproduces the draws and outcomes

### Requirement: Zero Resonance 6 Cosmos Cycle ATK grant

When living Zero with six selected awakening nodes pays for a qualified Cosmos Esper Cycle, living party members SHALL receive a refreshable +12% base-ATK-scaled bonus for 20 world seconds.

#### Scenario: Trigger ownership and effect lifetime
- **WHEN** Zero funds a qualified Cosmos switch, including one whose damage is attributed to the higher-CI incoming actor
- **THEN** each living party member gains that carrier once and a later qualifying activation refreshes it without stacking
- **AND** an unpaid switch, a switch paid by another character, or fewer than six selected nodes does not grant the carrier

### Requirement: Far Side of the Moon Gravitide

Far Side of the Moon SHALL add its refinement Crit Rate to the wearer's base Crit Rate. Delivered Basic Attack packets with positive HP loss SHALL grant one Redirect Skill stack for five world seconds, up to four stacks with a 300ms acquisition gate. Qualified hits SHALL refresh the shared deadline. Admitted wearer Redirect Skills SHALL refresh a 15-world-second Basic Attack window before hit delivery. During overlap of both effects, the wearer SHALL gain the refinement Lakshana bonus.

#### Scenario: Accumulate bounded stacks from damage
- **GIVEN** a wearer with no active stacks
- **WHEN** Basic Attack packets damage one or several targets in the same instant and then land again at eligible times
- **THEN** the first instant grants one stack and each eligible later instant increases it up to four, and a qualified hit at cap renews the shared lifetime
- **AND** non-Basic packets, zero HP loss and another actor's hits do not grant stacks

#### Scenario: Combine independent effects on delivery
- **WHEN** a Redirect Skill is admitted while stacks are active and subsequent damage lands inside and outside either effect
- **THEN** Redirect Skill packets gain the current per-stack bonus and Basic Attack packets gain the active cast-window bonus
- **AND** Lakshana packets gain the element bonus only during overlap, additively with any matching category bonus
- **AND** expiry precedes equal-time delivery, switching preserves both effects, and rejected casts do not open or refresh the cast window

#### Scenario: Use the same refinement and timing in CLI and Studio
- **WHEN** a script equips the Arc on a compatible wearer and executes continuing actions in native or WASM
- **THEN** both paths report the same refinement values, stack and window transitions, and settled damage
- **AND** world-time pauses extend live effect and acquisition deadlines without granting extra stacks

### Requirement: Echoes on Hold equipment

The shared catalog SHALL expose Echoes on Hold as a Solid Arc with level 1–80 progression, six breakthroughs and five refinements. Compatible wearers SHALL receive its base ATK, CRIT Rate and refinement-dependent ATK bonus in native and Studio runs.

#### Scenario: Equip and inspect the Arc
- **WHEN** a compatible wearer equips Echoes on Hold at level 80 and breakthrough 6
- **THEN** the build contributes 570 base ATK and 24 percentage points of CRIT Rate and reports the selected passive refinement
- **AND** an incompatible wearer is rejected

### Requirement: Voicemail Redial

Echoes on Hold SHALL grant independent 20-world-second team DEF Ignore and Cosmos Resistance Penetration windows at combat start. The DEF Ignore window SHALL also grant additional DEF Ignore to its activating wearer. A successful wearer Redirect Skill SHALL refresh Cosmos penetration. Three qualifying wearer Follow-up Attack packets after an admitted Ultimate SHALL refresh DEF Ignore once per Ultimate.

#### Scenario: Count continuing Follow-up Attack damage
- **WHEN** the wearer delivers tagged Follow-up Attack packets that cause positive HP loss after an admitted Ultimate, including while off-field
- **THEN** each distinct packet counts once across its recipients and the third packet refreshes DEF Ignore after damage settlement
- **AND** an admitted replacement Ultimate starts a fresh count, and untagged damage, another owner's damage and rejected casts cannot advance it

#### Scenario: Refresh team effects independently
- **WHEN** either window is triggered again from the same or another copy
- **THEN** its latest application replaces the previous one without stacking and leaves the other window's deadline unchanged
- **AND** Cosmos penetration applies only to Cosmos damage and each window expires before damage at its world-time deadline

### Requirement: Released Character Registry Includes Akane Rin

`ntesim-data`, `ntesim-content`, `ntesim-research`, and Studio contracts SHALL include Akane Rin (`character:1057`, slug `akane`, script alias `Akane Rin`) within the released roster, supporting `start_string_energy`, live `weapon:fork_prism` pairing, `'akane'` portrait mapping, `akane_hit` energy attribution, and regenerated catalog/name assets while preserving `recommended-gear.csv` unchanged.

#### Scenario: Expanded released roster, research combinations, and DSL catalog
- **WHEN** callers query released characters, four-character team combinations, resonance parity fixtures, or script catalogs
- **THEN** the current released catalog and its four-member combinations include `character:1057` (`akane` / `Akane Rin`)
- **AND** `presets/research/recommended-gear.csv` remains unchanged

#### Scenario: Far Side of the Moon character pairing and Studio bundle parity
- **WHEN** `Akane Rin` equips `weapon:fork_prism` (*Far Side of the Moon*) or Studio loads localization and portrait assets
- **THEN** `Synced Resonance` (`RedirectSkill`) and `Perfect Pitch` (`Category E`) interoperate with `weapon:fork_prism` triggers
- **AND** `'akane'` resolves to `characters_akane-rin.webp` and `akane_hit` resolves in energy attribution reports alongside regenerated Studio catalog and name bundles

### Requirement: Shared Remora Reapplication and Pre-Overwrite Duration Hooks
Shared `Remora` (`Cosmos + Lakshana`) reaction handling SHALL provide an owner-sourced periodic `Remora` application path honoring active team `Remora` enhancements, and SHALL sample the target's existing active `Remora` remaining duration (`existing_remaining_us`) BEFORE overwriting or extending its `Remora` timer when notifying reaction listeners alongside existing `Hathor` B2 and `Chaos` B2 hooks.

#### Scenario: Existing Remora remainder delivered before timer refresh
- **WHEN** a character applies or periodically ticks `Remora` onto a target that currently has an active `Remora` status with `existing_remaining_us > 0`
- **THEN** reaction listeners receive `existing_remaining_us` captured strictly before the target's `Remora` expiration is refreshed
- **AND** initial application onto a target without active `Remora` reports no pre-existing remainder

#### Scenario: Owner-sourced periodic Remora ticks preserve Cycle reaction accounting
- **WHEN** Akane Rin's `Overtone` or `Reverb Field` applies a `3.0s` periodic `Remora` tick onto a target
- **THEN** the tick honors active `Hathor` B2 duration enhancement and notifies `Chaos` B2 and `Perfect Pitch` listeners
- **AND** Esper Cycle switch reaction counters continue distinguishing Cycle-triggered reactions from passive periodic applications

### Requirement: Elyms runtime content and identity parity

`ntesim-data`, `ntesim-content`, `ntesim-research`, and Studio contracts SHALL include Elyms (`character:1090`, slug `elyms`, script alias `Elyms`) in the released roster, supporting live `weapon:fork_elyms` pairing, `Aim` binding, `FOLLOW_UP_DAMAGE_TAG` on `Remembrance` packets, `elyms_hit` energy attribution, and regenerated `catalog.json`/`names.json` assets while preserving `recommended-gear.csv` unchanged.

#### Scenario: Enumerate 25 released characters and 12650 combinations including Elyms
- **WHEN** `ntesim-data`, `ntesim-research`, `ntesim-wasm`, and Studio catalog/localization tests query released characters and four-member combinations
- **THEN** the released catalog and compositions use the current counts from the released roster requirement and include `character:1090` (`elyms` / `Elyms`)
- **AND** `presets/research/recommended-gear.csv` remains unmodified

#### Scenario: Resolve Elyms trace energy and signature weapon follow-up parity
- **WHEN** Elyms casts `On the Line` / `Remembrance` (`XieTongSkillA1`/`B1`) while wielding `weapon:fork_elyms` or emits `elyms_hit` energy receipts
- **THEN** `Remembrance` carries `State.Damage.Followup` under `GA_Elyms_UltraSkill` so `weapon:fork_elyms` (`Echoes on Hold`) activates its post-Ultimate follow-up procs
- **AND** Studio maps `elyms_hit` through `energy-sources.ts` cleanly without unknown-source errors

### Requirement: Non-Ultimate cinematic pause and shared passive simulation hooks
The simulation runtime SHALL support non-Ultimate `ModePauseKind::Cinematic` admission on per-packet/per-ability rules (admitting Elyms `Skill2` and `Skill3` for `1_719_655 us` while leaving `Skill1` unpaused), an active-actor Ultimate Energy grant observer across combat energy grants, and a non-retriggering `Remora` source flag that suppresses recursive `Remora Enhancement` scheduling.

#### Scenario: Shared runtime hooks maintain pause, energy observer, and Remora recursion isolation
- **WHEN** Elyms casts `Skill2` or `Skill3`, an active ally gains Ultimate Energy in combat, or Elyms's `7.5s` delayed `Remora` applies to a target
- **THEN** `ModePauseKind::Cinematic` pauses relative clocks for `Skill2`/`Skill3` (`1_719_655 us`) without affecting `Skill1` or existing characters' cooldown-preserving bypasses
- **AND** active-actor energy grants notify Passive 1 `Charge Enhancement`, while the `Remora` source flag prevents `Remora Enhancement` from re-scheduling itself

### Requirement: Baicang damage packet cardinality and scope

Baicang's attacks SHALL use their authored hit coordinates, native damage and gauge values, and bound recipient limits. Each damage packet can grant Charge and Esper Cycle once and can contribute Break to each eligible recipient under the shared settlement rules.

#### Scenario: Fourth Normal and Silenced Thought

- **WHEN** a living dummy receives every hit in an uninterrupted fourth Normal or Silenced Thought
- **THEN** the fourth Normal delivers three timed hits and Silenced Thought delivers three timed missiles and one delayed explosion to its locked target

#### Scenario: Capped area attack

- **WHEN** more living dummies are in range than the attack's source cap permits
- **THEN** the attack selects the eligible aim target first and fills remaining slots in declaration order up to the cap

### Requirement: Adler authored combat packets

Authored Adler actions SHALL use the native resource fields for delivered packets. An area packet SHALL grant resources at most once while applying Break independently to each eligible recipient.

#### Scenario: Normal chain and Esper Cycle

- **WHEN** Adler completes a five-step Normal chain against a surviving dummy
- **THEN** the fourth step resolves three packets, and the full chain supplies 40.939 raw Esper Cycle

#### Scenario: Area recipient caps

- **GIVEN** more living dummies than the attack can hit
- **WHEN** Adler admits Normal 1, 2 or 4, or Evil's Bane
- **THEN** the applicable contacts select the aimed living dummy first and use declaration order for remaining slots
- **AND** Normal contacts select up to twelve recipients and Evil's Bane selects up to twenty

#### Scenario: Skill activation

- **WHEN** Adler reaches the authored Evil's Bane markers
- **THEN** Skill cooldown starts at its cooldown marker, Karma is captured once before the first hit, and Blessing starts at its own marker
- **AND** the periodic carrier begins ticking one World second after the final initial contact

#### Scenario: Sunya rebound

- **GIVEN** Adler commits an authored Tranquility with exactly one living dummy
- **WHEN** the initial contacts and rebound resolve
- **THEN** five initial and five rebound packets can deal damage, and only the initial packets contribute Break

#### Scenario: Plunge from declared airtime and height

- **WHEN** Adler admits a Plunge with declared airtime and fall-height bonus
- **THEN** one area packet delivers 50169 microseconds after landing and applies the stated height bonus to its damage
- **AND** positive HP loss grants the source one Karma and 3.8 raw Esper Cycle, once across the area packet

### Requirement: Aurelia packet settlement

Aurelia's supported native packets SHALL use their own Ultimate Energy, Esper Cycle and target Break values. Each packet SHALL grant resources at most once across its qualifying recipients, while each qualifying target settles its own Break damage.

#### Scenario: An aimed target becomes unavailable
- **GIVEN** a powered third-stage Legato projectile and another living target in range
- **WHEN** the aimed target has been defeated and the projectile damages the other target
- **THEN** the packet grants 1.872 base Ultimate Energy and 3.124 base Esper Cycle once and applies 0.369 base Break to the hit target

### Requirement: Aurelia public action timing

Public Aurelia Normal, Skill and Burst SHALL deliver at the modeled client markers. Cadenza Aria SHALL grant Cadenza before its single damage packet and Canon Chorus SHALL deliver five initial packets and one final packet at separate markers.

#### Scenario: Cadenza is about to expire during a volley
- **GIVEN** Cadenza expires between two distinct third-stage Legato projectile slots
- **WHEN** the volley delivers
- **THEN** each slot selects its ordinary or powered packet according to the Cadenza deadline at that slot

#### Scenario: An authored landing and a successful Critical Dodge
- **WHEN** Aurelia lands an authored plunge or follows a paid successful Critical Dodge with Normal
- **THEN** the plunge uses the declared height bonus and its landing marker, while one matching Normal consumes the ordinary Critical Riposte opportunity

### Requirement: Dotted Horizon equipment

The shared catalog SHALL expose Dotted Horizon (`weapon:fork_exe`) as an S-rank Plasma Arc with levels 1–80, six breakthroughs, and five refinements. Native and Studio runs SHALL use the same compatible-wearer rules, base ATK and CRIT DMG progression, and selected Ethereal Bond refinement.

#### Scenario: Equip and inspect Dotted Horizon
- **WHEN** a compatible wearer equips Dotted Horizon at level 80 and breakthrough 6
- **THEN** the Arc contributes 570 base ATK and 48 percentage points of secondary CRIT DMG before Ethereal Bond
- **AND** the assembled build reports the selected refinement and its permanent wearer effects separately from the Arc's progression stats
- **AND** the same build resolves in native execution and Studio

#### Scenario: Reject incompatible or out-of-range equipment
- **WHEN** a script equips Dotted Horizon on an incompatible wearer or requests a level above the selected breakthrough cap
- **THEN** build validation rejects the selection

### Requirement: Ethereal Bond refinement effects

Dotted Horizon SHALL apply Ethereal Bond's permanent wearer CRIT DMG and ATK bonuses at the selected refinement. Its stacking bonus SHALL add to the damage bonus zone for summon damage attributed to that wearer.

#### Scenario: Apply permanent bonuses at the selected refinement
- **WHEN** a compatible wearer equips a T1 or T5 Dotted Horizon
- **THEN** T1 adds 28 percentage points of CRIT DMG and 28% of the wearer's base ATK
- **AND** T5 adds 40 percentage points of CRIT DMG and 56% of the wearer's base ATK

#### Scenario: Resolve owner and summon damage with an active bonus
- **GIVEN** Ethereal Bond has active stacks at the wearer's selected refinement
- **WHEN** a direct attack and damage from the wearer's and an ally's summons settle
- **THEN** only the wearer's confirmed summon damage gains the bonus, from 2 percentage points per stack at T1 to 4 at T5
- **AND** each delivery retains its own source attribution, damage classification and applicable permanent stats

### Requirement: Ethereal Bond stack lifetime

Each positive-HP-loss Chaos skill hit attributed to the wearer SHALL build Ethereal Bond's summon damage bonus up to ten stacks. Reapplication SHALL refresh the wearer's shared 20-world-second deadline, including at cap. The simulator SHALL use its documented causal boundaries for counting, ordering, and lifetime.

#### Scenario: Accumulate stacks and refresh the shared lifetime
- **WHEN** the wearer delivers qualifying Chaos DMG before and after the cap is reached
- **THEN** the active count stays at or below ten and every qualifying reapplication moves the shared expiry to 20 world seconds after that hit
- **AND** the current count determines the selected refinement's bonus on subsequent eligible damage

#### Scenario: Preserve the trigger boundary in a continuing fight
- **WHEN** an attack delivers damage to multiple targets or the wearer switches out while the stack window is active
- **THEN** each eligible recipient that loses HP counts once after hit settlement, including for off-field wearer damage
- **AND** another actor's damage and merely summoning a creature grant no stacks
- **AND** eligible summon damage at or after the exact world-time deadline receives no expired bonus

### Requirement: Released roster and Exe runtime identity

The shared released character catalog SHALL expose 26 characters, including Exe (`character:1074`, slug `exe`, script name `Exe`), and SHALL enumerate 14,950 distinct four-member compositions. Script builds and Studio SHALL expose Exe's Chaos element, Plasma Arc compatibility, supported progression and localized combat actions.

#### Scenario: Compile one Exe build through both entry points
- **WHEN** a user inspects or runs a legal Exe build in the native CLI or Studio
- **THEN** both entry points resolve the same identity, progression, talent and awakening selection, legal equipment, actions and starting state
- **AND** Studio resolves the Exe portrait, localized names and any ordinary-hit energy source label used by the engine
- **AND** the enumerated four-member compositions include Exe exactly once per unique eligible lineup

#### Scenario: Author the console and equip Exe's Arc
- **WHEN** an Exe build equips Dotted Horizon, authors its console contribution and declares Diabolos pieces
- **THEN** the compatible Plasma Arc is accepted, the authored stats count once, and the declared set effects resolve through their existing rules

### Requirement: Exe and Ethereal Bond combat pairing

Exe's eligible Chaos skill hits SHALL advance the existing Dotted Horizon stack effect. Exe's Summon DMG packets SHALL consume the applicable wearer bonus while keeping their own action and source classification.

#### Scenario: Resolve an Exe normal, an Echo and an allied summon
- **GIVEN** Exe wields Dotted Horizon with active stacks
- **WHEN** his ordinary attack, a Digital Echo attack and an allied summon attack deal damage
- **THEN** Exe's qualifying ordinary and Echo packets benefit from the wearer's active summon modifier, and the allied summon receives none of that wearer's modifier
- **AND** each eligible Chaos skill hit builds stacks only at the existing after-hit boundary under the gear's own trigger and cap rules

### Requirement: Contemplative Cat uses its equipped weapon's Fons

Contemplative Cat SHALL use the fixed Fons configured for the equipped weapon throughout the run. The wearer SHALL gain one additive Cosmos damage bonus stack per full 100,000 Fons, capped at ten stacks, with the bonus per stack determined by refinement. A reached passive with omitted Fons SHALL produce a diagnostic and an incomplete result.

#### Scenario: Explicit zero and the cap
- **WHEN** a wearer with `fons=0` or `fons=1000000` reaches the passive
- **THEN** the wearer's Cosmos packets receive zero or ten stacks respectively
- **AND** amounts above 1,000,000 Fons also give ten stacks

#### Scenario: The wearer owns the configured bonus
- **GIVEN** two eligible wearers equip Contemplative Cat with different Fons inputs
- **WHEN** each wearer delivers damage
- **THEN** each receives the Cosmos bonus calculated from their own weapon's Fons
- **AND** neither non-Cosmos damage nor another actor receives that wearer's bonus

#### Scenario: Chiz's resources settle independently
- **WHEN** Chiz's Grains or Grain Loans change during a run with Contemplative Cat equipped
- **THEN** the Fons count used to calculate the weapon's passive remains the authored count

#### Scenario: An omitted value is reached
- **GIVEN** a build equips Contemplative Cat without `fons`
- **WHEN** execution reaches the passive during damage calculation
- **THEN** execution reports the missing weapon input and the result is incomplete
