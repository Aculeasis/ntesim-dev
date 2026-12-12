# Spec Delta

## MODIFIED Requirements

### Requirement: Character action breakdown

The Actions card SHALL offer Counts and Damage share in a selector. Counts SHALL be the default and show the mean number of admitted actions per character, with each admitted QTE counted once. Both views SHALL order present categories as Attack, Skill, Ult, QTE, Arc, Special (G), Dash, Jump and Other. Each admitted invocation SHALL retain its own category in detailed counts, compact counts and playback even when one input admits several abilities.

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

#### Scenario: Two casts share the same switch
- **GIVEN** one switch admits both a QTE and an entry attack classified as Other for the same actor
- **WHEN** either observation mode contributes the trial to Counts
- **THEN** the actor gains one QTE and one Other and playback marks only the QTE as such
- **AND** Damage share still uses the individual rounded hits including overkill

#### Scenario: An admitted action loses its pending hits
- **WHEN** a later input cancels every pending contact of an already admitted action
- **THEN** the cast still counts once and the cancelled contacts contribute no damage
