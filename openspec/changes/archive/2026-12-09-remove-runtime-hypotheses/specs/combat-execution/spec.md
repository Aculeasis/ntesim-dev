# Spec Delta

## ADDED Requirements

### Requirement: Supported combat uses the implemented model

Combat execution SHALL use the implemented mechanics for supported inputs. Current scenario contracts and reports SHALL omit hypothesis declarations and acceptance fields. A reached unsupported damage dependency SHALL prevent a successful result.

#### Scenario: An action executes supported mechanics

- **GIVEN** a scenario with a legal supported action, build, and targets
- **WHEN** the action executes
- **THEN** the engine applies its implemented mechanics and returns combat results without hypothesis metadata

#### Scenario: A reached dependency lacks a supported implementation

- **WHEN** an executed action reaches an unsupported damage dependency
- **THEN** the engine reports the unsupported dependency and the run is ineligible for a successful comparison

#### Scenario: Effective resistance is negative

- **GIVEN** applicable resistance reduction leaves effective resistance `R < 0`
- **WHEN** direct damage, reaction damage, Break damage or a formula check evaluates that resistance
- **THEN** the resistance factor is `1 − R / (1 − R)`

## MODIFIED Requirements

### Requirement: Normalized report provenance and tables

Combat reports SHALL store unique evidence items, packet metadata templates, and buff definitions in shared report catalogs rather than repeating static prose or identical metadata objects per command or hit.

#### Scenario: Repeated ability hits and talent projections
- **GIVEN** a combat scenario executes multiple actions and hits from the same ability and damage effect
- **WHEN** the native report is serialized
- **THEN** each unique evidence record and metadata template is stored once in its shared catalog and referenced by identifier or index
- **AND** identical static action ledger and talent projection entries group their matching `command_indices`

### Requirement: Explicit mode-timer pause lifecycle

All supported Ultimates SHALL pause the mode timer during their cinematic phase, using explicit content-owned start and release transitions with retained provenance. Relative time SHALL equal absolute time minus the union of elapsed timer-pause intervals. Pausing enemies or a local actor SHALL NOT by itself declare a mode-timer pause.

#### Scenario: Overlapping timer pauses
- **GIVEN** timer pauses occupy absolute intervals `[1s,4s)` and `[2s,5s)`
- **WHEN** combat is observed at absolute 7 seconds
- **THEN** total paused time is four seconds and relative elapsed time is three seconds
- **AND** ending one overlapping owner does not resume the timer while another owner still pauses it

#### Scenario: Ordinary Ultimate cinematics pause the timer
- **GIVEN** a supported character other than Hotori legally commits an Ultimate
- **WHEN** its modeled cinematic pause begins and reaches the actual configured release transition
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

## REMOVED Requirements

### Requirement: Bounded custom model declarations

**Reason**: Mechanics rationale is documented with each owner. Scenarios use the engine's implemented rules.

**Migration**: Remove model declarations from scenario inputs and their consumers. Read combat results and existing source evidence from the current report.
