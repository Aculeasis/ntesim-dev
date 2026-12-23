## ADDED Requirements

### Requirement: Mental settlement and distribution

Direct Mental damage and standard Nova SHALL use the recipient's Mental resistance at delivery under the [damage rules](../../../../../../docs/mechanics/shared/damage-and-stat-zones.md#resistance). Studio trials SHALL measure each owner's settled rounded Mental damage in both DPS time bases with the same availability as owner DPS.

#### Scenario: Independent channel
- **WHEN** the target changes from 30% to 10% Mental resistance without any other changes or reductions
- **THEN** the resistance factor for both direct Mental damage and standard Nova changes from 0.7 to 0.9 and Psyche damage is unchanged

#### Scenario: Mental contributions
- **WHEN** an actor delivers 30 direct Mental damage, 20 Mental reaction damage and 50 other damage over two relative seconds
- **THEN** the actor contributes 25 Mental DPS within 50 total relative DPS
