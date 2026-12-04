## ADDED Requirements

### Requirement: Adler authored combat packets

Authored Adler actions SHALL use the native resource fields for delivered packets. An area packet SHALL grant resources at most once while applying Break independently to each eligible recipient.

#### Scenario: Normal chain and Esper Cycle

- **WHEN** Adler completes a five-step Normal chain against a surviving dummy
- **THEN** the fourth step resolves three packets, and the full chain supplies 40.939 raw Esper Cycle

#### Scenario: Area recipient caps

- **GIVEN** more living dummies than the attack can hit
- **WHEN** Adler admits Normal 1, 2 or 4, or Evil's Bane
- **THEN** the applicable contacts select the aimed living dummy first and use declaration order for remaining slots
- **AND** Normal contacts select up to twelve recipients and Evil's Bane selects up to twenty

#### Scenario: Skill activation

- **WHEN** Adler reaches the authored Evil's Bane markers
- **THEN** Skill cooldown starts at its cooldown marker, Karma is captured once before the first hit, and Blessing starts at its own marker
- **AND** the periodic carrier begins ticking one World second after the final initial contact

#### Scenario: Sunya rebound

- **GIVEN** Adler commits an authored Tranquility with exactly one living dummy
- **WHEN** the initial contacts and rebound resolve
- **THEN** five initial and five rebound packets can deal damage, and only the initial packets contribute Break

#### Scenario: Plunge from declared airtime and height

- **WHEN** Adler admits a Plunge with declared airtime and fall-height bonus
- **THEN** one area packet delivers 50169 microseconds after landing and applies the stated height bonus to its damage
- **AND** positive HP loss grants the source one Karma and 3.8 raw Esper Cycle, once across the area packet
