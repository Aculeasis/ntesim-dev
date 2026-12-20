# Spec Delta

## ADDED Requirements

### Requirement: Good Boy upgrade on attempted Suppress

[Good Boy](../../../../../../docs/mechanics/weapons/good-boy/passive.md) SHALL upgrade its live team ATK bonus once after the wearer's Sakiri Ultimate attempts Suppress on a surviving target, including an immune target. The original 20 World second deadline SHALL remain unchanged.

#### Scenario: Suppress blocked by immunity
- **WHEN** the first connected Ultimate hit attempts Suppress against a living immune target
- **THEN** the hit uses the initial weapon bonus and subsequent hits use the upgraded bonus until expiry
- **AND** the attempt produces neither a control application nor Impish Trick

#### Scenario: Multiple targets
- **WHEN** one Ultimate reaches both immune and controllable targets
- **THEN** only the controllable target receives Suppress and the team receives a single weapon upgrade
