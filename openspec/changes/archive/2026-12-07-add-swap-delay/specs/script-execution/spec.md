## MODIFIED Requirements

### Requirement: Automatic timing of adjacent rotation inputs

In normal rotation timing, adjacent player inputs and immediate inputs chosen by live `if` or `while` SHALL use the earliest supported transition for the active owner's outgoing action, state and next input, subject to cinematic release and ordinary admission. A missing transition SHALL use the owner's completion policy. Authored `delay()` calls SHALL preserve this relationship. Timing SHALL consume no RNG draws and add zero latency by default.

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

#### Scenario: Zero switches while the Skill is still casting
- **GIVEN** Zero admits his armed Skill at 0 µs in normal rotation timing without a pause, switch restriction, authored delay or automatic entry action
- **WHEN** an immediately following explicit swap or implicit switch brings in an eligible ally
- **THEN** the switch starts at 500,000 µs, and an eligible subsequent ally action can start at that boundary
- **AND** if combat advances through 1,131,924 µs without a later interruption or pause, Zero's fourth Skill contact settles there under the original Skill command
- **AND** replay preserves switch time, original cast attribution, resource settlement and causal order

#### Scenario: Full recovery and delays retain their authored timing
- **GIVEN** a Redirect Skill has a provisional early switch opening
- **WHEN** the source runner reaches an ordinary automatic switch in full recovery mode
- **THEN** it advances to ordinary recovery before that switch
- **AND** normal rotation timing with `swap_delay` applies that delay to the resolved early switch boundary after the first press

### Requirement: Scenario input delay

`options input_delay=<duration>` and `options swap_delay=<duration>` SHALL accept nonnegative durations in exact microseconds and default independently to zero. After the first player input, execution SHALL add `swap_delay` once per explicit or implicit switch press and `input_delay` once per other press. Either delay SHALL add to any local `delay()` attached to that press. Automatic combat effects SHALL follow their own timing.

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
