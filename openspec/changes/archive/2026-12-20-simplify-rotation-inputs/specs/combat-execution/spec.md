## MODIFIED Requirements

### Requirement: Player inputs respect cinematic release

Except for an Ultimate interrupting its own Elyms Skill pause, player inputs that cancel a live animation SHALL wait for their applicable action gate and the end of every active finite cinematic pause. Outside that exception, live source and its replays SHALL wait for cinematic release even when ordinary recovery ends first.

#### Scenario: An adjacent source input can cancel after the pause
- **GIVEN** a finite cinematic has a native cancel window for the next directly authored input
- **WHEN** the cancel window opens before the cinematic releases
- **THEN** the input executes at the release boundary if it still passes admission
- **AND** the world timer stays paused through that boundary

#### Scenario: An input mode does not bypass the pause
- **WHEN** a player uses a swap, attack, ability, jump, dodge, or another input to cancel a live animation outside the exception
- **THEN** the same cinematic release gate applies to that input

#### Scenario: The later gate controls execution
- **GIVEN** a finite cinematic releases before the next input's native cancel or recovery gate
- **WHEN** the following input is scheduled through the source runner
- **THEN** it waits until its later native gate and obeys ordinary cooldown and resource checks

#### Scenario: A direct command attempts to cancel during the pause
- **GIVEN** outside the exception a native cancel gate has opened while a finite cinematic pause remains active
- **WHEN** a timestamped player command attempts to cancel it before cinematic release
- **THEN** admission rejects the command and leaves the pause active

## ADDED Requirements

### Requirement: Deliberate Ultimate interruption

An available same-owner Ultimate SHALL be able to interrupt a Skill or attack before its normal follow-up gate. Admission SHALL check costs, cooldowns and owner restrictions. Execution SHALL keep settled work and independent deliveries, cancel remaining cast work and end only an interrupted Elyms Skill pause.

#### Scenario: Immediate Ultimate during Elyms Skill
- **WHEN** Elyms starts her Ultimate at the same timestamp as her second or third Skill
- **THEN** the outgoing pause ends at that timestamp and the Ultimate pause applies once
- **AND** later interrupted contacts do not land
