## ADDED Requirements

### Requirement: Permanent party stat additions

Setup SHALL accept `party add stats` with the same keys, nonnegative exact expressions and per-row key uniqueness as [personal additions](../../../../../../docs/NTE_DSL.md#additional-stats). Repeated party rows SHALL sum and apply once to every final party member throughout combat, independently of declaration order, field status, personal additions and Puka.

#### Scenario: Shared critical rate and training
- **WHEN** setup selects `puka=1` and declares `party add stats cr%=0.04` before either of two characters
- **THEN** each member gains four percentage points of critical rate from the party row plus the selected training bonuses
- **AND** a personal critical-rate addition stacks with both

#### Scenario: Exact repeated additions after characters
- **WHEN** setup declares party HP additions of `100.1` and `49.9` after the characters
- **THEN** every member gains exactly 150 maximum HP before initial HP fractions are resolved

#### Scenario: Invalid shared declarations
- **WHEN** party stats contain an unknown key, negative or nonnumeric value, duplicate key or unavailable constant
- **THEN** compilation rejects the source with a diagnostic at the invalid input
- **AND** a party declaration after rotation begins is rejected as configuration

### Requirement: Independent party penetration additions

Party and personal resistance penetration SHALL each resolve channel overrides against their own common value before the two contributions add. An explicit zero channel override SHALL suppress only that layer's common penetration.

#### Scenario: Personal zero does not erase the party bonus
- **WHEN** party additions have `resist_pen%=0.10` and personal additions have `resist_pen%=0.20 mental_pen%=0`
- **THEN** Mental penetration is 0.10 and an unoverridden channel has 0.30

#### Scenario: Party channel zero does not erase the personal bonus
- **WHEN** party additions have `resist_pen%=0.10 mental_pen%=0` and personal additions have `resist_pen%=0.20`
- **THEN** Mental penetration is 0.20 and an unoverridden channel has 0.30

### Requirement: Concrete export retains party additions

Concrete rotation export SHALL retain party stat declarations with evaluated exact values. Its verified rerun SHALL apply each shared contribution once.

#### Scenario: Flatten shared expressions
- **WHEN** a script containing party stats expressed through setup constants is flattened
- **THEN** the standalone script retains exact party additions without the constants
- **AND** its rerun matches the original execution
