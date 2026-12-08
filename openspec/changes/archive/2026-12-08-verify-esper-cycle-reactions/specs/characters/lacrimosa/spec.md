## MODIFIED Requirements

### Requirement: Tomato Banquet

At breakthrough two, a qualifying Discord on a dummy that is already Broken when the overlap is detected SHALL produce one additional 400%-ATK Chaos packet from the living Lacrimosa owner. An overlap that first causes the target to enter Broken SHALL yield no Tomato Banquet packet.

#### Scenario: Broken target without Discord

- **GIVEN** a Broken dummy has Nightmare
- **WHEN** a Nightmare tick settles without Discord
- **THEN** that tick adds no Tomato Banquet packet

#### Scenario: Discord on a target that is already Broken

- **GIVEN** a living Lacrimosa with breakthrough two and a dummy carrying one part of the overlap
- **WHEN** a qualifying Scorch or Nova application completes Discord before the dummy recovers from Broken
- **THEN** Lacrimosa produces one 400%-ATK Tomato Banquet packet on that dummy

#### Scenario: Discord causes the Break

- **GIVEN** the same dummy has a positive gauge before the new application
- **WHEN** the overlap depletes the remaining gauge and puts the dummy into Broken
- **THEN** Break settles without a Tomato Banquet packet
