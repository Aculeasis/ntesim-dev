# Combat execution and reports

## Purpose

Define [combat requests and reports](reference.md), action admission, effect timing and settlement.

## Requirements

### Requirement: Failed action admission

Unless the live script opts into [relaxed admission](../script-execution/spec.md#requirement-relaxed-rotation-inputs), an invalid ordinary action SHALL halt with its actual admission diagnostic, preserving costs, windows and state instead of adding an implicit wait.

#### Scenario: Skill is on cooldown
- **GIVEN** an actor uses strict admission and has a Skill cooldown remaining
- **WHEN** an ordinary Skill input is attempted without an authored wait
- **THEN** admission fails immediately and no elapsed wait is inserted

### Requirement: Horizon and partial reports

Combat reports SHALL retain exact relative and absolute elapsed combat time, the declared relative limit, settled receipts, pending effects and failures. Event timestamps SHALL retain absolute causal time. Incomplete runs SHALL remain distinguishable from successful complete results.

#### Scenario: Delayed hit beyond horizon
- **GIVEN** an admitted attack schedules a hit after the declared relative horizon's absolute completion instant
- **WHEN** the horizon is reached
- **THEN** the time run completes with the hit still pending and its damage excluded

#### Scenario: Defeat or failure during an active pause
- **GIVEN** execution ends before a currently active mode-timer pause would naturally finish
- **WHEN** its report is finalized
- **THEN** paused duration is clipped to actual absolute elapsed time and both elapsed totals describe only executed combat
- **AND** the original defeat or failure status and pending effects remain inspectable

### Requirement: Explicit incoming assumptions

Scenario incoming damage and successful critical-dodge or parry assumptions SHALL retain their declared provenance and native owner costs, timing and effects.

#### Scenario: Authored defensive assumption
- **GIVEN** a supported owner receives a declared successful defensive input
- **WHEN** that input executes
- **THEN** its normal resource and window rules apply and the assumption remains visible

### Requirement: Normalized report provenance and tables

Combat reports SHALL store unique evidence items, packet metadata templates, and buff definitions in shared report catalogs rather than repeating static prose or identical metadata objects per command or hit.

#### Scenario: Repeated ability hits and talent projections
- **GIVEN** a combat scenario executes multiple actions and hits from the same ability and damage effect
- **WHEN** the native report is serialized
- **THEN** each unique evidence record and metadata template is stored once in its shared catalog and referenced by identifier or index
- **AND** identical static action ledger and talent projection entries group their matching `command_indices`

### Requirement: Delta state timeline frames

The `state_timeline` SHALL start with a complete `Initial` snapshot, record sparse actor and buff changes at `Event` boundaries and resolve `Final` from the report’s actor, target and buff summaries.

#### Scenario: Reconstructing timeline state across event boundaries
- **GIVEN** an intermediate event updates actor energy carry and adds or refreshes a buff stack
- **WHEN** the resulting `state_timeline` is validated and replayed sequentially from `Initial` to `Final`
- **THEN** intermediate `Event` frames record only changed actor fields and buff `upsert`/`remove` operations referencing `buff_catalog`
- **AND** `Final` uses the final ledgers without duplicating actor, target or buff snapshots and retains its own receipt boundaries

### Requirement: Data-only structured trace events

Trace entries SHALL record language-neutral structured event kinds, references, and numeric payloads without human-readable prose strings, and SHALL group simultaneous hit-driven energy grants sharing the same source basis.

#### Scenario: Multi-recipient hit energy fanout
- **GIVEN** one settled hit distributes ordinary energy across four party members at the same timestamp
- **WHEN** trace entries are emitted
- **THEN** the grant is recorded as one grouped fanout trace event containing all recipient ledgers without per-recipient prose sentences
- **AND** energy conservation and replay ledgers reconcile identically across all recipients

### Requirement: Canonical exact rational strings

Combat `Ratio`, `ExactFraction` and `WideFraction` values SHALL serialize and deserialize canonically as `"<numerator>/<denominator>"` decimal strings without object wrappers or loss of arbitrary integer precision.

#### Scenario: Serializing and parsing exact damage and rates
- **GIVEN** a scenario contains fractional multipliers and exact damage exceeding JavaScript safe-integer bounds
- **WHEN** the request is parsed and the report is serialized to JSON
- **THEN** exact rationals use canonical `"<numerator>/<denominator>"` strings retaining all numerator and denominator digits
- **AND** `ExactFraction`, `Ratio`, and `WideFraction` values reject `{numerator, denominator}` objects

### Requirement: Bounded aggregate defense ignore

Supported packet, equipment and team DEF-ignore contributions SHALL combine additively with an effective maximum of 100% before native direct or Break damage evaluation. This bounded model SHALL preserve exact arithmetic, source applicability and existing unsupported-dependency diagnostics; it SHALL NOT relax individual formula-request validation.

#### Scenario: Multiple sources exceed the bound
- **GIVEN** a packet supplies 75% DEF ignore, equipment supplies 25% and a team buff supplies another 5%
- **WHEN** the packet is evaluated against an authored dummy
- **THEN** effective DEF ignore is exactly 100% and the supported composition completes without an out-of-range arithmetic failure
- **AND** the packet does not gain a defense multiplier greater than one

#### Scenario: Aggregate below the bound
- **GIVEN** applicable DEF-ignore sources total less than 100%
- **WHEN** direct or Break damage is evaluated
- **THEN** the exact summed contribution is retained without rounding or rescaling

#### Scenario: Invalid individual formula request
- **WHEN** an individual exact damage-formula request specifies DEF ignore greater than 100%
- **THEN** formula validation continues to reject that request

### Requirement: Explicit mode-timer pause lifecycle

All supported Ultimates SHALL pause the mode timer during their cinematic phase, using explicit content-owned start and release transitions with retained provenance. Relative time SHALL equal absolute time minus the union of elapsed timer-pause intervals. Pausing enemies or a local actor SHALL NOT by itself declare a mode-timer pause.

#### Scenario: A non-Ultimate action has a cinematic variant
- **WHEN** an admitted variant has an explicit cinematic pause
- **THEN** its own start and release markers contribute to the same union of intervals
- **AND** other variants of the action acquire no pause from it

#### Scenario: Overlapping timer pauses
- **GIVEN** timer pauses occupy absolute intervals `[1s,4s)` and `[2s,5s)`
- **WHEN** combat is observed at absolute 7 seconds
- **THEN** total paused time is four seconds and relative elapsed time is three seconds
- **AND** ending one overlapping owner does not resume the timer while another owner still pauses it

#### Scenario: Ordinary Ultimate cinematics pause the timer
- **GIVEN** a supported character other than Hotori legally commits an Ultimate
- **WHEN** its modeled cinematic pause begins and reaches the configured release transition
- **THEN** relative mode-timer time stays fixed during that interval while absolute time advances
- **AND** the pause is bound for every supported Ultimate, not only Hotori
- **AND** subsequent buff or summon lifetime does not prolong the cinematic pause without a separate explicit timer-pause rule

#### Scenario: Ordinary Ultimate interruption or defeat
- **GIVEN** an ordinary Ultimate has opened its cinematic timer pause
- **WHEN** cancellation, interruption or owner defeat ends that phase before its natural release
- **THEN** the actual pause closes at that transition without waiting for a stale full-duration deadline
- **AND** already dispatched friendly effects retain their own progress and lifetime policies

#### Scenario: Hotori setup and Time Stop form a connected pause
- **GIVEN** a legally committed World's Tide using the declared Hotori timer model
- **WHEN** its setup transitions into Time Stop and then ends through finisher delivery, resource expiry or owner defeat
- **THEN** the mode timer remains paused from commitment through the actual end and resumes once
- **AND** interruption before Time Stop entry closes only the actually executed setup pause
- **AND** its timer-pause bindings remain visible independently of the enemy and Vita Bud pause policies

#### Scenario: Rejected cast and stale cleanup
- **WHEN** World's Tide admission fails or an obsolete generation delivers a cleanup callback
- **THEN** it cannot open an unearned pause, close a newer pause or subtract paused duration twice

### Requirement: Paused ordinary world timers

Ordinary cooldowns, proc internal cooldowns, stack decay, independent timed buffs/shields/debuffs, status lifetimes, passive recovery and timed resource windows SHALL pause during Ultimate cinematics and active Hotori Time Stop. Exact remaining duration and fractional progress SHALL be preserved. Instantaneous supported payments, grants, death and removal SHALL retain their causal rules.

#### Scenario: Buff and cooldown retain different remainders
- **GIVEN** an independent buff has two seconds remaining and an ally Skill cooldown has three seconds remaining
- **WHEN** a ten-absolute-second pause begins and ends without another removal condition
- **THEN** the buff still has exactly two seconds and the cooldown exactly three seconds remaining
- **AND** ordinary time-based resource recovery has gained nothing during the paused interval

#### Scenario: Proc cooldown cannot be farmed during a stop
- **GIVEN** a weapon proc's internal cooldown has one second remaining
- **WHEN** eligible direct attacks land at distinct absolute timestamps during the same frozen world-time interval
- **THEN** those attacks cannot expire that cooldown or repeatedly obtain a newly ready proc through elapsed absolute time alone

#### Scenario: Timed effect is created inside a pause
- **WHEN** an eligible progressing action applies an independent five-second buff during a pause
- **THEN** the buff applies immediately with its full five-second remaining lifetime
- **AND** its lifetime starts advancing when its world clock resumes, without charging time before creation

#### Scenario: Source removal is immediate
- **GIVEN** an effect's duration is paused but its declared source or recipient is defeated, replaced or dispelled
- **WHEN** the removal condition settles
- **THEN** it is removed immediately and release does not restore it

### Requirement: Paused periodic phases

Ordinary periodic damage/healing SHALL preserve both remaining phase and lifetime during cinematic and Hotori pauses, including carriers applied during the pause. Refresh and stack rules SHALL remain owner-specific. A supported instantaneous application or reaction SHALL NOT be classified as a periodic tick solely because it deals damage during stopped time.

#### Scenario: Resume a partially elapsed tick interval
- **GIVEN** Scorch has 0.25 seconds until its next tick and two seconds of remaining lifetime
- **WHEN** a four-second absolute pause begins and later ends
- **THEN** no periodic Scorch tick occurs during the pause and its next tick is 0.25 advancing world seconds after release
- **AND** its remaining lifetime at release is still two seconds, without a catch-up burst

#### Scenario: Scorch is applied by a replay during Time Stop
- **WHEN** a permitted replay applies or refreshes Scorch during Hotori Time Stop
- **THEN** the selected periodic phase and status lifetime remain paused until release
- **AND** a separately qualified instantaneous reaction can settle once under its existing deduplication rules without authorizing ongoing periodic ticks

### Requirement: Progressing action exceptions

The current cinematic's action, Hotori's active Katana, reserved-stop drain and replay direct actions SHALL progress through their supported pause. A finite Skill continuing after an early switch SHALL advance through cinematics and active Time Stop, including direct requests and action deadlines. Exceptions SHALL respect generation, ownership and other applicable pauses. Unrelated recovery, delayed deliveries and ordinary world timers SHALL pause.

#### Scenario: Cinematic can finish while world timers stand still
- **WHEN** a legal ordinary Ultimate executes its cinematic
- **THEN** its finite direct packets and release event can settle while ordinary cooldowns, statuses and unrelated delayed packets retain their remaining time

#### Scenario: Replay creates a persistent producer
- **WHEN** a Hotori replay dispatches its direct packets and deploys a persistent field
- **THEN** direct packets follow the permitted replay timeline, while field lifetime and periodic production follow the separate object policy
- **AND** actual ally identity, caps, costs and replay deduplication remain preserved

#### Scenario: An outgoing Skill overlaps an ally cinematic
- **WHEN** a continuing Skill has direct hits due during the incoming character's ordinary cinematic
- **THEN** the hits settle once on the original cast timeline while world cooldowns remain paused

#### Scenario: An outgoing Skill overlaps active Time Stop
- **WHEN** a continuing Skill has direct hits due during active Time Stop
- **THEN** its cast advances without advancing ordinary world cooldowns

#### Scenario: Hotori replays Nanally's Skill after an early switch
- **GIVEN** Hotori has recorded [Nanally's Skill](../../../docs/mechanics/characters/nanally/action-damage.md#skill-and-underboss) and Nanally starts another Skill before switching out
- **WHEN** the second Skill finishes during Hotori's cinematic and the recording plays during Time Stop
- **THEN** each cast delivers its own hits and the recording preserves the real owner's cooldown
- **AND** neither cast grants off-field Authority or counts as a manual removal input

### Requirement: Independent deployed-object lifetime and activity

Deployed field/summon lifetimes and autonomous attack/heal phases SHALL pause during ordinary cinematics. During active Hotori Time Stop, their lifetimes SHALL advance while autonomous production pauses, except for eligible B2 Vita Buds. Finite counts SHALL be conserved, and expiry or replacement SHALL cancel parked work without resurrection or catch-up.

#### Scenario: A field expires while unable to heal
- **GIVEN** a deployed healing field has two seconds of object lifetime remaining
- **WHEN** Hotori active Time Stop lasts four absolute seconds
- **THEN** the field expires after two seconds without periodic healing and its source-dependent effects end with it
- **AND** release does not deliver suppressed heals or restart that field

#### Scenario: B2 bud uses its normal remaining budget
- **GIVEN** a Vita Bud has a finite remaining lifetime and volley count and living Hotori has B2
- **WHEN** active Time Stop begins
- **THEN** eligible emissions continue, emitted volleys consume their normal count and the lifetime advances
- **AND** Time Stop supplies neither extra volleys nor free lifetime

#### Scenario: Bud without B2 can expire without firing
- **GIVEN** a bud has two seconds of lifetime remaining and Hotori has not unlocked B2
- **WHEN** active Time Stop lasts four absolute seconds
- **THEN** the bud emits no volley and expires at its actual remaining object-lifetime deadline
- **AND** its unused volleys are discarded without a release backlog

#### Scenario: An ordinary cinematic dominates B2
- **WHEN** an ordinary Ultimate cinematic pauses a live B2-eligible bud
- **THEN** both its lifetime and emission phase pause until cinematic release
- **AND** B2 alone cannot bypass that separate cinematic pause

### Requirement: Resource clocks during Time Stop

World-based recovery, recording and refund timers SHALL retain their remainders through cinematic pauses. A reserved [Time Stop](../../../docs/mechanics/characters/hotori/time-stop-resource-and-cooldown.md) budget SHALL drain independently of local hitlag until the actual mode exit. During that mode, Charge reactions SHALL grant no immediate or deferred energy. Unrelated instantaneous grants SHALL retain their own eligibility.

#### Scenario: Ally cinematic extends the recording opportunity
- **GIVEN** a recording window has three seconds remaining and a refund interval has two
- **WHEN** an ally's four-second cinematic executes
- **THEN** both remainders are unchanged and World-based recovery gains nothing from those four seconds

#### Scenario: Charge during the bud exception
- **WHEN** a permitted bud hit qualifies for Charge during active Time Stop
- **THEN** the reaction may be observed but grants zero energy and accumulates no grant for release
- **AND** no grant-dependent guard starts from that suppressed grant

#### Scenario: Finisher closes the active drain
- **WHEN** a legal finisher ends Time Stop before the reserved budget expires
- **THEN** the drain ends at finisher delivery, unused reservation is discarded and paused World timers resume with retained remainders

### Requirement: Disclosed deterministic timer assumptions

Reached timers without a measured native pause rule SHALL use the declared shared default or explicit modeled owner fallback. Reports SHALL retain policy identity and source-versus-assumption provenance. Missing measurements covered by a selected policy SHALL NOT alone make a run incomplete or imply verified native fidelity; unsupported mechanics and execution failures SHALL remain visible.

#### Scenario: Cinematic release field was not serialized
- **WHEN** a supported Ultimate lacks a sourced cinematic-release event
- **THEN** it uses its explicitly declared owner action-completion fallback and records that choice as a modeled rule
- **AND** it cannot silently omit the pause or require an unavailable recording before the bounded model can execute

#### Scenario: Timer remainder is inspected during a pause
- **WHEN** native observations or replay inspection query a paused cooldown or timed modifier
- **THEN** they expose the same remaining value and clock basis used by admission and effect delivery
- **AND** advancing an absolute cursor alone cannot expire a paused world timer

### Requirement: Relative damage-per-second accounting

Canonical team, actor, source and target DPS SHALL use each run's actual relative elapsed seconds in exact native analysis, experiments and comparisons. Studio SHALL additionally receive native absolute DPS for report selection without changing canonical relative values or eligibility. An undefined rate SHALL remain unavailable without fabricated denominators or a success-only subset average. Exports SHALL retain the basis of each value.

#### Scenario: Damage within stopped time
- **GIVEN** a completed trial deals 120000 damage over 120 relative seconds and 140 absolute seconds
- **WHEN** its damage rates and contributions are calculated
- **THEN** canonical team DPS is exactly 1000 and all canonical actor, source and target contributions use the same 120-second denominator
- **AND** the absolute report view uses the 140-second denominator for its displayed rates without changing canonical relative DPS

#### Scenario: Zero relative elapsed duration
- **GIVEN** all targets are defeated during a timer pause before any relative time has elapsed
- **WHEN** the completed combat is reported or compared
- **THEN** damage, absolute duration, pause provenance and completion remain available but relative DPS is explicitly unavailable
- **AND** no infinity, epsilon denominator or absolute-time fallback is presented as relative DPS
- **AND** comparisons or multi-seed DPS statistics requiring that undefined rate remain unavailable
- **AND** a defined absolute report rate does not restore relative comparison eligibility

### Requirement: Compact dual-clock observations

Detailed reports SHALL retain one absolute event stream and recorded timer-pause intervals from which relative event times can be reconstructed. Batch observations SHALL retain both elapsed totals and native summary values for both bases without detailed timelines for every seed. Additional summary data SHALL NOT duplicate detailed reports, event streams, timeline series or static contribution identities. Timer recording SHALL remain event-driven.

#### Scenario: Many trials with one inspectable sample
- **WHEN** a multi-seed run includes repeated timer pauses
- **THEN** each seed retains relative and absolute duration and summary values for statistics, while only the existing detailed sample path retains its complete playback observations
- **AND** the report contains neither a duplicated relative event stream nor periodic frames created solely to sample the timer or shield capacity
- **AND** a basis selection requires no new combat execution or relative damage timeline

#### Scenario: Restore and replay recorded clocks
- **WHEN** a detailed report is exported, restored and replayed
- **THEN** its intervals reconcile absolute minus paused time to relative elapsed time exactly, including a pause clipped by failure
- **AND** malformed or inconsistent clock data is rejected before replacing a valid displayed report

### Requirement: Native report summary time bases

Native report summaries SHALL calculate DPS, retained/granted EPS and gross HPS from the same settled totals divided by each trial's actual relative or absolute seconds. Native SHP SHALL weight active living actor capacity by advancing time in the corresponding basis. Statistics SHALL summarize per-trial values in each basis. A zero denominator SHALL make that basis-dependent value unavailable, even for zero activity.

#### Scenario: Per-trial rates precede aggregation
- **GIVEN** two completed trials each deal 1200 damage, last 10 relative seconds, and last 20 and 30 absolute seconds respectively
- **WHEN** native summary statistics are calculated
- **THEN** relative mean DPS is 120 and absolute mean DPS is 50, from absolute per-trial rates 60 and 40
- **AND** the absolute mean is not calculated as mean damage divided by mean absolute duration
- **AND** minima, maxima, standard deviation and quartiles use the corresponding per-trial values

#### Scenario: Relative shield weighting excludes stopped intervals
- **GIVEN** a trial lasts 10 relative seconds and 20 absolute seconds, with 10000 available shield HP only during its 10 paused absolute seconds
- **WHEN** native summary observations are finalized
- **THEN** absolute SHP is 5000 HP and relative SHP is zero HP
- **AND** grant, depletion, replacement, active-recipient switch, defeat and expiry retain their actual causal boundaries

#### Scenario: Zero relative support denominator
- **GIVEN** a completed trial has positive absolute duration and zero relative duration
- **WHEN** support summary observations are finalized
- **THEN** relative EPS, granted EPS, HPS and SHP are unavailable and supported absolute values remain inspectable
- **AND** an aggregate requiring an unavailable value does not omit that seed or substitute an epsilon denominator

#### Scenario: No pause control
- **WHEN** a supported completed trial contains no mode-timer pause and has positive duration
- **THEN** both summary bases agree for DPS, EPS, HPS and SHP
- **AND** changing the report basis cannot change damage, grants, healing, admitted inputs, event order or completion

### Requirement: Reaction-qualified Support Skill entry

Qualified explicit and implicit switches SHALL attempt Support once with no independent cooldown. Standard entry SHALL spend outgoing Cycle once. The first original Support hit on the locked target SHALL trigger the [reaction](../../../docs/mechanics/shared/cycles-and-break.md#switch-ownership-blossom-and-hexed) and its observers once if the target survives. Substitute Support SHALL follow the same contact rule. Readiness SHALL check the same guards without changing state.

#### Scenario: Consecutive qualified entries
- **GIVEN** the party can fund two qualifying reaction switches into the same character less than 15 seconds apart and all switch and action locks permit them
- **WHEN** both switches are admitted
- **THEN** each pays the outgoing Cycle cost once and admits one incoming Support Skill
- **AND** elapsed time since the first Support Skill adds no cooldown gate to the second

#### Scenario: Multiple packets and recipients
- **WHEN** a paid Support hits its locked target repeatedly and also hits a second dummy
- **THEN** the first connection on the locked target starts one reaction and its duration

#### Scenario: No Support contact
- **WHEN** a switch pays for a Support that never connects to the locked target
- **THEN** no switch reaction, participation buff or reaction count is produced
- **AND** an ordinary attack or playback cannot trigger it later

#### Scenario: Unqualified entry or same-character switch
- **GIVEN** a switch cannot trigger a qualifying reaction, or a command selects the actor already on field
- **WHEN** the command is processed
- **THEN** it produces no Support Skill, Support cast effects or reaction cost

#### Scenario: Read Support availability
- **GIVEN** a pending choice of incoming actor and the settled state used for switch qualification
- **WHEN** the script inspects Support readiness
- **THEN** readiness reflects the same qualification and incoming action guards used for the corresponding switch
- **AND** inspection changes no Cycle, target state, pending effects or RNG

### Requirement: Reaction payment overrides

A qualified [free entry](../../../docs/mechanics/characters/lacrimosa/action-damage.md#free-support-entry) SHALL take priority over ordinary Cycle payment. It SHALL consume its permission once and preserve normal reaction, overlap and Support rules. Its cooldown SHALL govern only the free entry.

#### Scenario: Both payment paths qualify
- **GIVEN** the incoming actor has a live free entry and the outgoing actor has full Cycle
- **WHEN** a qualifying switch is admitted and its Support connects
- **THEN** the reaction and Support each occur once, the outgoing pool stays full and any eligible Discord resolves

#### Scenario: Permission has expired or is on cooldown
- **WHEN** the same switch occurs without a live permission
- **THEN** a funded standard reaction spends the normal cost
- **AND** insufficient Cycle permits only ordinary entry without the reaction or Support

### Requirement: Complete owner Support Skill effects

Every supported character SHALL resolve its Support Skill at the effective QTE level with its owner-specific action timing, packets, recipients, resource effects and follow-ups. The engine SHALL retain each effect's source, causal order and owner-specific level rules. An unresolved reached dependency SHALL remain visible and prevent the affected run from being counted as a successful comparison.

#### Scenario: Independently leveled damage and healing
- **GIVEN** a healing Support Skill with damage and heal components that scale with its QTE talent
- **WHEN** a qualified switch admits the skill
- **THEN** its damage and healing use the effective QTE level with their own target rules and delivery times
- **AND** any independently scaled follow-up retains its own talent and source

#### Scenario: Owner-specific Resonance 3
- **GIVEN** two characters with the same purchased QTE level and three selected awakening effects
- **WHEN** one character's Resonance 3 lists QTE and the other's Resonance 3 lists other talents
- **THEN** the first receives its specified QTE upgrade within the legal effective range and the second uses its purchased QTE level

### Requirement: Ordered automatic field-entry actions

Field entry SHALL start no ordinary attack on its own. Earned entry actions SHALL retain their own prerequisites, timing and costs. An automatic action queued after Support, such as [Phantom Step](../../../docs/mechanics/characters/daffodil/action-damage.md), SHALL wait for its full animation.

#### Scenario: Plain switch
- **GIVEN** the incoming character has no qualified Support or other earned entry action
- **WHEN** the switch is admitted and the player issues no attack input
- **THEN** the character enters with no automatic ordinary attack, attack effects or recovery

#### Scenario: Two automatic actions qualify
- **WHEN** a reaction switch qualifies for Support and an earned follow-up entry action
- **THEN** the second action starts automatically at Support completion and consumes its entry charge once
- **AND** if only one action qualifies, that action runs alone

### Requirement: Player inputs respect cinematic release

Except for an Ultimate interrupting its own Elyms Skill pause, player inputs that cancel a live animation SHALL wait for their applicable action gate and the end of every active finite cinematic pause. Outside that exception, live source and its replays SHALL wait for cinematic release even when ordinary recovery ends first.

#### Scenario: An adjacent source input can cancel after the pause
- **GIVEN** a finite cinematic has a native cancel window for the next directly authored input
- **WHEN** the cancel window opens before the cinematic releases
- **THEN** the input executes at the release boundary if it still passes admission
- **AND** the world timer stays paused through that boundary

#### Scenario: An input mode does not bypass the pause
- **WHEN** a player uses a swap, attack, ability, jump, dodge, or another input to cancel a live animation outside the exception
- **THEN** the same cinematic release gate applies to that input

#### Scenario: The later gate controls execution
- **GIVEN** a finite cinematic releases before the next input's native cancel or recovery gate
- **WHEN** the following input is scheduled through the source runner
- **THEN** it waits until its later native gate and obeys ordinary cooldown and resource checks

#### Scenario: A direct command attempts to cancel during the pause
- **GIVEN** outside the exception a native cancel gate has opened while a finite cinematic pause remains active
- **WHEN** a timestamped player command attempts to cancel it before cinematic release
- **THEN** admission rejects the command and leaves the pause active

### Requirement: Redirect Skill continuation after an early switch

An admitted early switch SHALL transfer control while the outgoing Skill continues. Pending work SHALL retain source cast, ownership, targeting, clocks and causal ordering. Costs and cooldowns SHALL settle once. Normal entry and action checks SHALL apply. A copied Devilish Gift form SHALL block re-entry until the later of personal cooldown and modeled transformation end. Explicit and implicit early returns SHALL fail as cooldown violations without waiting.

#### Scenario: The outgoing Skill still has requests to issue
- **GIVEN** a living outgoing actor has a continuing Redirect Skill with a later damage or effect request due after its switch opening
- **WHEN** an eligible ally takes the field and acts before that request is due
- **THEN** the outgoing Skill issues the request once at its own modeled deadline with its original actor and cast identity
- **AND** the incoming actor's action follows its own clock and admission rules
- **AND** later damage, cooldowns, resource grants, and field time appear on the existing combat-time axis

#### Scenario: Field exit and interruption have distinct effects
- **GIVEN** an eligible Redirect Skill is still casting
- **WHEN** a real early switch is admitted
- **THEN** ordinary field-exit effects settle while the continuing cast retains its eligible work
- **AND** subsequent valid interruption, source defeat, combat end, or explicit owner conditions still govern pending work and independent deliveries

#### Scenario: Rejected and no-op switches leave the cast intact
- **WHEN** a proposed switch is rejected or selects the current actor
- **THEN** the cast retains its current progress and pending work without starting a second cast or applying any field-exit effect

#### Scenario: Returning to a copied form
- **GIVEN** personal switch cooldown has expired while the copied form is still active off field
- **WHEN** an input attempts to switch back before the form deadline
- **THEN** the run is incomplete at that press without field transfer or entry effects
- **AND** an otherwise eligible return at the deadline succeeds before full recovery

### Requirement: Damage owner of an Esper Cycle switch

For switch-admitted Blossom, Scorch and Nova, damage SHALL belong to the participant with the higher pre-mitigation score at admission: their level's reaction base times their live [Cycle Intensity factor](../../../docs/mechanics/shared/damage-and-stat-zones.md#4-esper-cycle-effects). Exact ties SHALL favor the incoming actor. The reaction SHALL capture the winner's stats and retain both participants for provenance and participation effects.

#### Scenario: Level changes the winner
- **GIVEN** a level-80 outgoing actor with 162 Cycle Intensity and a level-70 incoming actor with 360 Cycle Intensity can trigger Blossom
- **WHEN** the switch is admitted
- **THEN** the outgoing actor's higher reaction base outweighs the incoming actor's higher Cycle Intensity, so the outgoing actor owns the Blossom

#### Scenario: The switch entrants tie
- **GIVEN** both participants have exactly the same pre-mitigation reaction score
- **WHEN** their qualified Blossom, Scorch or Nova switch is admitted
- **THEN** the incoming actor owns the reaction and the outgoing actor pays the applicable Cycle cost

### Requirement: Element and resistance for Blossom and Scorch

Blossom pistils SHALL deal the captured owner's element and use that element's resistance channel. Chaos Scorch SHALL apply the damage owner's eligible live Chaos RES ignore through the shared resistance zone.

#### Scenario: Blossom hits a Hexed dummy
- **GIVEN** a dummy with distinct Cosmos and Anima resistances is affected by Hexed
- **WHEN** a Cosmos-owned or Anima-owned Blossom pistil damages the dummy
- **THEN** the hit uses the captured element and its resistance
- **AND** neither pistil creates a Hexed follow-up

#### Scenario: Resistance ignore from equipment
- **GIVEN** the owner of a Chaos Scorch has an active Chaos RES ignore bonus
- **WHEN** Scorch ticks while another actor is on field
- **THEN** the resistance calculation uses the damage owner's bonus

### Requirement: Unavailable Hexed inputs

The simulator SHALL surface a failed Hexed status or live Cycle Intensity query as an execution error when that query is reached.

#### Scenario: The damage actor has an invalid live stat result
- **GIVEN** eligible HP damage to a Hexed target
- **WHEN** the runtime cannot resolve the damage actor's live stats for the follow-up
- **THEN** execution surfaces the query error without substituting a zero Cycle Intensity bonus

### Requirement: Team reaction observers

A team reaction SHALL notify eligible passives even when their owner is off field and neither switch participant. A locked passive SHALL leave the underlying reaction intact.

#### Scenario: An off-field observer qualifies
- **WHEN** two allies trigger a qualifying reaction while a living observer has its team passive unlocked
- **THEN** the observer receives the specified effect once under its own refresh rules

#### Scenario: An observer is below its required breakthrough
- **GIVEN** an eligible Discord overlap and a target with a Break profile
- **WHEN** [Blade Draw](../../../docs/mechanics/characters/daffodil/action-damage.md) is still locked
- **THEN** Discord settles its ordinary gauge deduction without that capacity reduction

### Requirement: Remora reapplication

Direct and periodic Remora applications SHALL preserve their source, apply live team enhancements and report the active duration remaining immediately before refresh. Passive reapplications SHALL remain distinct from paid Esper Cycle switches.

#### Scenario: Delayed application refreshes a live target
- **WHEN** a delayed Remora application reaches a target with an active Remora
- **THEN** eligible listeners receive the previous remainder before the new deadline takes effect
- **AND** a source excluded from retriggering its own enhancement schedules no recursive application
- **AND** the application adds no paid switch to the reaction counters

#### Scenario: Initial application
- **WHEN** the previous status is absent or has expired
- **THEN** listeners receive no active remainder

### Requirement: Hexed follow-up eligibility

While Hexed is active, only applied Anima or Incantation HP damage from outside the reaction damage category SHALL be eligible to create a Hexed follow-up on a surviving target.

#### Scenario: An ordinary hit lands on a Hexed dummy
- **GIVEN** a surviving Hexed dummy and a damage actor with zero Cycle Intensity and the base Hexed coefficient
- **WHEN** an ordinary Anima or Incantation hit removes 1000 HP
- **THEN** the hit creates one Hexed follow-up for 200 damage

### Requirement: Nova timers by damage owner

On each living dummy, the simulator SHALL keep one independent Nova per damage owner. Each application SHALL schedule Mental damage at five world seconds and expiry at 5.1 world seconds. Reapplication by the same damage owner SHALL immediately settle that owner's pending Mental damage once and replace the timer.

#### Scenario: An owner reapplies before the first packet
- **GIVEN** a damage owner applies Nova at time zero to a dummy that survives both packets
- **WHEN** the same owner reapplies Nova at two world seconds
- **THEN** the two Mental packets are delivered at two and seven world seconds

#### Scenario: Another owner applies Nova
- **GIVEN** a damage owner applies Nova at time zero to a dummy that survives both packets
- **WHEN** another damage owner applies Nova to the same dummy at two world seconds
- **THEN** the first owner's Mental packet lands at five world seconds and the second owner's at seven

### Requirement: Nova status end

The dummy SHALL remain afflicted while any owner's Nova is active. Only natural expiry of the last Nova on a living dummy SHALL trigger effects that require the target's Nova status to end.

#### Scenario: An earlier Nova ends and the target remains afflicted
- **GIVEN** two Novas are applied at zero and two world seconds on a dummy that survives both
- **WHEN** the earlier Nova either detonates early on same-owner replacement or expires with another Nova active
- **THEN** the target retains the Nova status
- **AND** eligible status-end effects run only at 7.1 world seconds if the target receives no further Nova

### Requirement: Packet recipients and resource settlement

A delivered packet SHALL respect its [owner's](../../../docs/mechanics/characters/README.md) target scope, selection time and cap. Ordinary connected-hit Charge and Cycle SHALL settle once per qualifying group with positive HP loss. Break SHALL settle independently on each eligible target. Separate scripted grants SHALL retain their own trigger and recipient rules.

#### Scenario: Area packet with a capped recipient list
- **GIVEN** an area packet prioritizes the designated living target and fills remaining slots in declaration order
- **WHEN** more living dummies qualify than the packet allows
- **THEN** delivery respects the cap and skips defeated recipients
- **AND** multiple positive contacts grant resources once with each recipient's efficiency, carry and capacity
- **AND** each affected dummy with a Break profile receives its own gauge contribution

#### Scenario: Admission fills an existing pool
- **WHEN** an admitted effect fills Cycle to capacity
- **THEN** it credits only the missing amount once, including on replay
- **AND** a failed admission grants nothing and a full pool gains no duplicate credit

#### Scenario: An active actor gains Ultimate Energy
- **WHEN** an eligible combat grant reaches the active recipient
- **THEN** applicable grant observers receive that grant with its source and recipient
- **AND** observing the grant does not repeat the underlying payment or hit

### Requirement: Cast markers and continuing effects

A cast-bound effect SHALL resolve at its own marker with the original owner and trigger predicate. Interruption SHALL cancel uncommitted work. Independent effects SHALL follow their own clocks and removal rules across switches and continuing cycles.

#### Scenario: Cast marker before first damage
- **WHEN** a cast reaches a once-per-cast marker and later misses all targets
- **THEN** the cast effect is applied once and hit-dependent effects receive no positive contact
- **AND** interruption before the marker prevents the cast effect

#### Scenario: A summon is replaced
- **WHEN** a summon with pending generation-bound work is replaced
- **THEN** stale requests cannot execute under the new generation
- **AND** independent deliveries retain their own source, captured inputs and live stat sampling points

### Requirement: Supported combat and incomplete runs

Combat execution SHALL use the supported [mechanics](../../../docs/mechanics/README.md) for reached inputs. Scenario contracts and reports SHALL omit hypothesis declarations and acceptance fields. A reached unsupported damage dependency SHALL prevent a successful result.

#### Scenario: Supported execution
- **WHEN** a legal action resolves against supported targets with a supported build
- **THEN** the report contains the settled combat results without hypothesis metadata

#### Scenario: A reached dependency lacks a supported implementation
- **WHEN** an executed action reaches an unsupported damage dependency
- **THEN** the engine reports the unsupported dependency and the run is ineligible for a successful comparison

#### Scenario: Effective resistance is negative
- **GIVEN** applicable resistance reduction leaves effective resistance `R < 0`
- **WHEN** direct damage, reaction damage, Break damage or a formula check evaluates that resistance
- **THEN** all four paths use the same [rational negative-resistance factor](../../../docs/mechanics/shared/damage-and-stat-zones.md#resistance)

### Requirement: Actor inspection observations

Detailed combat timelines SHALL record general actor stats and additional live owner counters as exact per-slot observations. General stats SHALL exclude packet-specific and target-specific modifiers.

#### Scenario: Inspect a counter without a standalone pool
- **WHEN** a detailed run records Jiuyuan gaining Rose Pact Bullets
- **THEN** the initial inspection includes her starting stock and the changed slot reports the balance visible to script queries at the committed boundary
- **AND** unchanged slots retain their previous inspection without repeated entries

### Requirement: Inspect effective hit factors

An explicit inspection of a completed source run SHALL preserve [settled hit order](reference.md#reports-failures-and-horizon), exact damage, rounding, targeting and RNG. It SHALL expose the effective inputs used for direct damage, including the actual scaling base, coefficient, applicable bonuses, mitigation and critical outcome.

#### Scenario: Conditional modifiers apply
- **WHEN** a packet changes its coefficient or replaces the scaling base
- **THEN** inspection returns the effective factors and only the applicable bonus contributions for that hit

#### Scenario: Other settlement paths
- **WHEN** a hit bypasses direct evaluation
- **THEN** retain its result and position without attributing the standard formula to it

### Requirement: Personal switch cooldown

Each real switch SHALL start a [re-entry cooldown](../../../docs/mechanics/shared/action-timing.md) on the departing character. Public swaps use 900,000 µs of absolute time with no global cooldown. Explicit and implicit swaps SHALL check the incoming character at the actual press after applicable delays and independently respect outgoing action restrictions. Failed switches and inputs without a field transfer SHALL leave personal cooldowns unchanged.

#### Scenario: Another ally is available immediately
- **GIVEN** A switches to B at time zero with no action locks or automatic entry actions
- **WHEN** B switches to a ready C with a 200 ms swap delay
- **THEN** C enters at 200 ms and A remains unavailable until 900 ms of absolute time

#### Scenario: Return before the deadline
- **WHEN** a player in strict mode attempts to bring A back 899,999 µs of absolute time after A left
- **THEN** the switch fails with the cooldown deadline and the script reports an incomplete run without waiting or triggering entry effects

#### Scenario: Delay reaches the deadline
- **GIVEN** A left 700 ms ago with no other restrictions
- **WHEN** a subsequent input switches to A with a 200 ms swap delay
- **THEN** A can enter at exactly 900 ms after exit

#### Scenario: The return cooldown expires during a pause
- **GIVEN** A leaves and the incoming character starts an Ultimate or Time Stop that pauses World time for longer than 900 ms
- **WHEN** the action permits switching again and A is otherwise eligible
- **THEN** A can return immediately even if fewer than 900 ms of World time have elapsed since exit
- **AND** cooldown expiry alone cannot release an active switch restriction

#### Scenario: Relaxed implicit return
- **WHEN** a relaxed input requires A to return 899,999 µs after leaving and no other restrictions apply
- **THEN** the switch waits 1 µs before entering and the selected action proceeds from the updated state

### Requirement: Skill departure at commitment

Each [Redirect Skill](../../../docs/mechanics/shared/action-timing.md#redirect-skill-swaps) SHALL allow a real switch from commitment without waiting for Jump, Move or recovery. Admission SHALL honor explicit switch restrictions, required hold or release input, cinematic release and independent switch delay. Other follow-up inputs SHALL retain their own windows.

#### Scenario: Unrestricted Skill
- **WHEN** the next input switches away from an unrestricted tap Skill
- **THEN** direct and source-driven switches can transfer at commitment with zero switch delay
- **AND** a configured switch delay offsets the press once

#### Scenario: A separate restriction outlasts the opening
- **GIVEN** a Skill with a live switch restriction or cinematic
- **WHEN** a switch is attempted before release
- **THEN** admission remains blocked until applicable restrictions clear

#### Scenario: Explicit timing for one variant
- **GIVEN** one variant has a direct switch restriction and another opens immediately
- **WHEN** the first variant is admitted without a longer restriction
- **THEN** a switch one microsecond before its override fails with the recovery diagnostic
- **AND** the switch at the override is eligible regardless of the other variant's opening

### Requirement: Deliberate Ultimate interruption

An available same-owner Ultimate SHALL be able to interrupt a Skill or attack before its normal follow-up gate. Admission SHALL check costs, cooldowns and owner restrictions. Execution SHALL keep settled work and independent deliveries, cancel remaining cast work and end only an interrupted Elyms Skill pause.

#### Scenario: Immediate Ultimate during Elyms Skill
- **WHEN** Elyms starts her Ultimate at the same timestamp as her second or third Skill
- **THEN** the outgoing pause ends at that timestamp and the Ultimate pause applies once
- **AND** later interrupted contacts do not land

### Requirement: Shinku idle time across switches

[Menacing Gaze](../../../docs/mechanics/characters/shinku/action-damage.md#combat-state-and-effects) SHALL count idle World time from combat start or Shinku's latest qualifying attack across switches. Without A3, leaving the field SHALL clear activation and stacks. Entry SHALL skip all missed grants and preserve the modeled periodic phase.

#### Scenario: First entry after several ticks
- **GIVEN** A0 Shinku starts off field and remains idle
- **WHEN** she enters after 4.75 World seconds
- **THEN** Menacing Gaze is active with zero stacks
- **AND** she gains one stack at 5 World seconds if she remains on field and idle

#### Scenario: Return during the idle delay
- **WHEN** A0 Shinku leaves and returns 1.5 World seconds after attacking
- **THEN** with no further attacks she activates Menacing Gaze after another 0.5 World seconds and gains her first stack one second later

#### Scenario: Off-field growth with A3
- **WHEN** Shinku with A3 remains idle off field for the first four World seconds
- **THEN** she holds two stacks on entry

### Requirement: Sequential contacts in source actions

Live scripts and replay SHALL resolve each modeled sequential contact at its [owner timing](../../../docs/mechanics/shared/action-timing.md), evaluating hit effects against the state reached at delivery. Simultaneous emissions and recipients SHALL retain their shared deadline and deterministic order.

#### Scenario: An Ultimate cuts a Skill between hits
- **GIVEN** Shinku has enough Defiant Spirit to use her Ultimate
- **WHEN** she uses it 200 ms into an ordinary Skill
- **THEN** only the first Skill hit and its effects settle
- **AND** replay preserves the same result

#### Scenario: A Skill continues after a redirect
- **WHEN** Shinku switches out immediately after committing her ordinary Skill against two surviving targets
- **THEN** both receive the three contacts at matching deadlines across targets
- **AND** each contact grants at most one share of personal energy

### Requirement: Blossom projectile flight

Each original and copied [Blossom](../../../docs/mechanics/shared/cycles-and-break.md#blossom) pistil SHALL travel for 500000 microseconds of Bud activity time after launch. Damage and hit effects SHALL use the preserved source and resolve at impact. Bud cleanup SHALL cancel only future launches.

#### Scenario: The final copy shot outlives its bud
- **WHEN** a copy fires its last pistil and expires at the same instant
- **THEN** the last pistil still hits eligible targets 0.5 activity seconds later

#### Scenario: Charge eligibility changes in flight
- **WHEN** a pistil launches before a target gains Remora and lands while Remora is active
- **THEN** the active recipient at impact can trigger Charge subject to the existing cooldowns and suppressions

### Requirement: Copied Blossom timing and live mitigation

[Iroi's Mirror Image](../../../docs/mechanics/characters/iroi/action-damage.md) SHALL use its own first launch delay and repeat interval. Original and copied [Blossom](../../../docs/mechanics/shared/cycles-and-break.md#blossom) hits SHALL apply the preserved owner's live general DEF Ignore at impact.

#### Scenario: An uninterrupted copy
- **WHEN** Iroi creates a copy and its activity proceeds without interruption or replacement
- **THEN** the copy launches twenty shots on its own schedule even if the original expires

#### Scenario: A party bonus expires
- **WHEN** the owner's DEF Ignore expires between two impacts from one generation
- **THEN** only the earlier hit benefits from that bonus and both hits retain their original owner and Cycle Intensity

### Requirement: Lone Stride hit timing

[Shinku's Lone Stride](../../../docs/mechanics/characters/shinku/action-damage.md) SHALL grant the ATK stack and start its cooldown at eligible Charge activation. Damage and on-hit resources SHALL resolve after the timed effect.

#### Scenario: Charge precedes a stance change
- **WHEN** Shinku enters Surging Crimson after Charge and before the delayed hit connects
- **THEN** the connected emission credits Fading Reason once across its targets
- **AND** the prior Charge event gives no early hit credit to Shinku

### Requirement: Contact and continuation timing for earned actions

A qualifying original Support hit on the locked target SHALL use [Diabolos](../../../docs/mechanics/sets/diabolos/passive.md) participation damage for that contact. An independent Black Tome activation SHALL preserve [Daffodil's earned sequence](../../../docs/mechanics/characters/daffodil/action-damage.md). A [Zankou hold](../../../docs/mechanics/characters/zankou/action-damage.md) SHALL use the opener's eligible branch window. Source and replay SHALL agree on the resulting hits and costs.

#### Scenario: First qualifying Chaos contact
- **WHEN** a Diabolos wearer's Support connects to initiate Scorch or Nova
- **THEN** its triggering Chaos hit uses powered ignore and normal post-contact rules determine persistent effects

#### Scenario: Overlapping activation and departure
- **WHEN** a ready book overlaps charged Support and the player switches after Phantom Step starts
- **THEN** the automatic step spends one charge and its remaining hits can land off field
- **AND** an admitted Skill replacing Support before the transition instead prevents that Step

#### Scenario: Held branch before an exact Skill
- **WHEN** a qualifying hold reaches its branch gate before a scheduled Skill
- **THEN** the second stage begins at the branch gate and the Skill checks that stage's own permission

#### Scenario: Ordinary entry before branch commitment
- **WHEN** a fresh held Reality Normal is followed by a ready Skill at 483333 µs
- **THEN** the two opening contacts land and ordinary entry replaces the pending branch

#### Scenario: Enhanced entry before the heavy strike
- **WHEN** a fresh held Reality Normal is followed by a ready Skill at 833333 µs
- **THEN** the three light branch contacts land and enhanced entry interrupts the heavy strike

#### Scenario: Automatic entry preserves the heavy strike
- **WHEN** a ready Skill automatically follows a held Reality Normal
- **THEN** the heavy strike lands before enhanced entry replaces the held attack

### Requirement: Good Boy upgrade on attempted Suppress

[Good Boy](../../../docs/mechanics/weapons/good-boy/passive.md) SHALL upgrade its live team ATK bonus once after the wearer's Sakiri Ultimate attempts Suppress on a surviving target, including an immune target. The original 20 World second deadline SHALL remain unchanged.

#### Scenario: Suppress blocked by immunity
- **WHEN** the first connected Ultimate hit attempts Suppress against a living immune target
- **THEN** the hit uses the initial weapon bonus and subsequent hits use the upgraded bonus until expiry
- **AND** the attempt produces neither a control application nor Impish Trick

#### Scenario: Multiple targets
- **WHEN** one Ultimate reaches both immune and controllable targets
- **THEN** only the controllable target receives Suppress and the team receives a single weapon upgrade

### Requirement: Rose Pact periodic damage by planting source

When an original or copied Pistil owned by another character plants [Jiuyuan's Rose Pact](../../../docs/mechanics/characters/jiuyuan/action-damage.md#rose-pact), the model SHALL use level 1 for its periodic coefficient with Jiuyuan's applicable modifiers. Jiuyuan's own plantings and all settlements SHALL use her effective Normal level. A live Seed or Bud SHALL retain its original periodic coefficient on reapplication.

#### Scenario: An ally owns the planting Pistil
- **GIVEN** Jiuyuan has Normal 9, A2 and her second Blossom passive
- **WHEN** another character's Pistil plants a Pact while Jiuyuan is active
- **THEN** its periodic coefficient is 30% of Jiuyuan's ATK and its natural settlement coefficient is 185.1%

#### Scenario: Jiuyuan owns the planting Pistil
- **GIVEN** Jiuyuan has Normal 9, A2 and her second Blossom passive
- **WHEN** her Pistil plants a Pact while she is off field
- **THEN** the periodic coefficient is 55.6% of her ATK

#### Scenario: A Skill hits an existing Pact
- **WHEN** Jiuyuan's Skill hits a target with a live Pact planted by an ally's Pistil
- **THEN** the Pact keeps its level 1 periodic coefficient and its original deadline

### Requirement: Grounded Normal after Critical Riposte

Live scripts and replay SHALL use the outgoing Critical Riposte's [follow-up window](../../../docs/mechanics/shared/action-timing.md#follow-up-inputs) for the next eligible grounded Normal. Reached owner pauses SHALL shift the window. An expired or interrupted Riposte SHALL grant no continuation.

#### Scenario: An immediate attack continues into Normal 3
- **WHEN** Nanally, Mint or Daffodil performs a Critical Riposte and immediately attacks again
- **THEN** the next Normal uses stage 3 and subsequent inputs continue from that stage
- **AND** the Normal stage query at the opening agrees with the attack

#### Scenario: Form and avatar select the destination
- **WHEN** a grounded Normal follows a Critical Riposte within its active window
- **THEN** ordinary Blackbird continues at stage 2 and transformed Blackbird at stage 3
- **AND** armed female Zero continues at stage 2 and armed male Zero at stage 1

#### Scenario: A late press restarts the chain
- **WHEN** the Riposte follow-up window has closed and ordinary recovery has finished
- **THEN** the next plain Normal starts at stage 1

### Requirement: Mental settlement and distribution

Direct Mental damage and standard Nova SHALL use the recipient's Mental resistance at delivery under the [damage rules](../../../docs/mechanics/shared/damage-and-stat-zones.md#resistance). Studio trials SHALL measure each owner's settled rounded Mental damage in both DPS time bases with the same availability as owner DPS.

#### Scenario: Independent channel
- **WHEN** the target changes from 30% to 10% Mental resistance without any other changes or reductions
- **THEN** the resistance factor for both direct Mental damage and standard Nova changes from 0.7 to 0.9 and Psyche damage is unchanged

#### Scenario: Mental contributions
- **WHEN** an actor delivers 30 direct Mental damage, 20 Mental reaction damage and 50 other damage over two relative seconds
- **THEN** the actor contributes 25 Mental DPS within 50 total relative DPS

### Requirement: Burst Overclock counts allied summons individually

[Exe's Burst Overclock](../../../docs/mechanics/characters/exe/action-damage.md) SHALL grant one stack per eligible allied summon hit with positive HP loss, up to two per summon and four per battle. Refreshing a live summon SHALL preserve its spent allowance. Creating a new summon SHALL give it a fresh allowance even when its ability is replayed.

#### Scenario: An ally returns to Regression
- **GIVEN** Iroi and Exe start with Iroi active and her Gun lamb grants Exe two stacks
- **WHEN** Ivory Dream temporarily restores Exe and the returning lamb deals damage twice after Dream ends
- **THEN** Exe reaches four stacks under the model that restoration removes the original lamb
- **AND** reversing the declarations preserves stack times and damage for both actors

#### Scenario: Hootie stays on the field
- **GIVEN** Hootie has already contributed two stacks
- **WHEN** Haniel refreshes its duration and it deals more Ensemble damage
- **THEN** it grants no additional stacks

#### Scenario: Hotori replays a Skill after expiry
- **GIVEN** an expired Hootie supplied the only two stacks
- **WHEN** Hotori replays Haniel's Skill and the new Hootie lands two damaging Ensemble hits
- **THEN** Exe reaches four stacks

### Requirement: Nitsa's replacement inputs and converted stacks

[Nitsa](../../../docs/mechanics/characters/nitsa/action-damage.md) SHALL spend 100 Scattered Thoughts to replace Sow Fear with Hyperempathy and earn up to three Condensed Emotion through Dread Manifest. Checkmate and Fractured Psyche SHALL spend the same store. Unraveled Alter Ego SHALL use the live Reforged Self and Renewed Resolve counts at cast for their respective Psyche and Mental enhancements and consume them at completion.

#### Scenario: Convert on field
- **GIVEN** Nitsa has 100 Scattered Thoughts and no Ultimate enhancements
- **WHEN** she uses Skill to enter Hyperempathy, completes three Dread Manifest attacks and holds Normal
- **THEN** Checkmate benefits from all three buff thresholds during its own attacks
- **AND** she finishes with three Renewed Resolve and no Condensed Emotion or Reforged Self

#### Scenario: Convert after departure
- **GIVEN** Nitsa leaves with two Condensed Emotion
- **WHEN** an ally casts a qualifying multi-hit Redirect Skill and later uses a Normal
- **THEN** Fractured Psyche consumes one stack for the cast, grants one Reforged Self and leaves one Condensed Emotion available on return
- **AND** the unused Dread Manifest sequence cannot resume without rebuilding Scattered Thoughts

#### Scenario: Charge after a completed spend
- **GIVEN** Nitsa has three Condensed Emotion
- **WHEN** Lockdown hits during a running Sow Fear cooldown
- **THEN** it reduces the cooldown without building Scattered Thoughts at the cap
- **AND** after spending one Emotion off field she can build Thoughts again
- **AND** converting the remainder with Checkmate clears accumulated Thoughts and leaves the running cooldown intact

#### Scenario: Holding from rest
- **GIVEN** Nitsa has two or three Condensed Emotion and no open combo, Dodge or attack
- **WHEN** a sustained Normal starts Checkmate
- **THEN** the first Lockdown contact precedes the held branch and its second contact is cancelled
- **AND** Checkmate pauses the World clock once at the branch and converts the remaining Emotion on completion

#### Scenario: Holding without Emotion
- **GIVEN** Nitsa has zero Condensed Emotion and no open combo
- **WHEN** she holds Normal
- **THEN** both Lockdown 1 contacts remain available
- **AND** she gains ordinary Scattered Thoughts without a Checkmate pause or conversion

#### Scenario: Dread Manifest's direct transition
- **WHEN** Nitsa holds Normal for 300 ms within the final Dread Manifest's direct transition
- **THEN** Checkmate can start directly with no new Lockdown opener
- **AND** a shorter hold cannot use that early transition

#### Scenario: Haniel's Redirect Skill connects
- **GIVEN** Nitsa is off field with Condensed Emotion when Haniel uses Skill
- **WHEN** the first qualifying direct damage from the throw lands
- **THEN** Fractured Psyche spends one Emotion at that contact and uses the active ATK bonuses
- **AND** additional targets and later contacts of the same cast cannot repeat the spend
- **AND** an interruption before any such contact leaves the Emotion available

### Requirement: Nitsa's Psyche reactions

With her first breakthrough passive unlocked, Nitsa SHALL reward a Support-triggered Psyche cycle once per 18 seconds and participate in Nova settlement independently of the Support cooldown. Only the largest eligible capped settlement SHALL occur and its reapplication SHALL NOT chain.

#### Scenario: Ally triggers a Psyche cycle
- **GIVEN** Nitsa is off field with her passive ready
- **WHEN** an ally triggers a Psyche cycle by Support and a second qualifying Support connects ten seconds later
- **THEN** only the first grants Nitsa and the active ally the Psyche and Mental bonuses and two Mental Skill hits each

#### Scenario: Competing Nova enhancements
- **GIVEN** a Nova ends with 10000 eligible damage and both Nitsa and Blackbird eligible below their caps
- **WHEN** the two enhancements compete
- **THEN** only Blackbird’s 20% settlement deals 2000 additional Mental damage
- **AND** the renewed Nova cannot produce a further reapplication

#### Scenario: Nitsa settles Nova alone
- **GIVEN** Nitsa has unlocked her first passive and no other Nova enhancement is present
- **WHEN** Nova ends with 10000 eligible damage below her cap
- **THEN** Nitsa deals 1200 additional Mental damage once, unaffected by further damage modifiers

### Requirement: Haniel's team ATK grants

[Haniel](../../../docs/mechanics/characters/haniel/action-damage.md) SHALL grant Hootie's flat team ATK at creation before its associated impact. Paranormal Ace SHALL add both the base ATK contribution at effective Skill rank and the flat contribution at effective Ultimate rank. Each bonus SHALL retain its own lifetime.

#### Scenario: An unbuffed throw connects twice
- **GIVEN** Haniel has no Hootie or Ace
- **WHEN** her Skill connects at startup and on the throw
- **THEN** the first hit uses her initial ATK and the second includes Hootie's grant
- **AND** an interruption before the throw prevents this new grant

#### Scenario: Different effective talent levels
- **GIVEN** Haniel has 1000 base ATK, effective Skill level 6 and effective Ultimate level 4
- **WHEN** she activates Ace with Hootie present
- **THEN** Hootie contributes 150 ATK and Ace contributes another 150.13 ATK to each team member
- **AND** the Ultimate hit still uses its level 4 damage rate

### Requirement: Blow up the Crowd across field changes

[Blow up the Crowd](../../../docs/mechanics/weapons/bit-game/passive.md) SHALL retain its activated Psyche bonus and earned Psyche stacks on wearer damage after departure. Re-entry SHALL clear earned Psyche and ally ATK stacks. Each eligible damage event SHALL check its stack cooldown after the cue delay.

#### Scenario: A delayed attack lands after departure
- **GIVEN** a T1 wearer has gained one Psyche stack
- **WHEN** the wearer leaves and deals delayed Psyche damage
- **THEN** that damage includes 14 percentage points of Psyche bonus
- **AND** after returning the wearer starts with 12 points again

#### Scenario: The wearer begins on the bench
- **WHEN** a wearer deals Psyche damage before their first field entry
- **THEN** the front bonus is absent and the active ally receives the applicable off-field benefits

#### Scenario: Two simultaneous targets
- **WHEN** an eligible attack connects on two targets with a ready stack cooldown
- **THEN** both hits use the pre-grant stats
- **AND** only one stack is granted after the delay

### Requirement: Source-scoped authored penetration

Direct damage, elemental reaction damage, standard Mental Nova and Break contributions SHALL apply the damage owner's authored penetration for the resolved resistance channel in addition to eligible existing effects. Original target values SHALL remain unchanged. True damage and fixed settlements that bypass resistance SHALL remain unaffected.

#### Scenario: Personal penetration does not alter other owners
- **GIVEN** two owners attack a target with 20% common resistance and only the first has 25% authored common penetration
- **WHEN** their otherwise identical packets settle
- **THEN** the first uses -5% effective resistance with a multiplier of `22/21` and the second uses 20% with a multiplier of `4/5`
- **AND** target inspection still reports 20% original resistance

#### Scenario: Mental Nova uses the Mental override
- **GIVEN** a standard Nova owner has 25% common penetration, an explicit zero Mental override and the target has 20% Mental resistance
- **WHEN** Nova settles
- **THEN** its resistance multiplier remains 0.8
- **AND** omitting that override changes the multiplier to `22/21`

### Requirement: Personal damage bonuses against a target

Detailed [actor inspection](reference.md#reports-failures-and-horizon) SHALL attribute eligible damage bonuses to the attacking slot and affected living target at the recorded boundary. Include the exact bonus, damage channel, source, condition and applicable expiration in its clock. Keep these observations outside general actor stats and target debuffs. Recording SHALL preserve settled hits, RNG and event order.

#### Scenario: An attack applies a mark
- **WHEN** Skia A3 marks an unmarked target after dealing damage
- **THEN** the committed state shows her eligible bonus against that target while the applying hit retains its original damage factors
- **AND** the bonus reflects how many living targets carry her mark

#### Scenario: Weapon and target conditions
- **WHEN** the owner has an active Watch Your Heads! window and only one of two targets has Remora or Stain
- **THEN** only that pair receives a Lakshana damage observation, bounded by the weapon window and qualifying status
- **AND** the actor's ATK observation keeps its own deadline

#### Scenario: Evaluate a target independently
- **WHEN** a character or weapon bonus depends on Rose Pact, a linked target, Broken, boss classification or the target's HP
- **THEN** detailed inspection uses the same eligibility and exact values as the damage rule for that pair, including any elemental restriction
- **AND** changes and removal are visible through sparse slot replacements

### Requirement: Source-owned structural HP reduction and Nightmare recovery
Combat SHALL settle [Lacrimosa's A5](../../../docs/mechanics/characters/lacrimosa/nightmare-damage-and-duration.md) on her ordinary and enhanced Nightmare ticks. Structural HP changes SHALL remain separate from hit damage, healing and hit triggers in combat and replay. Removing one source SHALL preserve other reductions.

#### Scenario: A surviving target loses maximum HP
- **GIVEN** a target at 50000 of 100000 HP and a Nightmare tick dealing 1000 damage with A5 selected
- **WHEN** the tick settles
- **THEN** the target has 48020 of 98000 HP and the damage report counts 1000 damage
- **AND** restoring the cap on combat exit grants no current HP

#### Scenario: Shared healing window
- **GIVEN** Lacrimosa deals 1000 and 101 Nightmare damage across two targets in one three-second World window
- **WHEN** the window closes while she is off field
- **THEN** her base self-heal is 17 HP and the next window starts empty

#### Scenario: Independent MaxHP sources
- **WHEN** a Fadia extraction ends while a Nightmare reduction is active
- **THEN** only the extraction is reversed and the Nightmare reduction still limits the target

### Requirement: Lacrimosa A3 Nightmare detonation
On the last hit of either fifth Normal stage with A3, combat SHALL apply the [modeled Nightmare detonation](../../../docs/mechanics/characters/lacrimosa/nightmare-damage-and-duration.md#a3-detonation) per surviving recipient. Include the finisher stack up to the cap, resolve one full duration of separate ticks immediately and consume those stacks and their pending ticks. Each tick SHALL follow normal Nightmare damage, crit, equipment and A5 rules in combat and replay.

#### Scenario: Ranged finisher after Morning Tomato
- **GIVEN** five Nightmare stacks and A3 without A4
- **WHEN** the ranged finisher connects after Morning Tomato
- **THEN** three six-stack Nightmare ticks resolve at the finisher time
- **AND** a later application starts a fresh tick schedule

#### Scenario: Melee finisher with extended Nightmare
- **GIVEN** A3, A4 and A5 and two targets at the stack cap
- **WHEN** the final melee hit connects and both targets survive
- **THEN** each takes six separate ten-stack ticks with individual MaxHP reductions
- **AND** their damage contributes to the same recovery window without further ticks from those stacks
