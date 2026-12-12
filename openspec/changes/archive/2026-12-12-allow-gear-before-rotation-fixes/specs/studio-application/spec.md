## MODIFIED Requirements

### Requirement: Interactive builds and diagnostic context

Simulator SHALL allow level, awakening nodes, purchased skills, QTE, weapon, refinement and cartridge edits from cards, expose portrait details and link contextual help to the bundled reference.

#### Scenario: Review and change a build
- **WHEN** the user applies a valid build change
- **THEN** the editor and card reflect the same source while executed results retain their original identity

#### Scenario: Fix an invalid script
- **WHEN** a source diagnostic blocks Run
- **THEN** Studio marks the source location, provides nearby feedback and navigation from the run controls, and labels any retained last valid cards as outdated and read-only

#### Scenario: Choose compatible equipment and investments
- **WHEN** a player opens the build editor
- **THEN** levels and caps stop at 80, level arrows move by ten, purchased abilities stop at 10 and refinement stops at 5
- **AND** set choices offer two or four pieces, both equipment menus show icons and only compatible weapons appear under their S, A or B ranks

#### Scenario: Apply a build before fixing the rotation
- **WHEN** a valid weapon change leaves an unsupported arc command in the script
- **THEN** Studio updates the editable cards and build declaration, preserves the authored rotation and reports the error
- **AND** Run stays disabled until the script is valid
