# Script inspection and diagnostics

## Purpose

Inspect and edit builds through the [Rust script API](reference.md) with exact stats and editor coordinates.

## Requirements

### Requirement: Inspection without execution

Inspection SHALL return the complete ordered canonical party and exact compiled static stats and initial resources without executing the rotation. Each inspected character SHALL expose its purchased QTE level separately from the Normal, Skill and Burst levels. An authored Contemplative Cat `fons` value SHALL appear on the wearer's inspected weapon, including explicit zero. Party and compiled scenario options SHALL omit `start_fons`.

#### Scenario: Configuration with an unbounded rotation loop
- **GIVEN** a valid party configuration is followed by a syntactically valid unbounded loop
- **WHEN** the source is inspected
- **THEN** party information is returned without unrolling the loop or advancing combat state

#### Scenario: Inspect distinct character investments
- **GIVEN** two characters explicitly declare different legal QTE levels and identical Normal, Skill and Burst levels
- **WHEN** the source is inspected
- **THEN** each character reports its own purchased QTE level

#### Scenario: Inspect explicit zero on Contemplative Cat
- **GIVEN** a party equips Contemplative Cat with `fons=0`
- **WHEN** its source is inspected or compiled
- **THEN** the party exposes `fons: 0` on that actor's weapon and omits `start_fons` from party and scenario options
- **AND** if the declaration omits `fons`, the inspected weapon omits `fons`

### Requirement: Atomic invalid configuration

Inspection SHALL return a null party on syntax, binding or configuration failure rather than presenting a partial roster as valid.

#### Scenario: Invalid second party member
- **GIVEN** a script declares a valid first actor and an invalid second actor
- **WHEN** inspection validates the configuration
- **THEN** the party is null and a typed source diagnostic identifies the failure

#### Scenario: Missing QTE in a party declaration
- **GIVEN** one party member omits `talent` or ends its level list after Ultimate
- **WHEN** inspection validates the configuration
- **THEN** the party is null and the source diagnostic identifies the missing field or incomplete list at that character declaration

### Requirement: Editor source coordinates

Diagnostics SHALL expose typed codes, one-based line and column and zero-based UTF-16 offset and length.

#### Scenario: Supplementary Unicode before an error
- **GIVEN** a script has CRLF lines and supplementary Unicode before an invalid token
- **WHEN** the frontend diagnoses that token
- **THEN** its range matches the token in UTF-16 editor coordinates

### Requirement: Atomic character build editing

Studio source editing SHALL validate a requested character build change without running the rotation, preserving unrelated declarations, comments and unchanged authored stat totals with their original expressions. When a purchase changes, Studio SHALL write the shortest applicable [talent form](../../../docs/NTE_DSL.md). Invalid edits SHALL return diagnostics without a replacement script.

#### Scenario: Edit a character with optional gear
- **GIVEN** a script with multiple characters and an unbounded rotation
- **WHEN** a character's investments or equipment change
- **THEN** inspection reflects the selected character's exact new build and preserves other actors and the rotation

#### Scenario: Reject invalid investments
- **WHEN** new purchased levels violate progression or an equipment choice is invalid
- **THEN** the edit fails atomically with a diagnostic

#### Scenario: Edit summed additions
- **WHEN** a selected character's exact additive totals or set of keys changes
- **THEN** the script has one `add stats` declaration for that character containing all supplied totals including explicit zero
- **AND** clearing the last key removes that character's additions

#### Scenario: Change only Support Skill
- **GIVEN** a character with `talent=6`
- **WHEN** the player raises Support Skill to 7
- **THEN** the editor writes `talent=6,6,6,7`
- **AND** restoring Support Skill to 6 writes `talent=6`

### Requirement: Character weapon choices

The engine SHALL supply Studio with weapon ranks and eligibility for one slot from typed character and weapon definitions independently of the rotation.

#### Scenario: An actor uses a weapon action
- **WHEN** a character has an authored arc input, including a conditional input
- **THEN** the choices contain all weapons in the character's group, including those without arc support, and allow unequipping

#### Scenario: No weapon input
- **WHEN** a character has no arc input
- **THEN** the choices allow unequipping and include all weapons of the matching group with their S, A or B ranks

### Requirement: Preserve Zero gender in source edits
The [script API](reference.md) SHALL distinguish omission from either explicit Zero gender during inspection and atomic build editing.

#### Scenario: Edit another investment
- **WHEN** a player changes a talent while keeping Zero's gender unchanged
- **THEN** inspection of the rewritten source retains the original gender field or its absence

#### Scenario: Switch avatar
- **WHEN** an edit selects female for a default Zero
- **THEN** the returned source declares female and inspection reports it on the same party slot

### Requirement: Separate shared and personal stat additions

Inspection SHALL include [party additions](../script-execution/spec.md#requirement-permanent-party-stat-additions) in every member's exact static stats and initial resources without adding them to editable personal totals. Character build editing SHALL preserve party declarations and their comments and expressions without copying them into personal additions.

#### Scenario: Inspect then edit personal stats
- **GIVEN** a party row grants `cr%=0.04` and one character personally declares `cr%=0.30`
- **WHEN** inspection returns that character and the player changes a personal investment
- **THEN** editable additions retain only the personal 0.30
- **AND** the party row remains unchanged and its 0.04 is applied exactly once after the edit

#### Scenario: Remove personal additions
- **WHEN** the player clears a character's last personal stat key while party additions exist
- **THEN** only that character's stat declarations are removed
- **AND** all party members retain the shared bonuses
