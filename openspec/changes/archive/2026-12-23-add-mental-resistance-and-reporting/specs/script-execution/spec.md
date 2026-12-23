## ADDED Requirements

### Requirement: Independent Mental resistance on targets

A [target](../../../../../../docs/NTE_DSL.md#targets) SHALL accept an optional exact nonnegative `mental%` resistance ratio. Omission SHALL inherit `resist%` independently of Psyche. The same key on a build retains its outgoing bonus meaning.

#### Scenario: Explicit zero
- **WHEN** a target declares `resist%=0.3 psyche%=0.1 mental%=0`
- **THEN** the target has zero Mental resistance, 10% Psyche resistance and 30% common resistance
