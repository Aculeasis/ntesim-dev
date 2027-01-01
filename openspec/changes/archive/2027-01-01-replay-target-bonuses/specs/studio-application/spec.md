## ADDED Requirements

### Requirement: Personal bonuses in Combat state

For a character with [personal target bonuses](../combat-execution/spec.md#requirement-personal-damage-bonuses-against-a-target), Studio SHALL display applicable bonuses in Active effects with their source, qualifying condition, damage channel and countdown when timed. With multiple targets the user SHALL be able to change the comparison target independently of the pinned row. Full DMG Bonus and target stats SHALL retain their existing scope.

#### Scenario: Compare two targets
- **WHEN** Skia has two marked targets and her weapon grants extra Lakshana damage against only the first
- **THEN** switching the comparison to the second retains Skia A3 and removes only the conditional weapon line
- **AND** the base weapon benefit and its own timer remain visible once

#### Scenario: Follow playback
- **WHEN** the user pins another character, examines a target, steps through events or seeks backwards
- **THEN** the selected comparison target is retained within the sample, and only the inspected character's applicable bonuses appear
- **AND** each timed line disappears at its own deadline even between frames
- **AND** target rows retain their existing effects without listing personal attack bonuses
