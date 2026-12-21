## ADDED Requirements

### Requirement: Grounded Normal after Critical Riposte

Live scripts and replay SHALL use the outgoing Critical Riposte's [follow-up window](../../../../../../docs/mechanics/shared/action-timing.md#follow-up-inputs) for the next eligible grounded Normal. Reached owner pauses SHALL shift the window. An expired or interrupted Riposte SHALL grant no continuation.

#### Scenario: An immediate attack continues into Normal 3
- **WHEN** Nanally, Mint or Daffodil performs a Critical Riposte and immediately attacks again
- **THEN** the next Normal uses stage 3 and subsequent inputs continue from that stage
- **AND** the Normal stage query at the opening agrees with the attack

#### Scenario: Form and avatar select the destination
- **WHEN** a grounded Normal follows a Critical Riposte within its active window
- **THEN** ordinary Blackbird continues at stage 2 and transformed Blackbird at stage 3
- **AND** armed female Zero continues at stage 2 and armed male Zero at stage 1

#### Scenario: A late press restarts the chain
- **WHEN** the Riposte follow-up window has closed and ordinary recovery has finished
- **THEN** the next plain Normal starts at stage 1
