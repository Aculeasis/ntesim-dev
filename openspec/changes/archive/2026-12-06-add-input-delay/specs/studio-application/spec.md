# Spec Delta

## ADDED Requirements

### Requirement: Input delay in Settings

Studio Settings SHALL display **Input delay (ms)** using the current editor script's `input_delay` value or `0` when omitted. Applying a valid positive value SHALL add or update the option in the current editor source. Applying zero SHALL leave the option absent. Invalid durations SHALL receive feedback and SHALL leave the source unchanged.

#### Scenario: Applying the default leaves the option absent
- **GIVEN** the editor script omits `input_delay`
- **WHEN** the user opens Settings and applies changes with **Input delay (ms)** at `0`
- **THEN** the field displays `0` and the editor script still omits `input_delay`

#### Scenario: An applied delay travels with the script
- **WHEN** the user sets **Input delay (ms)** to `20.125` and applies Settings
- **THEN** the editor script declares an input delay of exactly 20,125 µs
- **AND** opening Settings from that source shows `20.125` even in a fresh session
- **AND** runs, script export and script share use the edited source

#### Scenario: Reset an authored delay
- **GIVEN** the current editor script explicitly declares `input_delay`
- **WHEN** the user applies `0` in Settings
- **THEN** the `input_delay` option is removed and unrelated source content is preserved by the normal Settings source edit

#### Scenario: Reject an invalid Settings value
- **WHEN** the user applies a negative delay or a delay that is not representable in whole microseconds
- **THEN** Settings shows a validation error and leaves the editor source unchanged

### Requirement: Guidance for player input timing

Studio SHALL recommend `delay()` for modeling hesitation between button presses and identify `wait()` as an intentional idle interval after ordinary action completion.

#### Scenario: Find the local delay from Settings
- **WHEN** the user opens Settings for timing controls
- **THEN** the help near **Input delay (ms)** points to `delay()` for an individual input and explains when to use `wait()`
