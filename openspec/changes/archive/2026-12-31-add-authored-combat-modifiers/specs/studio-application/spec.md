## ADDED Requirements

### Requirement: Separate authored modifier editor

The build editor SHALL expose a Modifiers tab beside Stats and select Stats by default when opened. Modifiers SHALL contain separate damage-bonus and resistance-penetration groups outside Added stats. Switching views SHALL preserve the full draft. Apply SHALL commit both groups through source-preserving DSL edits; Cancel SHALL discard them. Blank SHALL omit a key and explicit zero SHALL retain it.

#### Scenario: Open and switch modifier editing
- **WHEN** a player opens a build for editing
- **THEN** Stats is the selected view and new modifier inputs do not appear in Added stats
- **AND** selecting Modifiers exposes Attack, Skill, Burst and Summon damage bonuses plus common, elemental and Mental penetration inputs

#### Scenario: Apply edits from either view
- **GIVEN** a draft contains an HP addition and explicit zero Mental penetration
- **WHEN** the player switches views and applies
- **THEN** both edits appear in the script and unrelated comments, declarations and rotation remain intact
- **AND** reopening selects Stats and preserves the saved override

#### Scenario: Cancel a cross-view draft
- **WHEN** a player changes a modifier and a stat, switches views and cancels
- **THEN** neither change reaches the script
