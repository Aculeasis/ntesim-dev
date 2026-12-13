## ADDED Requirements

### Requirement: Editable and portable Studio script names
Studio SHALL support inline naming, optional portable names in standalone `#@name="..."` comments before the first command and automatic naming from the inspected party. It SHALL handle names as bounded single-line plain text, keep local names unique and preserve temporary draft isolation. Name-only edits SHALL leave the current run usable without changing its retained source.

#### Scenario: Rename directly
- **WHEN** the user activates the Simulator title or pencil
- **THEN** Enter or the check button saves the edit and Escape or the cancel button discards it
- **AND** saving updates an existing name comment in place or keeps an untagged name local, with the same behavior in My scripts

#### Scenario: Open a new script
- **WHEN** a user replaces the entire text by pasting a script, imports one or opens a shared script
- **THEN** its valid name comment supplies the title, otherwise the inspected party supplies the automatic title with Untitled as fallback
- **AND** ordinary rotation edits preserve manual names and automatic titles follow changes to the party

#### Scenario: Handle untrusted text
- **WHEN** a script or rename supplies markup, directional controls, line separators or quotes
- **THEN** the displayed name cannot create markup or inject another script line when written back

#### Scenario: Preserve the simulation
- **WHEN** only the name comment changes after a run
- **THEN** Studio keeps the results current and still indicates a changed draft for executable edits
