## ADDED Requirements

### Requirement: Script formatting

Studio SHALL use the same layout for Short link restoration and on-demand editor formatting. Preserve token order and spelling. Repeating the operation SHALL leave the formatted script unchanged.

#### Scenario: Read a rotation
- **WHEN** a rotation contains a short readiness check inside a longer loop
- **THEN** keep the check and its action on one line and indent it inside the loop

#### Scenario: Format a draft
- **WHEN** a user formats a draft
- **THEN** preserve comments and the title, keep the draft editable and allow undo
- **AND** leave the source untouched if formatting cannot preserve its tokens
