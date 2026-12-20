## MODIFIED Requirements

### Requirement: Automatic timing of adjacent rotation inputs

Adjacent inputs, including live branch choices, SHALL use the earliest supported owner transition or ordinary completion if unknown. Offensive inputs SHALL preserve pending direct hits and cast effects without waiting for independent deliveries. Jump and Dodge SHALL use native gates even when clipping hits. Cinematic release and admission still apply. Local delays SHALL preserve the transition. Timing SHALL consume no RNG draws and add no default latency.

#### Scenario: An ordinary Skill chains into an available Ultimate
- **GIVEN** active Akane uses [ordinary tap Skill](../../../../../../docs/mechanics/characters/akane/action-damage.md#4-montage-timing-projectile-delivery-hitpause-and-cancelswitch-gates) with sufficient Ultimate Energy and no external pause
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
- **AND** a failed cooldown, resource or state check at admission produces the ordinary diagnostic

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
- **GIVEN** Zero admits his [armed Skill](../../../../../../docs/mechanics/characters/zero/action-damage.md#follow-up-inputs) without a pause, switch restriction, authored delay or automatic entry action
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

## ADDED Requirements

### Requirement: Exact press timing

The source runner SHALL support a nonnegative microsecond-precise `after` duration on an incoming input measured from the preceding actual player press. It SHALL replace automatic timing and scenario latency for that press and reject missing anchors, elapsed deadlines, local delay conflicts and illegal presses. Source validation SHALL reject authored windows and rotation timing options.

#### Scenario: Deliberate interruption
- **WHEN** an available Ultimate follows a Skill with `after=300ms`
- **THEN** the press occurs exactly 300000 microseconds after the Skill with due events settled
- **AND** replay preserves command times and cancellation

#### Scenario: Early movement
- **WHEN** an exact jump precedes its legal gate
- **THEN** the run reports the failed press without silently waiting

## REMOVED Requirements

### Requirement: Scenario rotation timing
**Reason**: One automatic policy covers ordinary rotations.
**Migration**: Use `wait(0)` for ordinary recovery.

### Requirement: Skill windows in authored scripts
**Reason**: The next input determines its gate.
**Migration**: Remove window parameters and use after for deliberate timing.
