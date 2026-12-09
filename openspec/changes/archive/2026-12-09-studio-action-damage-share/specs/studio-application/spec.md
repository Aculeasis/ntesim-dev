## ADDED Requirements

### Requirement: Character action breakdown

The Actions card SHALL offer Counts and Damage share in a selector. Counts SHALL be the default and show the mean number of admitted actions per character, with each admitted QTE counted once. Both views SHALL order present categories as Attack, Skill, Ult, QTE, Arc, Special (G), Dash, Jump and Other.

#### Scenario: An admitted support skill lands multiple hits
- **GIVEN** a switch admits a QTE with multiple damage packets or targets
- **WHEN** the user inspects Counts
- **THEN** the QTE counts once for its owner and appears after Ult and before Arc when those categories are present

#### Scenario: Inspect a character's damage contribution by action
- **GIVEN** completed trials contain damage from more than one action category
- **WHEN** the user selects Damage share
- **THEN** each character who dealt damage has a full-width bar divided by the ratio of each category's mean damage to that character's total mean damage
- **AND** inspecting a segment shows the percentage first and mean damage second
- **AND** rows show no right-hand totals and characters with zero damage have an empty bar
- **AND** switching views uses the recorded result without executing another trial
