## ADDED Requirements

### Requirement: Studio language reference

Studio SHALL provide the complete bundled DSL reference offline, with section navigation, full-text search and copyable code. Help navigation SHALL preserve the current scenario URL and editor contents.

#### Scenario: Look up a field in a shared script
- **GIVEN** Studio is displaying a shared draft
- **WHEN** the reader searches for a field or follows a reference to another section
- **THEN** the relevant text is visible inside help and the shared draft and URL remain unchanged

#### Scenario: Copy a code sample
- **WHEN** the reader copies a code block
- **THEN** Studio copies the source without presentation markup or provides a manual copy fallback

#### Scenario: Open a team example
- **WHEN** the reader follows a team link in the reference
- **THEN** the matching Team list entry opens as a temporary draft in a separate Studio tab on the same deployment
- **AND** the original tab keeps its open reference and draft
