## MODIFIED Requirements

### Requirement: Target and contribution identity

Studio SHALL show target level, HP, DEF and six element resistances alongside a distinct Mental resistance with explicit overrides falling back to base resistance. Keep owner colors and legends consistent with selected characters and distinguish their elements from individual hit elements.

#### Scenario: Element overrides
- **WHEN** a dummy has base resistance 20% and Anima resistance 30%
- **THEN** show Anima at 30% and the other five elements and Mental at 20%

#### Scenario: Detailed source view
- **WHEN** a run starts or is imported
- **THEN** default Source DPS and Source Damage Instances to `full`, distinguishing effects, combos, stances, weapon procs, summon owners and periodic sources
- **AND** name reactions separately and humanize unknown identifiers without duplicate bare ability titles

#### Scenario: Compact view
- **WHEN** the user selects `comp` by keyboard or pointer
- **THEN** sum delivered means by owner and ability, label shared reaction rows Reactions and rank filtered rows by descending mean without effect intervals
- **AND** retain the mode across filters, basis changes and chunks, keeping Damage Instances available independently of DPS
- **AND** fold 20 or more displayed rows to the leading 15 with a reversible expansion control

### Requirement: Selectable damage distributions

Results SHALL combine character and character-element DPS distributions in one card, initially showing characters. The selector SHALL preserve owner colors and group non-Mental damage by character element and combine positive Mental DPS across all owners, following the [native summaries](../../../../../specs/combat-execution/reference.md#reports-failures-and-horizon).

#### Scenario: Select character elements
- **WHEN** the user selects character elements by keyboard or pointer
- **THEN** the same card groups the remaining actor DPS by character element after allocating Mental DPS once
- **AND** the selection survives shared time-basis changes and delivered chunks without rerunning simulation

#### Scenario: Mixed damage
- **WHEN** a Psyche actor contributes 80 DPS including 30 Mental DPS and a Chaos actor contributes 20 DPS entirely from Nova
- **THEN** Element shows 50% Psyche and 50% Mental while Character retains 80% and 20%
- **AND** a run without Mental damage has no Mental slice
