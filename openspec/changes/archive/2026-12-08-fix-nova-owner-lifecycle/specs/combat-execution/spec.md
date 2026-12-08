## ADDED Requirements

### Requirement: Nova timers by damage owner

On each living dummy, the simulator SHALL keep one independent Nova per damage owner. Each application SHALL schedule Mental damage at five world seconds and expiry at 5.1 world seconds. Reapplication by the same damage owner SHALL immediately settle that owner's pending Mental damage once and replace the timer.

#### Scenario: An owner reapplies before the first packet

- **GIVEN** a Nova is applied at zero and the same damage owner reapplies it at two world seconds
- **THEN** the two Mental packets are delivered at two and seven world seconds

#### Scenario: Another owner applies Nova

- **GIVEN** a Nova is applied at zero and another damage owner applies Nova to the same dummy at two world seconds
- **THEN** each Mental packet uses its own damage owner and is delivered at five and seven world seconds respectively

### Requirement: Nova status end

The dummy SHALL remain afflicted while any owner's Nova is active. Only natural expiry of the last Nova on a living dummy SHALL trigger effects that require the target's Nova status to end.

#### Scenario: An earlier Nova ends and the target remains afflicted

- **GIVEN** two Novas are applied at zero and two world seconds on a dummy that survives both
- **WHEN** the earlier Nova either detonates early on same-owner replacement or expires with another Nova active
- **THEN** the target retains the Nova status
- **AND** eligible status-end effects run only at 7.1 world seconds if the target receives no further Nova
