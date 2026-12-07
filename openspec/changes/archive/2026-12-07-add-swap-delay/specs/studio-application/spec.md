## MODIFIED Requirements

### Requirement: Input delay in Settings

Studio Settings SHALL display **Input delay (ms)** and **Swap delay (ms)** using the current editor script's `input_delay` and `swap_delay`, respectively, each defaulting to `0` when omitted. Applying a valid positive value SHALL add or update the corresponding option in the current editor source. Applying zero SHALL leave the corresponding option absent. Invalid durations SHALL receive feedback and SHALL leave the source unchanged.

#### Scenario: Applying the default leaves the option absent
- **GIVEN** the editor script omits both delay options
- **WHEN** the user opens Settings and applies changes with both delay fields at `0`
- **THEN** both fields display `0` and the editor script still omits both options

#### Scenario: An applied delay travels with the script
- **WHEN** the user sets **Input delay (ms)** to `20.125` and **Swap delay (ms)** to `60.375` and applies Settings
- **THEN** the editor script declares an input delay of exactly 20,125 µs and a swap delay of exactly 60,375 µs
- **AND** opening Settings from that source shows both values even in a fresh session
- **AND** runs, script export and script share use the edited source

#### Scenario: Reset an authored delay
- **GIVEN** the current editor script explicitly declares both delay options
- **WHEN** the user applies `0` to one delay field in Settings
- **THEN** the corresponding option is removed and the other delay and unrelated source content are preserved by the normal Settings source edit

#### Scenario: Reject an invalid Settings value
- **WHEN** the user applies a negative delay or a delay that is not representable in whole microseconds in either field
- **THEN** Settings shows a validation error and leaves the editor source unchanged

### Requirement: Guidance for player input timing

Studio SHALL describe which player inputs each delay field affects, recommend `delay()` for modeling hesitation between button presses and identify `wait()` as an intentional idle interval after ordinary action completion.

#### Scenario: Find the local delay from Settings
- **WHEN** the user views the timing settings
- **THEN** the delay help points to `delay()` for an individual input and explains when to use `wait()`
- **AND** it identifies explicit and implicit switches as presses that receive the swap delay
