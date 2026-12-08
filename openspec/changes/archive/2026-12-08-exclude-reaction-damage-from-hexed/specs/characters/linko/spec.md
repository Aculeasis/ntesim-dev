# Linko Delta

## MODIFIED Requirements

### Requirement: Hexed Reaction Application

Linko's Burst and special abilities SHALL apply the Hexed status. While Hexed is active, damage eligible under the shared Hexed rule SHALL use the active Hexed coefficient.

#### Scenario: Hexed reaction trigger

- **GIVEN** a surviving enemy has Hexed status
- **WHEN** a teammate deals eligible Anima or Incantation HP damage to the enemy
- **THEN** the Hexed follow-up is computed and delivered using the active coefficient
