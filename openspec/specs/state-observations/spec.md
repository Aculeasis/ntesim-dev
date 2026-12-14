# Causal state observations

## Purpose

Capture [synthetic state](reference.md) at a delivered event for inspection and finite cycle checks.

## Requirements

### Requirement: Causal current state

An observation SHALL capture the state at its delivered effect boundary without advancing time, consuming RNG or predicting pending effects.

#### Scenario: Observation before delayed damage
- **GIVEN** an action spent a resource and consumed a roll but its delayed hit has not landed
- **WHEN** an observation is delivered
- **THEN** it sees the spent resource and consumed RNG state while target health still excludes the delayed hit

### Requirement: Observation limits

Observations SHALL report the pending event count after delivery. They SHALL neither serialize pending tasks for restoration nor reset state.

#### Scenario: Repeated observation label
- **GIVEN** two observations share a cycle label
- **WHEN** the second observation is delivered
- **THEN** it captures continuing state without resetting resources or RNG
