## MODIFIED Requirements

### Requirement: Progressing action exceptions

The current cinematic's action, Hotori's active Katana, reserved-stop drain and replay direct actions SHALL progress through their supported pause. A finite Skill continuing after an early switch SHALL advance through cinematics and active Time Stop, including direct requests and action deadlines. Exceptions SHALL respect generation, ownership and other applicable pauses. Unrelated recovery, delayed deliveries and ordinary world timers SHALL pause.

#### Scenario: Cinematic can finish while world timers stand still
- **WHEN** a legal ordinary Ultimate executes its cinematic
- **THEN** its finite direct packets and release event can settle while ordinary cooldowns, statuses and unrelated delayed packets retain their remaining time

#### Scenario: Replay creates a persistent producer
- **WHEN** a Hotori replay dispatches its direct packets and deploys a persistent field
- **THEN** direct packets follow the permitted replay timeline, while field lifetime and periodic production follow the separate object policy
- **AND** actual ally identity, caps, costs and replay deduplication remain preserved

#### Scenario: An outgoing Skill overlaps an ally cinematic
- **WHEN** a continuing Skill has direct hits due during the incoming character's ordinary cinematic
- **THEN** the hits settle once on the original cast timeline while world cooldowns remain paused

#### Scenario: An outgoing Skill overlaps active Time Stop
- **WHEN** a continuing Skill has direct hits due during active Time Stop
- **THEN** its cast advances without advancing ordinary world cooldowns

### Requirement: Redirect Skill continuation after an early switch

An admitted early switch SHALL transfer control while the outgoing Skill continues. Pending work SHALL retain source cast, ownership, targeting, clocks and causal ordering. Costs and cooldowns SHALL settle once. Normal entry and action checks SHALL apply. A copied Devilish Gift form SHALL block re-entry until the later of personal cooldown and modeled transformation end. Explicit and implicit early returns SHALL fail as cooldown violations without waiting.

#### Scenario: The outgoing Skill still has requests to issue
- **GIVEN** a living outgoing actor has a continuing Redirect Skill with a later damage or effect request due after its switch opening
- **WHEN** an eligible ally takes the field and acts before that request is due
- **THEN** the outgoing Skill issues the request once at its own modeled deadline with its original actor and cast identity
- **AND** the incoming actor's action follows its own clock and admission rules
- **AND** later damage, cooldowns, resource grants, and field time appear on the existing combat-time axis

#### Scenario: Field exit and interruption have distinct effects
- **GIVEN** an eligible Redirect Skill is still casting
- **WHEN** a real early switch is admitted
- **THEN** ordinary field-exit effects settle while the continuing cast retains its eligible work
- **AND** subsequent valid interruption, source defeat, combat end, or explicit owner conditions still govern pending work and independent deliveries

#### Scenario: Rejected and no-op switches leave the cast intact
- **WHEN** a proposed switch is rejected or selects the current actor
- **THEN** the cast retains its current progress and pending work without starting a second cast or applying any field-exit effect

#### Scenario: Returning to a copied form
- **GIVEN** personal switch cooldown has expired while the copied form is still active off field
- **WHEN** an input attempts to switch back before the form deadline
- **THEN** the run is incomplete at that press without field transfer or entry effects
- **AND** an otherwise eligible return at the deadline succeeds before full recovery

## REMOVED Requirements

### Requirement: Modeled switch windows for Redirect Skills

**Reason**: Successful departures before Jump and recovery invalidate the provisional Jump-based rule.
**Migration**: Use Skill departure at commitment. Add explicit delay to a rotation that needs time for an earlier character to become available.

## ADDED Requirements

### Requirement: Skill departure at commitment

Each [Redirect Skill](../../../../../../docs/mechanics/shared/action-timing.md#redirect-skill-swaps) SHALL allow a real switch from commitment without waiting for Jump, Move or recovery. Admission SHALL honor explicit switch restrictions, required hold or release input, cinematic release and independent switch delay. Other follow-up inputs SHALL retain their own windows.

#### Scenario: Unrestricted Skill
- **WHEN** the next input switches away from an unrestricted tap Skill
- **THEN** direct and source-driven switches can transfer at commitment with zero switch delay
- **AND** a configured switch delay offsets the press once

#### Scenario: A separate restriction outlasts the opening
- **GIVEN** a Skill with a live switch restriction or cinematic
- **WHEN** a switch is attempted before release
- **THEN** admission remains blocked until applicable restrictions clear

#### Scenario: Explicit timing for one variant
- **GIVEN** one variant has a direct switch restriction and another opens immediately
- **WHEN** the first variant is admitted without a longer restriction
- **THEN** a switch one microsecond before its override fails with the recovery diagnostic
- **AND** the switch at the override is eligible regardless of the other variant's opening
