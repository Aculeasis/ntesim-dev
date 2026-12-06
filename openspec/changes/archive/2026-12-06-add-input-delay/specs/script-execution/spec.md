# Spec Delta

## MODIFIED Requirements

### Requirement: Automatic timing of adjacent rotation inputs

Directly adjacent player inputs and immediate inputs selected by live `if` or `while` SHALL use the earliest supported transition for the active owner's outgoing action, state and actual next input, subject to cinematic release and ordinary admission. A missing transition SHALL use the owner's existing completion policy. Authored `delay()` calls SHALL preserve this timing relationship. Timing SHALL introduce no RNG draw and SHALL use zero additional latency by default.

#### Scenario: An ordinary Skill chains into an available Ultimate
- **GIVEN** active Akane uses ordinary tap Skill at zero with sufficient Ultimate energy and no external pause
- **WHEN** her first Ultimate immediately follows
- **THEN** it starts at 908,030 µs and the Skill hit at 345,126 µs remains settled

#### Scenario: Normal chain and fresh opener
- **WHEN** consecutive ground attacks are written as separate statements, a comma list or an attack count
- **THEN** equivalent inputs have identical start times and packet histories for the same seed
- **AND** each stage uses its own eligible continuation, with a separate admission for restarting a finished chain

#### Scenario: Direct switch and unavailable ability
- **WHEN** the next directly authored action requires a different active character
- **THEN** the outgoing action first uses the switch gate, including applicable switch restrictions, before resolving the incoming owner's action
- **AND** a failed cooldown, resource or state check at admission produces the ordinary diagnostic

#### Scenario: A wait, observation or unknown transition
- **WHEN** an action has no known adjacent input, is followed by a wait or observation that does not select an immediate input, or has no supported early gate for its successor
- **THEN** the default completion policy applies before the interpreter continues
- **AND** an existing explicit supported window still yields at its declared boundary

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

## ADDED Requirements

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

`options input_delay=<duration>` SHALL accept a nonnegative duration in exact microseconds and default to zero when omitted. Execution SHALL apply it once to each player input after the first, in addition to any local delay. An implicit player switch SHALL count as an input. Automatic combat effects SHALL follow their own timing.

#### Scenario: Counted inputs and local delay use the scenario option
- **GIVEN** `options input_delay=20ms` and a chain of three attacks with stable transitions
- **WHEN** the attacks are authored as individual statements, a comma list or `attack:3`
- **THEN** the global option adds 0 µs, 20,000 µs and 40,000 µs respectively to their undelayed start times in each form
- **AND** a local `delay(30ms)` adds another 30,000 µs to its input when present

#### Scenario: Switching is a separate player input
- **GIVEN** the player has already made an input and the next authored ability requires a different active character
- **WHEN** a scenario input delay is active
- **THEN** the delay applies at the switch and again at the incoming ability's timing boundary
- **AND** a Support Skill triggered by the switch follows its own timing

#### Scenario: Zero and invalid durations
- **WHEN** the scenario explicitly sets `input_delay=0ms` or omits `input_delay`
- **THEN** the same source inputs have the same combat outcome for the same seed
- **AND** a negative or sub-microsecond duration in the option or in `delay()` produces a located diagnostic when validated or evaluated as applicable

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
