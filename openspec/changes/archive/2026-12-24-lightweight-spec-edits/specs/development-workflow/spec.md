## MODIFIED Requirements

### Requirement: Selected resumable change

New capabilities or mechanics, unresolved modeling choices, changes to shared contracts across subsystems and material changes to behavior, architecture or tooling SHALL use a tracked OpenSpec change. Keep scope in the proposal, decisions in the design, observable rules in applicable deltas and verifiable tasks in `tasks.md`.

#### Scenario: Resume work
- **WHEN** an interrupted change resumes
- **THEN** use `python tools/openspec.py view` for progress and resume unfinished tasks from the saved checklist

#### Scenario: Refine a selected change
- **WHEN** the expected outcome of a scenario changes within the selected scope before archive
- **THEN** update that change's delta, affected tasks and tests together and verify the revised outcome

#### Scenario: Small implementation with an open decision
- **WHEN** a single coefficient depends on an unresolved choice of damage owner
- **THEN** track the decision and its consequences in a full change

#### Scenario: Audit finding
- **WHEN** an audit reveals a material change
- **THEN** track that finding separately and continue unrelated maintenance directly

### Requirement: Complete archive

Completed tracked changes SHALL synchronize deltas and retain completed tasks in the archive.

#### Scenario: Finish a change
- **WHEN** all tasks and applicable checks pass and the change is archived
- **THEN** accepted specs include its deltas and the archived checklist has no open tasks

## ADDED Requirements

### Requirement: Lightweight OpenSpec edits

A settled local change to an existing requirement outside the scope of a tracked change MAY use [lightweight OpenSpec](../../../../../../docs/DEVELOPMENT.md#lightweight-openspec) when no full change is required. Maintainers SHALL update the owning specification and affected scenarios in place, verify coverage against the implementation and run strict validation. This path requires no planning artifacts or archive.

#### Scenario: Count notifications by category
- **WHEN** Studio should count one warning and two characters above the CRIT cap as two categories under an agreed display rule
- **THEN** update the existing scenario and check the displayed count in Studio tests
