# Paired synthetic comparisons

## Purpose

Measure [candidate minus baseline differences](reference.md) over matched synthetic seeds.

## Requirements

### Requirement: Comparable context

Before either variant executes, paired comparisons SHALL match duration, mode clock, clock rates, initial targets, shield order and RNG streams and enforce the combined event budget.

#### Scenario: Different target health
- **GIVEN** the variants declare different initial health for the same target
- **WHEN** a paired comparison is requested
- **THEN** preflight rejects the comparison without running either side

### Requirement: Complete paired differences

Differences SHALL be candidate minus baseline for matching seeds, with aggregate paired statistics withheld unless every requested pair completes.

#### Scenario: Incomplete candidate
- **GIVEN** a baseline run completes but its paired candidate fails
- **WHEN** the comparison is reported
- **THEN** that pair has no difference, partial diagnostics remain visible and paired statistics are null
