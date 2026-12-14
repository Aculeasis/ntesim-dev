# Synthetic rotation timelines

## Purpose

Compile [synthetic timelines](reference.md) with bounded expansion, continuing state and traceable commands.

## Requirements

### Requirement: Explicit synthetic timeline

Compilation SHALL retain source identity and schedule each effect at its authored local clock cursor. Source order SHALL break ties at the same real time.

#### Scenario: Repeat an authored timeline
- **GIVEN** a synthetic rotation repeats an action sequence
- **WHEN** the compiled timeline runs
- **THEN** resources and deadlines continue across repetitions without hidden resets

### Requirement: Bounded translation

Synthetic rotation inputs SHALL reject malformed syntax and work beyond declared translation or execution bounds.

#### Scenario: Malformed command
- **GIVEN** a timeline contains an unknown command
- **WHEN** it is compiled
- **THEN** a diagnostic rejects the input instead of silently dropping the command
