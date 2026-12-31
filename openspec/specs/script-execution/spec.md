# Live script execution

## Purpose

Evaluate [live scripts](reference.md) per trial with exact expressions, event-driven waits and source-linked diagnostics.

## Requirements

### Requirement: Live branch evaluation

Script conditions and read-only queries SHALL evaluate against each trial's current state without consulting future random draws. Evaluating [`==` or `!=`](../../../docs/NTE_DSL.md#variables-and-operators) with a text operand SHALL produce a diagnostic at the operator. Short-circuited operands remain unevaluated.

#### Scenario: Resource changes before branch
- **GIVEN** an earlier action changes an owner resource
- **WHEN** a later condition queries that resource
- **THEN** the condition uses the updated live value

#### Scenario: Quoted values in a comparison
- **WHEN** evaluation reaches equality or inequality with quoted text on either side
- **THEN** report the unsupported comparison without taking a branch
- **AND** keep quoted action selections available in their designated fields

### Requirement: Event-driven waits

Authored waits SHALL advance through actual events and relevant deadlines on the absolute combat-time axis without fixed-rate readiness polling. A wait's seconds SHALL measure absolute elapsed time even while the relative mode timer is paused.

#### Scenario: Sparse wait interval
- **GIVEN** no event or transition deadline occurs before an explicit wait endpoint
- **WHEN** the wait executes
- **THEN** time advances to the endpoint without intermediate readiness polling

#### Scenario: Wait inside a timer pause
- **GIVEN** the mode timer remains paused throughout an authored `wait(1)`
- **WHEN** the wait completes without another stopping condition
- **THEN** absolute combat time has advanced by exactly one second and relative combat time has not advanced
- **AND** eligible friendly effects settle according to their own clock policies

### Requirement: Authored source identity

Execution, export and replay SHALL retain the authored script and source-bound input identities, including repeated occurrences and failed admissions.

#### Scenario: Repeated source range fails
- **GIVEN** a loop reaches the same source range more than once
- **WHEN** a later occurrence fails admission
- **THEN** the diagnostic identifies that occurrence and its actual input rather than an earlier repetition

### Requirement: Default critical policy and scenario options

The compiler SHALL default to `crit=random`. The `crit=fixed` option SHALL settle ordinary action packets as noncritical. [Scorch](../../../docs/mechanics/shared/cycles-and-break.md#selected-adler-scorch-dependency) SHALL use its independent critical stream under either option. Scenario options SHALL reject `mode`.

#### Scenario: Script omits crit option
- **GIVEN** a scenario script without an explicit `crit=` option
- **WHEN** the script options are compiled
- **THEN** `crit` evaluates to `random` critical policy
- **AND** stochastic crit projections are populated for configured actors

#### Scenario: Fixed ordinary hits and independent Scorch rolls
- **GIVEN** a script declares `crit=fixed`
- **WHEN** an ordinary attack hits and Scorch ticks
- **THEN** the attack deals noncritical damage without a draw
- **AND** each Scorch tick rolls independently with a 50% critical chance

#### Scenario: Mode option is rejected
- **GIVEN** a scenario script contains an explicit `mode` option
- **WHEN** the script options are compiled
- **THEN** compilation fails with an unsupported option diagnostic

### Requirement: Flexible stop policy

The simulation SHALL support `stop=time` and `stop=victory`. Under `stop=time`, execution SHALL finish at the authored relative duration or all-target defeat. Exhausting the live rotation earlier SHALL fail. Under `stop=victory`, execution SHALL ignore authored `duration` and finish at all-target defeat or the authored rotation endpoint. Unrecovered admission failures, unresolved energy gates and safety limits SHALL interrupt execution with diagnostics.

#### Scenario: Stop on target defeat under time policy
- **GIVEN** a scenario with `stop=time` where all targets reach 0 HP before the horizon
- **WHEN** the killing blow settles
- **THEN** execution terminates with success and completion marked true
- **AND** no error or dead-target action failure diagnostic is produced

#### Scenario: Stop on time horizon under time policy
- **GIVEN** a scenario with `stop=time` where targets remain alive at the duration endpoint
- **WHEN** the relative time horizon is reached
- **THEN** execution finishes cleanly at the authored relative duration

#### Scenario: Victory policy completes on rotation end when targets survive
- **GIVEN** a scenario with `stop=victory` whose finite rotation ends while targets remain alive and an effect is due after the rotation endpoint
- **WHEN** execution settles through the final action's input window and any final authored wait without hitting a safety limit
- **THEN** execution finishes cleanly with `execution_completed=true` and `source_exhausted=true`
- **AND** effects due through the endpoint settle and the later effect remains pending
- **AND** explicit safety-limit diagnostics remain distinct when the safety ceiling is hit first

#### Scenario: Victory policy allows rotation duration access without declared duration
- **GIVEN** a scenario with `stop=victory` and no declared `duration`
- **WHEN** rotation code evaluates `.duration`
- **THEN** `.duration` evaluates successfully to the execution safety limit without diagnostic error
- **AND** that query does not turn the safety limit into an authored relative stop target

#### Scenario: Timer pause extends absolute execution
- **GIVEN** `stop=time duration=120`, living targets and exactly twenty seconds of mode-timer pause before completion
- **WHEN** execution reaches 120 relative seconds without a safety or admission failure
- **THEN** it completes at 140 absolute seconds and retains damage settled during the pause

#### Scenario: Exact endpoint and later pending damage
- **GIVEN** an admitted action has a hit at the absolute instant the relative horizon is first reached and another hit one microsecond later
- **WHEN** the horizon settles
- **THEN** the endpoint hit and its equal-time causal children are included and the later hit remains pending
- **AND** a new player input at that completed boundary cannot extend the run by opening a timer pause

#### Scenario: Time stop during a command
- **GIVEN** an admitted action or ordinary authored wait starts before the relative duration and ends after it
- **WHEN** stop=time reaches that duration
- **THEN** execution completes successfully at the exact endpoint, including eligible equal-time causal effects
- **AND** later effects remain pending without contributing damage or requiring the command to finish
- **AND** no subsequent source input or expression is evaluated, including after a truncated implicit switch

#### Scenario: Timed rotation runs out of inputs
- **GIVEN** a living target and a [timed script](../../../docs/NTE_DSL.md#ending-a-run) with ten relative seconds requested
- **WHEN** execution finishes the last input and reaches the end of the rotation at four relative seconds
- **THEN** the run fails at that boundary, reporting four seconds elapsed and six remaining
- **AND** replay preserves the prefix and comparisons exclude the failure

### Requirement: Relative live combat time

Live `.time` SHALL return exact relative mode-timer seconds; authored `.duration` SHALL return the relative limit under `stop=time`. The absolute causal scheduler SHALL apply the declared ordinary-world and exception clock policies. Live cooldown, timed-modifier and owner-resource queries SHALL use those same paused or progressing clocks without deriving lifetime from absolute timestamps alone.

#### Scenario: Live query during Time Stop
- **GIVEN** absolute time is 45 seconds and the recorded union of elapsed timer pauses is ten seconds
- **WHEN** a live branch evaluates `.time`
- **THEN** it observes exactly 35 seconds using current settled state
- **AND** advancing through eligible attacks during the same pause changes absolute timestamps without advancing `.time`

#### Scenario: Continuing rotation uses the relative limit
- **GIVEN** an authored rotation checks `.time < .duration` under `stop=time`
- **WHEN** an actual timer pause extends the absolute run
- **THEN** later iterations observe relative elapsed time without resetting resources, cooldowns, pending effects or RNG at the pause boundary

#### Scenario: Cooldown and modifier queries during a stop
- **GIVEN** an ordinary Skill cooldown has three seconds remaining and an independent modifier has two seconds remaining
- **WHEN** permitted source execution reads their cooldown and `.mods` fields before and after one absolute second inside a continuing pause
- **THEN** the queries retain three and two seconds respectively, consistently with native readiness and effect delivery
- **AND** an absolute wait alone cannot make the frozen Skill ready or the modifier expire

#### Scenario: Absolute declaration after the relative target
- **GIVEN** a 20-relative-second run whose executed pause extends its absolute endpoint beyond 25 seconds
- **WHEN** the script declares an interruption at absolute 25 seconds within the independent absolute ceiling
- **THEN** configuration accepts it and execution delivers it at that absolute instant
- **AND** declarations beyond the caller's absolute ceiling remain rejected independently of the relative target

### Requirement: Explicit purchased Support Skill level

Each [character declaration](../../../docs/NTE_DSL.md) SHALL contain exactly one `talent` field. It SHALL specify one shared expression or four expressions in Normal, Skill, Ultimate, Support Skill order. Each purchase SHALL resolve to an integer legal for that ability and character progression.

#### Scenario: Author a distinct QTE level
- **GIVEN** a character declaration has legal `talent=8,8,8,6`
- **WHEN** the script is compiled and executed or exported
- **THEN** the native scenario retains purchased QTE level 6 separately from the other three purchased levels
- **AND** the effective QTE uses that level and the applicable owner progression bonuses

#### Scenario: Share a level
- **WHEN** a character declares `talent=6`
- **THEN** all purchases and progression checks match `talent=6,6,6,6`

#### Scenario: Omit the QTE level
- **WHEN** a declaration omits `talent` or provides only the first three levels
- **THEN** compilation fails with a source diagnostic

#### Scenario: Duplicate or illegal QTE level
- **WHEN** a declaration repeats `talent`, supplies an extra level or contains an illegal purchase
- **THEN** compilation fails with a source diagnostic

### Requirement: Automatic timing of adjacent rotation inputs

Adjacent inputs, including live branch choices, SHALL use the earliest supported owner transition or ordinary completion if unknown. Offensive inputs SHALL preserve pending direct hits and cast effects without waiting for independent deliveries. Jump and Dodge SHALL use native gates even when clipping hits. Cinematic release and admission still apply. Local delays SHALL preserve the transition. Timing SHALL consume no RNG draws and add no default latency.

#### Scenario: An ordinary Skill chains into an available Ultimate
- **GIVEN** active Akane uses [ordinary tap Skill](../../../docs/mechanics/characters/akane/action-damage.md#4-montage-timing-projectile-delivery-hitpause-and-cancelswitch-gates) with sufficient Ultimate Energy and no external pause
- **WHEN** her first Ultimate immediately follows
- **THEN** it starts at the Skill's AnySkill gate before ordinary recovery
- **AND** the earlier Skill hit settles at its original deadline

#### Scenario: Normal chain and fresh opener
- **WHEN** consecutive ground attacks are written as separate statements, a comma list or an attack count
- **THEN** equivalent inputs have identical start times and packet histories for the same seed
- **AND** each stage uses its own eligible continuation, with a separate admission for restarting a finished chain

#### Scenario: Direct switch and unavailable ability
- **WHEN** the next directly authored action requires a different active character
- **THEN** the outgoing action first uses the switch gate, including applicable switch restrictions, before resolving the incoming owner's action
- **AND** a failed cooldown, resource or state check at admission follows the selected strict or relaxed policy

#### Scenario: A wait, observation or unknown transition
- **WHEN** an action has no known adjacent input, is followed by a wait or observation that does not select an immediate input, or has no supported early gate for its successor
- **THEN** the default completion policy applies before the interpreter continues
- **AND** a zero wait requests ordinary completion without additional idle time

#### Scenario: An interruption changes pending damage
- **WHEN** a follow-up is admitted after a contact pause or a finite cinematic
- **THEN** its timestamp reflects the relevant clock and release boundaries, and the outgoing action applies its existing cancellation and independent delivery rules
- **AND** the executed command and time receipts reproduce the same outcome on replay

#### Scenario: A live condition chooses the next button
- **GIVEN** a live `if` or `while` can select an immediate input after the current action
- **WHEN** a supported input window opens or a settled event changes the selection at an open window
- **THEN** the selected input uses its own gate and sees only state settled through that instant
- **AND** equivalent guarded and straight-line inputs have the same timing when they select the same successive buttons at the same gates

#### Scenario: Selection reaches an authored boundary
- **WHEN** the selected path reaches a wait, state mutation, or observation before any next input
- **THEN** the interpreter uses ordinary completion for that path and executes the authored operation at its normal boundary
- **AND** previewing other paths produces no input, effects or diagnostics

#### Scenario: Zero switches while the Skill is still casting
- **GIVEN** Zero admits his [armed Skill](../../../docs/mechanics/characters/zero/action-damage.md#follow-up-inputs) without a pause, switch restriction, authored delay or automatic entry action
- **WHEN** an immediately following explicit swap or implicit switch brings in an eligible ally
- **THEN** the switch uses the Skill's provisional early switch opening, and an eligible subsequent ally action can start at that boundary
- **AND** if combat advances to the fourth Skill contact without interruption or pause, it settles at its own deadline under Zero's original Skill command
- **AND** replay preserves switch time, original cast attribution, resource settlement and causal order

#### Scenario: Full recovery and delays retain their authored timing
- **GIVEN** a Redirect Skill has a provisional early switch opening
- **WHEN** the script inserts `wait(0)` before switching
- **THEN** the switch waits for ordinary recovery
- **AND** without the wait, `swap_delay` applies to the early switch boundary after the first press

#### Scenario: A legal transition would lose a hit
- **WHEN** Elyms chains her first Skill directly into her second
- **THEN** the finisher lands before the second Skill begins

### Requirement: Local player input delay

`delay(duration)` SHALL add a nonnegative duration in exact microseconds to the next player input's normal timing boundary, including any required cinematic release. Consecutive reached delays SHALL add together for that input. A reached delay without a player input before the next authored wait, observation boundary, state mutation, or normal rotation end SHALL produce a source-linked diagnostic.

#### Scenario: Two late Normal inputs preserve the selected transitions
- **GIVEN** three consecutive attacks use supported transitions and the added time does not change action timing, state or admission
- **WHEN** `delay(20ms)` is inserted between each pair
- **THEN** the second and third attacks start 20,000 µs and 40,000 µs later than the corresponding undelayed attacks
- **AND** the first attack starts at the same time

#### Scenario: An explicit wait still allows an idle tail
- **GIVEN** a finite rotation under `stop=victory` with surviving targets
- **WHEN** its last action is followed by `wait(2s)`
- **THEN** the wait advances through two absolute seconds after the last action's normal completion boundary
- **AND** eligible events settle through that endpoint

#### Scenario: A local delay lacks a following input
- **WHEN** a reached `delay(20ms)` is followed only by normal rotation end or by a `wait()` before any player input
- **THEN** execution reports the unmatched delay at its source range and marks the result incomplete

### Requirement: Scenario input delay

`options input_delay=<duration>` and `options swap_delay=<duration>` SHALL accept nonnegative durations in exact microseconds and default independently to zero. For automatically timed presses after the first player input, execution SHALL add `swap_delay` once per explicit or implicit switch press and `input_delay` once per other press. Either delay SHALL add to any local `delay()` attached to that press. Automatic combat effects SHALL follow their own timing.

#### Scenario: Counted inputs and local delay use the scenario option
- **GIVEN** `options input_delay=20ms` and a chain of three attacks with stable transitions
- **WHEN** the attacks are authored as individual statements, a comma list or `attack:3`
- **THEN** the global option adds 0 µs, 20,000 µs and 40,000 µs respectively to their undelayed start times in each form
- **AND** a local `delay(30ms)` adds another 30,000 µs to its input when present

#### Scenario: Switching is a separate player input
- **GIVEN** the player has already made an input and the next authored ability requires a different active character
- **WHEN** `swap_delay=60ms input_delay=20ms` is active
- **THEN** the switch receives 60,000 µs at its resolved switch boundary and the incoming ability receives 20,000 µs at its own boundary
- **AND** an explicit swap to the same incoming character receives the same switch delay
- **AND** a local delay immediately before the switch adds to the switch press once
- **AND** a Support Skill triggered by the switch follows its own timing

#### Scenario: A switch is the first player input
- **GIVEN** both scenario delays are positive
- **WHEN** the first player input is an explicit switch or an implicit switch before another character's ability
- **THEN** that switch uses its ordinary timing boundary plus any local `delay()`
- **AND** if the switch is implicit, the incoming ability is a subsequent press and receives `input_delay`

#### Scenario: Zero and invalid durations
- **WHEN** the scenario explicitly sets either option to `0ms` or omits that option
- **THEN** those two forms have the same combat outcome for the same seed
- **AND** a negative or sub-microsecond duration in either option or in `delay()` produces a located diagnostic when validated or evaluated as applicable

### Requirement: Causal execution of delayed inputs

The engine SHALL advance on the absolute combat-time axis through eligible events during an input delay. A live guard SHALL select the next input at its normal timing boundary. The selected input SHALL use ordinary admission against settled combat state at the actual press. Executed input timing and effects SHALL reproduce on replay.

#### Scenario: State changes after a guard selects the input
- **GIVEN** a live guard selects a button at an eligible transition and a queued event changes the guard while the press is delayed
- **WHEN** the delay elapses
- **THEN** the engine attempts the selected input and checks its normal requirements against the updated state
- **AND** earlier due effects settle according to their clock and cancellation rules

#### Scenario: A follow-up becomes available at cinematic release
- **GIVEN** its action gate opens during a finite cinematic and the input carries a 20 ms delay
- **WHEN** the cinematic releases and the input remains eligible to execute
- **THEN** the press occurs 20,000 µs after release

#### Scenario: The run ends during a pending press
- **WHEN** the configured time horizon or target defeat completes the run during the delay
- **THEN** execution finishes at the normal stop boundary with effects settled through that boundary
- **AND** the pending input is never admitted

### Requirement: Contemplative Cat weapon declaration input

Script configuration SHALL accept `fons=<expression>` only on an `add weapon` declaration for `fork_mamen`. The expression SHALL resolve at configuration time to an exact integer from 0 through 9,007,199,254,740,991 Fons. Omission SHALL be distinct from explicit zero. Duplicate or invalid fields SHALL produce a located diagnostic.

#### Scenario: An exact expression configures the equipped weapon
- **WHEN** a compatible wearer declares `add weapon=fork_mamen refine=1 fons=10*100000`
- **THEN** the compiled actor's weapon has exactly 1,000,000 Fons

#### Scenario: Invalid weapon input
- **WHEN** a declaration repeats `fons`, supplies a negative, fractional or out-of-range value, or supplies `fons` on another weapon
- **THEN** configuration fails with a diagnostic at the invalid declaration

### Requirement: Weapon Fons has no scenario option or live query

Scenario options SHALL reject `start_fons`. Script expression evaluation SHALL reject `.team.fons` when reached.

#### Scenario: Unsupported scenario option
- **WHEN** a script declares `options start_fons=250000`
- **THEN** configuration reports a located unsupported option diagnostic

#### Scenario: Unsupported team query
- **WHEN** an executed expression evaluates `.team.fons`
- **THEN** it reports a located unsupported field diagnostic

### Requirement: Native control option equivalence

Native script execution SHALL honor the same stop, cancellation and continuation values in both `--option value` and `--option=value` forms, including the same validation failures and exit status.

#### Scenario: An explicit input boundary or cancellation signal
- **WHEN** a caller supplies a stop count or an existing cancellation file using either form
- **THEN** both runs stop at the same input boundary with equivalent retained work, checkpoint and exit status

#### Scenario: Resume path is unavailable
- **WHEN** a caller supplies an unreadable checkpoint path with either form of the resume option
- **THEN** the command reports the input error with exit code 1 without executing a fresh simulation

### Requirement: Automatic aim for live combat commands

When a live combat command omits its target, the simulator SHALL select the first living dummy in declaration order at admission, after any input delay. Support readiness SHALL use the same selection at query time. Explicit aim and already locked contacts SHALL retain their designated target subject to the owner's targeting rules. Replay SHALL preserve each selection.

#### Scenario: An earlier target dies during a sequence
- **GIVEN** three anonymous dummies and a repeated action with no target parameter
- **WHEN** the first two dummies are defeated before the next press
- **THEN** the next press aims at the third dummy
- **AND** an earlier locked contact on a defeated dummy misses at its own scheduled time

#### Scenario: A switch follows a defeat
- **GIVEN** the first dummy is defeated and the second qualifies for a switch reaction
- **WHEN** the script checks Support readiness and switches without an explicit target in the same state
- **THEN** both operations evaluate the second dummy and the replay preserves the switch aim

#### Scenario: Explicit aim stays bound
- **WHEN** a command explicitly targets a defeated dummy while another survives
- **THEN** automatic aim does not replace the authored selection
- **AND** eligible area recipients still follow the owner's rules

### Requirement: Puka Boot Camp level

The compiler SHALL accept an optional integer `puka` from 0 through 20 in `options`. Inspection and execution SHALL apply the selected level's cumulative static bonuses once per party member, independently of authored stats. Omission and explicit zero SHALL grant no bonuses.

#### Scenario: Party with training
- **WHEN** a script selects `puka=1`
- **THEN** each party member gains 2 flat ATK and 0.1 percentage points of critical rate
- **AND** base ATK and editable character additions remain unchanged

#### Scenario: Invalid level
- **WHEN** a script supplies a fractional level or a value outside the supported range
- **THEN** compilation reports a configuration error

### Requirement: Dummy target declaration defaults

Each [target](../../../docs/NTE_DSL.md#targets) SHALL declare DEF or level. An omitted DEF SHALL use `600 + 6 × level`. An omitted level SHALL remain 80 when DEF is explicit. Control immunity SHALL default to the boss flag, which defaults to false. A Break profile SHALL require an initial gauge and duration and default its positive maximum to the exact initial gauge. Explicit values SHALL take precedence.

#### Scenario: Full gauge on a boss
- **WHEN** a script declares `target hp=100 lvl=70 resist%=0 boss=true break_gauge=2/3 broken_duration=3s;`
- **THEN** the target has 1020 DEF, control immunity and a full gauge of 2/3

#### Scenario: Explicit overrides
- **WHEN** a level 80 boss declares `def=0 control_immune=false break_gauge=15 max_break_gauge=30 broken_duration=3s`
- **THEN** the boss has zero DEF, accepts control and starts with half its gauge

#### Scenario: Missing defense inputs
- **WHEN** a script declares `target hp=100 resist%=0;`
- **THEN** configuration fails with a diagnostic requiring `def` or `lvl`

#### Scenario: Zero starting gauge
- **WHEN** a script declares a zero initial gauge and a positive duration without a maximum
- **THEN** configuration fails because the resulting capacity is zero

### Requirement: Timed input diagnostics

Failed live action diagnostics SHALL preserve the source location, action and original cause, show the attempted combat time in seconds and report the remaining time or resource deficit when the admission check supplies these quantities.

#### Scenario: Skill on cooldown
- **WHEN** a Skill is rejected at 1.25 seconds with a deadline at 2 seconds
- **THEN** the diagnostic includes the 1.25 second attempt and 0.75 second remainder

#### Scenario: Resource shortage
- **WHEN** an input requiring 15 stamina is rejected with 5 available
- **THEN** the diagnostic includes the available amount, cost and deficit of 10

### Requirement: Explicit swaps require a different character

In strict mode a live [swap](../../../docs/NTE_DSL.md#aim-and-switching) to the character already on field at admission SHALL fail the run at that press. The failure SHALL identify the source location, action, combat time and cause. Replay SHALL reproduce the rejection.

#### Scenario: A loop repeats a successful switch
- **GIVEN** strict admission applies and Akane enters on the first input and the loop repeats `akane swap` with a 200 ms swap delay and no other elapsed time
- **WHEN** the second input reaches admission at 200,000 µs
- **THEN** the run fails at that occurrence because Akane is already on field
- **AND** no further iteration or switch effect occurs

#### Scenario: The starting character is selected
- **WHEN** the first strict input selects the starting character with an explicit swap at 0 µs
- **THEN** the run fails at 0 µs

#### Scenario: A guard skips the redundant switch
- **GIVEN** Akane is active
- **WHEN** the script reaches `if !.akane.onfield { akane swap; }` followed by an eligible attack
- **THEN** the attack proceeds without a switch or swap delay

### Requirement: Concrete native rotation export

Native `flatten-script` SHALL produce a standalone [DSL script](../../../docs/NTE_DSL.md) for the selected seed, defaulting to the authored seed. Output SHALL contain exact configuration values, concrete player inputs and parameters, waits, delays and manual state writes without variables, branches or loops. Counts such as `attack:N` are permitted. Automatic combat effects SHALL remain engine-generated.

#### Scenario: Expand a live rotation
- **GIVEN** a script uses constants, nested loops, live conditions, counted actions, computed holds and resource writes
- **WHEN** it is flattened with an explicit seed
- **THEN** the output declares that seed and one iteration and contains only the reached concrete rotation
- **AND** builds, targets, starting activation and scenario events remain sufficient to run it independently

#### Scenario: Preserve input timing
- **GIVEN** observations or live choices delay an input beyond its earliest transition, with implicit switching and nonzero input delays
- **WHEN** the execution is flattened
- **THEN** the output reproduces the actual inputs and absolute microsecond timestamps, including holds, aim, supported windows and switch presses
- **AND** waits, cinematics, Time Stop and the final settlement boundary retain their combat behavior

### Requirement: Verify a flattened rotation before publication

Flattening SHALL recompile and execute its final output with the same seed, engine, content and limits before creating a new destination file. Verification SHALL compare concrete combat commands and parameters, causal combat receipts, RNG outcomes, final state and termination rather than only DPS. Source coordinates, source identity and input-time classification need not match. Existing files SHALL NOT be overwritten.

#### Scenario: Verified success
- **WHEN** the generated script reproduces the original successful run
- **THEN** the command creates the `.nte` file and reports verified success
- **AND** verification and formatting add no recording to ordinary compact simulation

#### Scenario: Reproduce a rejected input
- **GIVEN** the original run has a recorded failed input admission
- **WHEN** its flattened rotation reproduces the prefix and the same rejection at the same combat time
- **THEN** the command can create a verified failure reproducer without reporting the simulation as successful

#### Scenario: Unrepresentable source failure or verification mismatch
- **WHEN** a source-only failure cannot be represented without its removed control flow, or the generated run differs
- **THEN** the command reports an explicit failure and does not create a purportedly verified output

#### Scenario: Existing destination
- **WHEN** the output path already exists
- **THEN** flattening refuses to replace its contents

### Requirement: Exact press timing

The source runner SHALL support a nonnegative microsecond-precise `after` duration on an incoming input measured from the preceding actual player press. It SHALL replace automatic timing and scenario latency for that press and reject missing anchors, elapsed deadlines, local delay conflicts and illegal presses. Source validation SHALL reject authored windows and rotation timing options.

#### Scenario: Deliberate interruption
- **WHEN** an available Ultimate follows a Skill with `after=300ms`
- **THEN** the press occurs exactly 300000 microseconds after the Skill with due events settled
- **AND** replay preserves command times and cancellation

#### Scenario: Early movement
- **WHEN** an exact jump precedes its legal gate
- **THEN** the run reports the failed press without silently waiting

### Requirement: Compact native rotation summary

The [native CLI](../../../docs/RUNBOOK.md#concrete-rotation-scripts) SHALL offer a compact text view of the verified single-seed rotation with optional standalone script export. Ordinary export and its JSON report SHALL remain unchanged.

#### Scenario: Read a rotation by character visit
- **WHEN** a player requests a compact summary with explicit and implicit switches
- **THEN** it shows the seed and ordered visits, including switches without follow-up inputs
- **AND** repeated buttons and short sequences can be grouped while preserving parameters, waits, delays and manual writes

#### Scenario: Compare rounds
- **WHEN** a switch recurs at the same source location or a player selects a character for round starts
- **THEN** show any earlier inputs as the opening and number rounds from the recurring switch or each switch to the selected character
- **AND** without a recurring switch or selection show one chronological rotation

#### Scenario: Keep failure status
- **WHEN** a verified run reproduces an input rejection
- **THEN** the compact output identifies failure and the CLI retains exit code 2
- **AND** a verification error produces no summary or new script

### Requirement: Relaxed rotation inputs

[Scripts](../../../docs/NTE_DSL.md#when-an-input-fails) SHALL default to strict admission. With `strict=false` ordinary live inputs SHALL wait through known cooldowns, switch locks and predictable recovery, rechecking live admission after advancing combat. They SHALL skip redundant switches, missing permissions, exhausted stance limits and shortages without known recovery. Record cause, actor, line, elapsed wait in microseconds and skipped outcome.

#### Scenario: Preserve hard failures
- **WHEN** an exact press fails, an unsupported action or invalid parameter is reached, a safety limit fires or execution ends early
- **THEN** relaxed mode preserves the normal failure and incomplete-run rules

#### Scenario: Recover a Skill
- **WHEN** a relaxed Skill has 750000 µs of cooldown remaining and no other block
- **THEN** combat advances through that time and the Skill pays its cost once

#### Scenario: Recognize the Ultimate gauge
- **WHEN** Hotori lacks Timepiece or Shinku lacks Defiant Spirit for her initial Ultimate
- **THEN** the warning identifies insufficient energy even for a custom energy pool

#### Scenario: Skip an unavailable stance action
- **WHEN** Shinku lacks Fading Reason without known recovery or Blackbird lacks Skill permission
- **THEN** the blocked input spends nothing and the next statement runs with a resource or availability warning respectively

### Requirement: Independent Mental resistance on targets

A [target](../../../docs/NTE_DSL.md#targets) SHALL accept `mental%` as an exact nonnegative resistance ratio defaulting to `resist%`, independent of `psyche%`.

#### Scenario: Explicit zero
- **WHEN** a target declares `resist%=0.3 psyche%=0.1 mental%=0`
- **THEN** the target has zero Mental resistance, 10% Psyche resistance and 30% common resistance

### Requirement: Relaxed critical chance

[Relaxed scripts](../../../docs/NTE_DSL.md#options) with random crit SHALL accept combined static CRIT Rate above 100% and retain full bonuses for analysis. [Rolls](../../../docs/mechanics/shared/research-critical-hits.md) at or above 100% remain guaranteed without draws. Strict admission and fixed mode SHALL retain their current rules and omit these statistics.

#### Scenario: Excess with buffs
- **WHEN** a relaxed character with 110% static chance gains another 15 percentage points
- **THEN** the chance used for analysis is 125% with the same critical damage as at 100%

#### Scenario: Pooled statistics
- **WHEN** a character delivers hits using character CRIT Rate at 85%, 105%, 115%, 100% and 110% across completed iterations
- **THEN** 3 of 5 hits exceed the cap with minimum, mean and maximum excess of 5, 10 and 15 percentage points
- **AND** count each target separately, exclude fixed chances and ineligible hits from hit counts and measure excess-hit damage against all reported damage of that character

### Requirement: Permanent party stat additions

Setup SHALL accept `party add stats` with the same keys, nonnegative exact expressions and per-row key uniqueness as [personal additions](../../../docs/NTE_DSL.md#additional-stats). Repeated party rows SHALL sum and apply once to every final party member throughout combat, independently of declaration order, field status, personal additions and Puka.

#### Scenario: Shared critical rate and training
- **WHEN** setup selects `puka=1` and declares `party add stats cr%=0.04` before either of two characters
- **THEN** each member gains four percentage points of critical rate from the party row plus the selected training bonuses
- **AND** a personal critical-rate addition stacks with both

#### Scenario: Exact repeated additions after characters
- **WHEN** setup declares party HP additions of `100.1` and `49.9` after the characters
- **THEN** every member gains exactly 150 maximum HP before initial HP fractions are resolved

#### Scenario: Invalid shared declarations
- **WHEN** party stats contain an unknown key, negative or nonnumeric value, duplicate key or unavailable constant
- **THEN** compilation rejects the source with a diagnostic at the invalid input
- **AND** a party declaration after rotation begins is rejected as configuration

### Requirement: Independent party penetration additions

Party and personal resistance penetration SHALL each resolve channel overrides against their own common value before the two contributions add. An explicit zero channel override SHALL suppress only that layer's common penetration.

#### Scenario: Personal zero does not erase the party bonus
- **WHEN** party additions have `resist_pen%=0.10` and personal additions have `resist_pen%=0.20 mental_pen%=0`
- **THEN** Mental penetration is 0.10 and an unoverridden channel has 0.30

#### Scenario: Party channel zero does not erase the personal bonus
- **WHEN** party additions have `resist_pen%=0.10 mental_pen%=0` and personal additions have `resist_pen%=0.20`
- **THEN** Mental penetration is 0.20 and an unoverridden channel has 0.30

### Requirement: Concrete export retains party additions

Concrete rotation export SHALL retain party stat declarations with evaluated exact values. Its verified rerun SHALL apply each shared contribution once.

#### Scenario: Flatten shared expressions
- **WHEN** a script containing party stats expressed through setup constants is flattened
- **THEN** the standalone script retains exact party additions without the constants
- **AND** its rerun matches the original execution
