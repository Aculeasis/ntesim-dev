## MODIFIED Requirements

### Requirement: Selected resumable change

New capabilities, simulation mechanics changes, and material changes to behavior, public contracts, architecture, or tooling SHALL keep their scope, design, behavioral deltas and verifiable tasks in one selected OpenSpec change. Continuation SHALL resume the selected change. When direct maintenance discovers work that needs this workflow, the selected change SHALL cover that concrete work. Independent maintenance MAY proceed directly.

#### Scenario: Continue after interruption
- **GIVEN** a selected change has unfinished tracked tasks
- **WHEN** work resumes after an interruption
- **THEN** the agent reads the saved artifacts and continues those tasks

#### Scenario: Discover a material change during a direct audit
- **GIVEN** a requested audit began without a tracked change
- **WHEN** a finding requires changing a public contract or simulation mechanic
- **THEN** the resulting implementation work follows the tracked workflow for that finding
- **AND** independent cleanup can continue directly

### Requirement: Direct local fixes

Requested audits, documentation maintenance, behavior-preserving refactors and local corrections MAY proceed directly across components as findings emerge. Direct edits SHALL receive applicable verification and diff review. When the intended contract is established, corrections to accepted requirements or references SHALL update the owning documents directly.

#### Scenario: Sort an existing editor list
- **WHEN** a local Studio fix changes the display order of an existing picker
- **THEN** the fix can be delivered with a focused check and a direct spec update as needed, without opening or archiving a tracked change

#### Scenario: Audit and consolidate across components
- **WHEN** the user requests a review and cleanup whose exact findings are unknown upfront
- **THEN** the review and confirmed behavior-preserving edits can proceed without a proposal or task list
- **AND** confirmed specification and reference corrections can be made in place
