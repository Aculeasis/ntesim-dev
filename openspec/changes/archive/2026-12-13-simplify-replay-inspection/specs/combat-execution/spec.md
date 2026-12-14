## ADDED Requirements

### Requirement: Actor inspection observations

Detailed combat timelines SHALL record general actor stats and additional live owner counters as exact per-slot observations. General stats SHALL exclude packet-specific and target-specific modifiers.

#### Scenario: Inspect a counter without a standalone pool
- **WHEN** a detailed run records Jiuyuan gaining Rose Pact Bullets
- **THEN** the initial inspection includes her starting stock and the changed slot reports the balance visible to script queries at the committed boundary
- **AND** unchanged slots retain their previous inspection without repeated entries
