# Spec Delta

## MODIFIED Requirements

### Requirement: Verified Replay

Replay SHALL show both elapsed times and endpoints with an initially absolute axis. Playback and time seeking SHALL follow the selected clock. Changing the axis SHALL preserve absolute cursor, speed, causal prefixes and event stepping. Verify regenerated samples against their delivered summaries before display.

#### Scenario: Two events share a relative timestamp
- **WHEN** a native pause separates the events
- **THEN** shade the sample's actual pause on the absolute axis and keep each event independently selectable
- **AND** use recorded clock domains for timer remainders and committed state frames without exposing intermediate callbacks

#### Scenario: Timeline selection
- **WHEN** the user activates an aggregate timeline bucket
- **THEN** open Replay for the loaded seed at the largest rounded hit, taking the earliest tie. Include the left edge of each bucket and the right edge only at the final endpoint
- **AND** for an empty bucket explain the absence and seek to its start or the trial endpoint

#### Scenario: Relative playback reaches a pause
- **WHEN** playback or a time seek reaches a cinematic or active Time Stop in Relative
- **THEN** jump to the end of the combined pause, retain all recorded effects and apply any remaining playback time at the selected speed
- **AND** reach the final state if the pause spans the rest of the sample, even at zero relative duration

#### Scenario: Inspect a skipped hit
- **WHEN** a player steps to a hit inside a pause and switches to Absolute
- **THEN** keep that exact event selected and play the rest of the pause at the selected speed
