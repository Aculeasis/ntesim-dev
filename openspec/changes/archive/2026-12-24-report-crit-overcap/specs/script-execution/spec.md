## ADDED Requirements

### Requirement: Relaxed critical chance

[Relaxed scripts](../../../../../../docs/NTE_DSL.md#options) with random crit SHALL accept combined static CRIT Rate above 100% and retain full bonuses for analysis. [Rolls](../../../../../../docs/mechanics/shared/research-critical-hits.md) at or above 100% remain guaranteed without draws. Strict admission and fixed mode SHALL retain their current rules and omit these statistics.

#### Scenario: Excess with buffs
- **WHEN** a relaxed character with 110% static chance gains another 15 percentage points
- **THEN** the chance used for analysis is 125% with the same critical damage as at 100%

#### Scenario: Pooled statistics
- **WHEN** a character delivers hits using character CRIT Rate at 85%, 105%, 115%, 100% and 110% across completed iterations
- **THEN** 3 of 5 hits exceed the cap with minimum, mean and maximum excess of 5, 10 and 15 percentage points
- **AND** count each target separately, exclude fixed chances and ineligible hits from hit counts and measure excess-hit damage against all reported damage of that character
