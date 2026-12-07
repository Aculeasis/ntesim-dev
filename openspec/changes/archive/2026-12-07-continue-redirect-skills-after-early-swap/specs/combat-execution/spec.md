# Spec Delta

## MODIFIED Requirements

### Requirement: Player inputs respect cinematic release

Player inputs that cancel a live animation SHALL wait for their applicable action gate and the end of every active finite cinematic pause. Live source and its replays SHALL wait for cinematic release even when ordinary recovery ends first.

#### Scenario: An adjacent source input can cancel after the pause
- **GIVEN** a finite cinematic has a native cancel window for the next directly authored input
- **WHEN** the cancel window opens before the cinematic releases
- **THEN** the input executes at the release boundary if it still passes admission
- **AND** the world timer stays paused through that boundary

#### Scenario: An input mode does not bypass the pause
- **WHEN** a player uses a swap, attack, ability, jump, dodge, or another input to cancel a live animation
- **THEN** the same cinematic release gate applies to that input

#### Scenario: The later gate controls execution
- **GIVEN** a finite cinematic releases before the next input's native cancel or recovery gate
- **WHEN** the following input is scheduled through the source runner
- **THEN** it waits until its later native gate and obeys ordinary cooldown and resource checks

#### Scenario: A direct command attempts to cancel during the pause
- **GIVEN** a native cancel gate has opened while a finite cinematic pause remains active
- **WHEN** a timestamped player command attempts to cancel it before cinematic release
- **THEN** admission rejects the command and leaves the pause active

## ADDED Requirements

### Requirement: Modeled switch windows for Redirect Skills

Each eligible Redirect Skill variant SHALL configure its switch coordinate independently of Jump. Identified earlier Jump windows SHALL seed provisional coordinates. Admission SHALL honor applicable switch locks and cinematic release. Resolved direct windows SHALL take precedence, and variants without an eligible opening SHALL retain their existing policy. Owner records SHALL identify provisional timings and their evidence.

#### Scenario: A Jump window supplies a provisional switch opening
- **GIVEN** the admitted Redirect variant has an identified Jump window with no resolved direct switch opening, and the variant participates in the model
- **WHEN** the next input attempts a real switch
- **THEN** the same owner clock projects the independent switch coordinate, including applicable reached pauses
- **AND** direct and source-driven switches obey the same opening, current lock, incoming actor and switch eligibility checks
- **AND** the mechanics record identifies the Jump marker and the inferred switch rule

#### Scenario: A separate restriction outlasts the Jump opening
- **GIVEN** the inferred opening occurs before a live owner-specific switch restriction or cinematic release ends
- **WHEN** a switch is attempted at the earlier opening
- **THEN** admission remains blocked until the applicable restriction clears and ordinary checks permit the switch

#### Scenario: Zero uses the 500 ms override
- **GIVEN** Zero commits his armed Redirect Skill with no other applicable pause or restriction
- **WHEN** an input attempts a direct switch to an eligible ally
- **THEN** the opening for that cast is exactly 500,000 µs after Skill admission
- **AND** a press at 499,999 µs fails with the normal recovery diagnostic

#### Scenario: Exceptions retain their existing policy
- **WHEN** the outgoing cast is Chiz's held Skill or the separate buffered Full Grain tap from held Half Grain, Iroi's held Transform, any Linko Redirect variant, or Skia's under-roof Shadow Hound Chase
- **THEN** its existing switch timing and continuation behavior apply

#### Scenario: Lacrimosa's selected technique resolves its own opening
- **WHEN** Lacrimosa uses an ordinary or earned Morning Tomato with a following switch
- **THEN** its own Jump window supplies the provisional opening
- **AND** every Devilish Gift technique retains its existing 250,000 µs opening tied to the extracted transformation marker and its existing effect delivery

### Requirement: Redirect Skill continuation after an early switch

An admitted early switch under the Redirect Skill model SHALL transfer field control while the outgoing cast continues from its current progress. Pending effects SHALL retain source cast, ownership, targeting, clocks and causal ordering. Costs and cooldowns SHALL settle once under their existing rules. The incoming character SHALL use normal field-entry and action admission.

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
