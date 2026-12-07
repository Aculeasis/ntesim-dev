# Spec Delta

## ADDED Requirements

### Requirement: Contemplative Cat weapon declaration input

Script configuration SHALL accept `fons=<expression>` only on an `add weapon` declaration for `fork_mamen`. The expression SHALL resolve at configuration time to an exact integer from 0 through 9,007,199,254,740,991 Fons. Omission SHALL be distinct from explicit zero. Duplicate or invalid fields SHALL produce a located diagnostic.

#### Scenario: An exact expression configures the equipped weapon
- **WHEN** a compatible wearer declares `add weapon=fork_mamen refine=1 fons=10*100000`
- **THEN** the compiled actor's weapon has exactly 1,000,000 Fons

#### Scenario: Invalid weapon input
- **WHEN** a declaration repeats `fons`, supplies a negative, fractional or out-of-range value, or supplies `fons` on another weapon
- **THEN** configuration fails with a diagnostic at the invalid declaration

### Requirement: Weapon Fons has no scenario option or live query

Scenario options SHALL reject `start_fons`. Script expression evaluation SHALL reject `.team.fons` when reached.

#### Scenario: Retired scenario option
- **WHEN** a script declares `options start_fons=250000`
- **THEN** configuration reports a located unsupported option diagnostic

#### Scenario: Retired query is reached
- **WHEN** an executed expression evaluates `.team.fons`
- **THEN** it reports a located unsupported field diagnostic
