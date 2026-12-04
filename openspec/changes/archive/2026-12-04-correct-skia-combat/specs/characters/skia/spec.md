## MODIFIED Requirements

### Requirement: Shadow Hound & State 38 Entry Window

With the Skia entry-state model, casting Skill SHALL deliver six contacts and grant a five-second Gnaw control window to a living on-field Skia. An eligible teammate entry MAY use the outgoing Gnaw state before it is cleared.

#### Scenario: Skill cast and State 38 entry window

- **GIVEN** Skia has Skill off cooldown
- **WHEN** Skill input is committed
- **THEN** six Shadow Hound Chase packets are emitted
- **AND** the 15-second cooldown begins at the cooldown marker
- **AND** the five-second Gnaw window begins at the configured control marker.

### Requirement: Burst "The Pack" Execution

Casting Burst SHALL consume 100 energy, deliver a spread strike followed by three converge bites, and start the 15-second Fang Thrust damage window. The public Burst pause SHALL release at the bound montage notify.

#### Scenario: Burst commit

- **GIVEN** Skia has 100 energy
- **WHEN** Burst input is committed
- **THEN** 100 energy is consumed
- **AND** the spread and three converge packets settle for their modeled recipients
- **AND** reached Fang Thrust damage receives The Pack and Apprehension modifiers during the window.

### Requirement: Unclaimed outro expiry

An unclaimed Gnaw window SHALL expire after five seconds and cease producing contact attacks. The target lock keeps its own expiry.

#### Scenario: No teammate enters

- **GIVEN** Gnaw has started
- **WHEN** five seconds elapse without a qualifying teammate switch
- **THEN** Gnaw expires and its contact attacks cease.

## ADDED Requirements

### Requirement: Fang Thrust lock during Gnaw

The modeled Skill lock SHALL remain available for Gnaw contacts. The lock SHALL carry three fangs for Resonance 6 and use the six-second base or twelve-second A4 Tailed duration.

#### Scenario: Gnaw contact retains the lock

- **GIVEN** the Skill target has a live Fang Thrust lock and Skia is in Gnaw
- **WHEN** a modeled contact lands
- **THEN** the Gnaw damage packet settles without consuming the lock
- **AND** A6 adds 20 percentage points to the Gnaw attack ratio.

### Requirement: Esper Cycle from Skia packets

Skia's connected native Normal, Skill and Gnaw packets SHALL use their configured Cycle values under the shared packet resource rules.

#### Scenario: Skill Cycle accrual

- **GIVEN** Skia has zero Cycle, standard Cycle efficiency and a living selected target
- **WHEN** all six direct Skill packets deal positive HP loss
- **THEN** Skia accrues nine Cycle before any Gnaw contacts settle.

### Requirement: Suppression reapplication

At breakthrough 2, a modeled Skill lock on a dummy with Remora SHALL reapply Remora once.

#### Scenario: Skill lock against a Remora target

- **GIVEN** the selected target is already under Remora and Skia has Suppression
- **WHEN** the Skill establishes its lock
- **THEN** Skia reapplies Remora once for that lock.

## REMOVED Requirements

### Requirement: Fang Thrust Mark & Consumption

The Gnaw contact rule is owned by Fang Thrust lock during Gnaw.
