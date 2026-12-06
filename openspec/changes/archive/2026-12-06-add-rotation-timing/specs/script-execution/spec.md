# Spec Delta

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

## ADDED Requirements

### Requirement: Scenario rotation timing

`options rotation_timing` SHALL accept `normal` and `full_recovery` and default to `normal`. In full recovery mode ordinary completion SHALL replace automatic input windows. Explicit windows, cinematic release, press delays, stop policies and ordinary admission SHALL retain their existing semantics.

#### Scenario: An ordinary Skill recovers before an Ultimate
- **GIVEN** active Akane uses ordinary tap Skill at zero with sufficient Ultimate energy and no external pause
- **WHEN** her first Ultimate immediately follows with `rotation_timing=full_recovery`
- **THEN** it starts at 1,498,994 µs and the Skill hit at 345,126 µs remains settled
- **AND** replay preserves these times

#### Scenario: An immediate branch uses settled recovery state
- **WHEN** a live condition follows an action in full recovery mode without an explicit window
- **THEN** it evaluates after ordinary completion with the events settled through that instant

#### Scenario: An explicit input window still yields early
- **WHEN** a supported explicit window is reached in full recovery mode
- **THEN** the script yields at that window subject to its normal conditions

#### Scenario: An unsupported timing value is authored
- **WHEN** a script declares a value other than `normal` or `full_recovery`
- **THEN** validation reports a located configuration diagnostic
