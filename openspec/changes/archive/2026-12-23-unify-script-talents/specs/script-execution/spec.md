## MODIFIED Requirements

### Requirement: Explicit purchased Support Skill level

Each [character declaration](../../../../../../docs/NTE_DSL.md) SHALL contain exactly one `talent` field. It SHALL specify one shared expression or four expressions in Normal, Skill, Ultimate, Support Skill order. Each purchase SHALL resolve to an integer legal for that ability and character progression.

#### Scenario: Author a distinct QTE level
- **GIVEN** a character declaration has legal `talent=8,8,8,6`
- **WHEN** the script is compiled and executed or exported
- **THEN** the native scenario retains purchased QTE level 6 separately from the other three purchased levels
- **AND** the effective QTE uses that level and the applicable owner progression bonuses

#### Scenario: Share a level
- **WHEN** a character declares `talent=6`
- **THEN** all purchases and progression checks match `talent=6,6,6,6`

#### Scenario: Omit the QTE level
- **WHEN** a declaration omits `talent` or provides only the first three levels
- **THEN** compilation fails with a source diagnostic

#### Scenario: Duplicate or illegal QTE level
- **WHEN** a declaration repeats `talent`, supplies an extra level or contains an illegal purchase
- **THEN** compilation fails with a source diagnostic
