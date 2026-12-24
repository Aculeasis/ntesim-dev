# Native WASM and Worker transport

## Purpose

Preserve native results, diagnostics and exact values across the [WASM and Worker interfaces](reference.md).

## Requirements

### Requirement: Shared engine agreement

Native, WASM and Worker consumers SHALL preserve equivalent inputs, engine results, typed diagnostics and deterministic causal order. Dummy references SHALL resolve against the declared target count using the full authored index regardless of host integer width.

#### Scenario: Shared source inspection
- **GIVEN** native and WASM inspect the same source with the same content
- **WHEN** their typed responses are compared
- **THEN** ordered party stats, resources and source diagnostic ranges agree

#### Scenario: An out-of-range index would wrap to the first dummy
- **GIVEN** one declared dummy and an incoming source or dummy observation target equal to 4294967296
- **WHEN** the same source is compiled on native and WASM
- **THEN** both reject the reference as an unknown target with the same diagnostic range and no executable artifact
- **AND** evaluating an expression with the same value or using the canonical identifier t4294967296 also yields an unknown target

#### Scenario: A valid zero index
- **GIVEN** one declared dummy
- **WHEN** an incoming source or dummy observation target uses numeric zero or t0
- **THEN** both hosts bind the event to the first dummy

### Requirement: Exact wide integers

Transport and JSON or CSV export SHALL preserve integers beyond JavaScript's safe range. [Compact observations](reference.md) with CRIT statistics SHALL reconcile each actor's exact rounded damage with its over-cap subtotal and the sum of all actor totals with the exact damage bins.

#### Scenario: Wide damage total
- **WHEN** an exact total larger than 2^53 crosses WASM and is exported
- **THEN** retain every decimal digit

#### Scenario: Adjacent integers round to the same floating-point damage
- **GIVEN** all hits of one actor are over cap and deal 10800000000001612 total damage
- **WHEN** a JSON or binary chunk reports 10800000000001613 or 10800000000001611 over-cap damage
- **THEN** reject the entire chunk and allow the same seeds to be retried

#### Scenario: Another actor supplies the remaining damage
- **WHEN** a compact observation attributes more over-cap damage to an actor than that actor dealt
- **THEN** reject the chunk even if the team dealt enough damage to cover the subtotal

### Requirement: Stale Worker isolation

Only the current Worker and task SHALL update the active result.

#### Scenario: Late reply
- **WHEN** a replaced Worker sends a delayed result or error
- **THEN** ignore it without changing active state

### Requirement: Compact exact rational wire encoding

JSON and WASM SHALL encode `Ratio`, `ExactFraction` and `WideFraction` as canonical decimal `numerator/denominator` strings. NTE wire v1 interns them.

#### Scenario: Wide numerator or denominator
- **WHEN** damage or carry terms exceed 2^53−1
- **THEN** preserve every digit through binary transport, `export_source_report` and `replay_source_report`

### Requirement: Normalized compact report parity

CLI, WASM and Workers SHALL agree exactly on normalized reports.

#### Scenario: Same request
- **WHEN** native and WASM Workers execute identical inputs
- **THEN** decoded catalogs, delta timelines, grouped energy grants and structured events match exactly

#### Scenario: Shared packet
- **WHEN** multiple hits reference one packet and replay reaches the final frame
- **THEN** resolve ability and effect from the catalog and reconstruct final actor, target and buff state without duplicate identifiers or snapshots

### Requirement: Single sample per compact chunk observation

Compact chunks SHALL carry one sample per completed seed in aggregation order.

#### Scenario: Failed seed
- **WHEN** a chunk ends in failure
- **THEN** display and aggregate the same completed prefix with exact seeds and both clock bases, retaining the detailed failure separately

### Requirement: Dual-clock execution agreement

Native CLI, WASM and Worker execution SHALL agree on relative limits, absolute timestamps, pause kinds, timer-policy identity, retained timer state, both elapsed durations, canonical relative DPS and both report summary bases. Sample, compact batch, replay and resume SHALL preserve this agreement and stopping causes without deriving gameplay pause rules or shield-capacity integrals in TypeScript.

#### Scenario: Paused execution across transport boundaries
- **GIVEN** identical source, seed and limits for rotations using ordinary Ultimate cinematic pauses and Hotori's extended Time Stop
- **WHEN** native, WASM and Worker consumers execute it
- **THEN** both elapsed totals, exact damage, pause boundaries, pending effects and relative DPS agree
- **AND** ordinary cooldown/buff remainders, paused DoT phase, deployed-object expiry and B2 bud exceptions agree under the selected timer policy
- **AND** loading that seed as a detailed sample agrees with the durations previously delivered in its compact observation
- **AND** relative/absolute DPS, retained/granted EPS, HPS and correctly weighted SHP agree with their native per-trial and aggregate values

#### Scenario: Resume verifies both elapsed durations
- **GIVEN** a stopped multi-seed run has a delivered prefix containing timer pauses
- **WHEN** a fresh Worker reconstructs the prefix before continuing
- **THEN** Rust verifies both duration values and their relative-DPS relationship for every retained seed
- **AND** the timer-policy identity and recomputed paused-state effects belong to the same retained execution contract
- **AND** altered duration data fails resume verification without becoming a successful continuation
- **AND** both summary bases, including relative SHP, participate in retained-prefix verification

#### Scenario: Current clock contract is required
- **WHEN** source artifacts, requests or reports omit a required clock or contain inconsistent clock data
- **THEN** the affected import or replay boundary rejects them with a readable unsupported-contract or invalid-data diagnostic
- **AND** the consumer never infers duration or pauses from action names
- **AND** portable reports require both summary bases

#### Scenario: Exact interval and elapsed validation
- **WHEN** clock data crosses native JSON, binary WASM transport or Worker report restoration
- **THEN** integer microseconds and existing exact rational damage retain their precision and validate against the same clock invariants
- **AND** invalid interval bounds, union totals or zero-relative-duration rate encodings cannot silently become finite relative DPS
- **AND** zero-denominator relative EPS, HPS and SHP remain unavailable through the same boundaries

#### Scenario: Basis selection uses delivered values
- **GIVEN** a restored or newly completed run has valid native data for both bases
- **WHEN** the user changes the Results time basis
- **THEN** presentation selects the corresponding delivered values without a simulation, replay or sample regeneration request
- **AND** damage, resource totals, canonical comparison eligibility and absolute timeline data remain unchanged

### Requirement: Structured trial reports retain their combat setup identity

Detailed reports SHALL identify initial actors, equipment, stats, targets, active slot, stamina profile, critical policy and incoming damage. Aggregation SHALL validate this setup before admitting a report.

#### Scenario: Mismatched setup
- **WHEN** a report has matching engine, slots, clock and seeds but different gear or incoming damage policy
- **THEN** reject it before updating statistics

#### Scenario: Same policy
- **WHEN** multiple seeds sample one hurt policy or a detailed source report is replayed
- **THEN** retain the original setup identity

### Requirement: On-demand damage inspection

The [WASM interface](reference.md) SHALL return exact hit calculations for a requested compiled source and seed separately from ordinary trial observations and saved reports.

#### Scenario: Inspect a completed sample
- **WHEN** a caller requests calculations for the loaded seed
- **THEN** return the identity, timing, total and ordered hit evidence needed to verify it against the delivered sample
- **AND** reject incomplete executions without exposing partial calculations

#### Scenario: Simulate without inspection
- **WHEN** a caller runs trials without requesting calculations
- **THEN** neither the initial detailed sample nor compact batches collect or transfer inspection factors

### Requirement: Retired research operations are unavailable

WASM direct transport and invoke SHALL reject `simulate_rotation`, `run_batch`, `verify_tabular` and `enumerate_compositions` as unsupported. JavaScript adapters SHALL omit their convenience methods and Worker SHALL reject their former commands. Retained source trials, structured game/program execution and exact transport SHALL remain available.

#### Scenario: A legacy dynamic operation
- **WHEN** a caller sends a retired action through direct binary/JSON transport, byte transport or invoke
- **THEN** it receives an unsupported-action error rather than an alias, placeholder result or successful empty report

#### Scenario: A legacy Worker command
- **WHEN** a caller sends `SIMULATE_ROTATION`, `RUN_BATCH`, `VERIFY_TABULAR` or `ENUMERATE_COMPOSITIONS`
- **THEN** Worker responds with an unsupported-request error

#### Scenario: Retained source and game transport
- **WHEN** native and WASM execute equivalent authored source or retained structured game inputs
- **THEN** complete reports preserve exact arithmetic, integer precision and causal ordering under the shared engine contract

### Requirement: Rotation warning aggregation

Native and browser reports SHALL retain warning summaries for the delivered trials, grouping by cause and character with affected trial counts, total wait, skips and up to five distinct source lines per character and cause.

#### Scenario: Two hits in one trial
- **WHEN** two Skill cooldown waits occur in only one of ten completed trials
- **THEN** the combined report counts one affected trial and includes both waits even after resume
