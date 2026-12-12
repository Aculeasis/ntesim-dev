# Native WASM and Worker transport

## Purpose

Defines typed native/WASM interfaces, exact wire values and Worker agreement without duplicating Rust domain logic in JavaScript.

The [detailed reference](reference.md) retains interface formats, limits and supporting technical detail.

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

Transport and exact JSON or CSV export SHALL preserve integers outside JavaScript safe-integer range without lossy numeric serialization.

#### Scenario: Wide damage total
- **GIVEN** a report contains an exact integer larger than 2^53
- **WHEN** it crosses the WASM boundary and is exported
- **THEN** its decimal digits remain unchanged

### Requirement: Stale Worker isolation

Messages from replaced Workers or obsolete tasks SHALL NOT mutate the active task result.

#### Scenario: Late old Worker message
- **GIVEN** a fresh Worker owns the active task
- **WHEN** the replaced Worker emits a delayed result
- **THEN** that result is ignored and active task state is preserved

### Requirement: Compact exact rational wire encoding

The WASM binary transport and JSON report endpoints SHALL represent exact rationals as canonical `"<numerator>/<denominator>"` decimal strings interned by `NTE wire v1` without safe-integer precision loss.

#### Scenario: Crossing the WASM boundary with compact rationals
- **GIVEN** a combat scenario produces exact damage and carry rationals including numerators or denominators larger than 2^53 - 1
- **WHEN** the report is encoded via `NTE wire v1` or serialized by `export_source_report` and verified by `replay_source_report`
- **THEN** each rational arrives as an exact `"<numerator>/<denominator>"` decimal string retaining full integer precision

### Requirement: Normalized compact report parity

Native CLI, WASM endpoints, and Worker transport SHALL produce identical compact normalized reports, structured trace events, and delta timeline frames with zero schema drift or backward-compatibility shims.

#### Scenario: Paired native and WASM parity comparison
- **WHEN** identical scenario inputs execute on both native CLI and WASM Workers under parity checks
- **THEN** decoded catalogs, delta timelines, grouped energy fanouts, and structured trace events match with zero epsilon differences

#### Scenario: Resolving a detailed observation
- **GIVEN** multiple hits refer to one packet identity and replay reaches the final boundary
- **WHEN** a CLI or Studio consumer reads the report
- **THEN** it resolves hit ability and effect from the catalog and reconstructs the final timeline state from the reported observations
- **AND** reported actor, target and buff state remains available without repeated hit identifiers or repeated final target and buff snapshots

### Requirement: Single sample per compact chunk observation

A compact chunk response SHALL carry one sample per completed seed, in the same order as its aggregation observations.

#### Scenario: Publishing and aggregating a completed prefix
- **WHEN** Studio accepts and aggregates a compact chunk
- **THEN** its displayed samples and aggregation use the same per-seed values, including both clock bases and the exact seed
- **AND** a failure still provides the detailed report for the failed seed and preserves the completed prefix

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
- **WHEN** source artifacts, requests or reports use an obsolete single-clock contract or internally inconsistent dual-clock data
- **THEN** the affected import or replay boundary rejects them with a readable unsupported-contract or invalid-data diagnostic
- **AND** no compatibility shim guesses a relative duration or reconstructs missing native pauses from UI action names
- **AND** current portable result contracts require both summary bases rather than adapting obsolete single-basis summary fields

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

Detailed combat reports SHALL identify the initial actors, equipment, stats, targets, active slot, stamina profile, critical-roll policy, and declared incoming damage. Structured trial aggregation SHALL reject reports from a different setup than the declared request.

#### Scenario: Another loadout has the same seed interval
- **GIVEN** reports use the same engine, character slots, clock, and seed interval
- **WHEN** a report from another loadout enters structured trial aggregation
- **THEN** aggregation rejects the setup mismatch before adding that report to statistics

#### Scenario: Another incoming damage policy has the same loadout and seed interval
- **GIVEN** reports use the same engine, party, clock, and seed interval
- **WHEN** a report with a different incoming damage schedule or stochastic hurt policy enters structured trial aggregation
- **THEN** aggregation rejects the setup mismatch before adding that report to statistics

#### Scenario: A setup executes across multiple seeds
- **WHEN** a setup runs across multiple seeds, including different events sampled from the same hurt policy, or a detailed source report is replayed natively
- **THEN** its setup identity remains stable across those executions
