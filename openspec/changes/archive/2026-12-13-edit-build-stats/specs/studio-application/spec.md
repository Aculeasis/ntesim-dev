## MODIFIED Requirements

### Requirement: Interactive builds and diagnostic context

Simulator SHALL allow level, awakening nodes, purchased skills, QTE, weapon, refinement, cartridge and additive stat edits from cards, expose portrait details and link contextual help to the bundled reference.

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

#### Scenario: Edit levels within caps
- **WHEN** a player edits a character or weapon level or lowers its cap
- **THEN** the edited level cannot exceed that cap
- **AND** loading the build preserves the supplied values and raising a cap leaves the level unchanged

#### Scenario: Edit additions after the cartridge
- **WHEN** the player opens Edit build
- **THEN** fields after the cartridge show summed authored additions, retaining zero and leaving absent values blank
- **AND** clearing a field removes that key on Apply

#### Scenario: Compare a draft
- **WHEN** a player switches from Edit build to Stats
- **THEN** Studio inspects the draft without changing the source and compares it with the original build, marking increases in green and decreases in red with directional arrows
- **AND** signed relative changes in parentheses compare multipliers for bonuses, so 100% to 110% CRIT DMG shows +5%
- **AND** a gain from zero shows no relative percentage and a drop to zero remains visible
- **AND** an invalid draft shows an error and stays editable
