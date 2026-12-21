## MODIFIED Requirements

### Requirement: Progressing action exceptions

The current cinematic's action, Hotori's active Katana, reserved-stop drain and replay direct actions SHALL progress through their supported pause. A finite Skill continuing after an early switch SHALL advance through cinematics and active Time Stop, including direct requests and action deadlines. Exceptions SHALL respect generation, ownership and other applicable pauses. Unrelated recovery, delayed deliveries and ordinary world timers SHALL pause.

#### Scenario: Cinematic can finish while world timers stand still
- **WHEN** a legal ordinary Ultimate executes its cinematic
- **THEN** its finite direct packets and release event can settle while ordinary cooldowns, statuses and unrelated delayed packets retain their remaining time

#### Scenario: Replay creates a persistent producer
- **WHEN** a Hotori replay dispatches its direct packets and deploys a persistent field
- **THEN** direct packets follow the permitted replay timeline, while field lifetime and periodic production follow the separate object policy
- **AND** actual ally identity, caps, costs and replay deduplication remain preserved

#### Scenario: An outgoing Skill overlaps an ally cinematic
- **WHEN** a continuing Skill has direct hits due during the incoming character's ordinary cinematic
- **THEN** the hits settle once on the original cast timeline while world cooldowns remain paused

#### Scenario: An outgoing Skill overlaps active Time Stop
- **WHEN** a continuing Skill has direct hits due during active Time Stop
- **THEN** its cast advances without advancing ordinary world cooldowns

#### Scenario: Hotori replays Nanally's Skill after an early switch
- **GIVEN** Hotori has recorded [Nanally's Skill](../../../../../../docs/mechanics/characters/nanally/action-damage.md#skill-and-underboss) and Nanally starts another Skill before switching out
- **WHEN** the second Skill finishes during Hotori's cinematic and the recording plays during Time Stop
- **THEN** each cast delivers its own hits and the recording preserves the real owner's cooldown
- **AND** neither cast grants off-field Authority or counts as a manual removal input
