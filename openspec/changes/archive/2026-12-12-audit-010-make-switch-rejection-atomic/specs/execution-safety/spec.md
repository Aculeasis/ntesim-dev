# Spec Delta

## MODIFIED Requirements

### Requirement: Atomic rejected operations

A rejected operation SHALL preserve the state covered by its transaction and retain previously committed events for partial replay. Switch admission SHALL include provisional revival, substituted support and any bound entry parry in the same rejection boundary.

#### Scenario: Rejected resource spend
- **GIVEN** an operation requires more resources than are available
- **WHEN** admission fails
- **THEN** its costs and state changes are not partially applied and previous settled effects remain available

#### Scenario: An entry parry invalidates a prospective revival
- **GIVEN** a regressed ally is eligible for revival but lacks the required entry charge
- **WHEN** a switch with an assumed entry parry is rejected
- **THEN** the former actor remains active and the ally retains its pre-switch HP and resources
- **AND** revival availability, regression state and scheduled work remain as they were after prior settled events

#### Scenario: Support would replace the requested entry
- **GIVEN** the requested switch would deliver Sheep Support without changing the active actor
- **WHEN** the input also requires an entry parry
- **THEN** the switch fails without spending Cycle, starting a cooldown, delivering support or recording a successful parry
