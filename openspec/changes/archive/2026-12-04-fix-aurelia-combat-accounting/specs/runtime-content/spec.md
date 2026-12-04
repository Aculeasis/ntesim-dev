## ADDED Requirements

### Requirement: Aurelia packet settlement

Aurelia's supported native packets SHALL use their own Ultimate Energy, Esper Cycle and target Break values. Each packet SHALL grant resources at most once across its qualifying recipients, while each qualifying target settles its own Break damage.

#### Scenario: An aimed target becomes unavailable
- **GIVEN** a powered third-stage Legato projectile and another living target in range
- **WHEN** the aimed target has been defeated and the projectile damages the other target
- **THEN** the packet grants 1.872 base Ultimate Energy and 3.124 base Esper Cycle once and applies 0.369 base Break to the hit target

### Requirement: Aurelia public action timing

Public Aurelia Normal, Skill and Burst SHALL deliver at the modeled client markers. Cadenza Aria SHALL grant Cadenza before its single damage packet and Canon Chorus SHALL deliver five initial packets and one final packet at separate markers.

#### Scenario: Cadenza is about to expire during a volley
- **GIVEN** Cadenza expires between two distinct third-stage Legato projectile slots
- **WHEN** the volley delivers
- **THEN** each slot selects its ordinary or powered packet according to the Cadenza deadline at that slot

#### Scenario: An authored landing and a successful Critical Dodge
- **WHEN** Aurelia lands an authored plunge or follows a paid successful Critical Dodge with Normal
- **THEN** the plunge uses the declared height bonus and its landing marker, while one matching Normal consumes the ordinary Critical Riposte opportunity
