# Lacrimosa

## Purpose

Lacrimosa's source inputs and their combat effects. Packet data, selected timing and unresolved actions are described in the [mechanics reference](../../../../docs/mechanics/characters/lacrimosa/action-damage.md).

## Requirements

### Requirement: Stance and connected packets

Lacrimosa SHALL start ranged, retain her stance while off field and use stance-specific Normal and Burst packet sequences. Normal, Skill, Burst and Support SHALL use their own effective talents. Qualifying packets SHALL use their native energy, Esper Cycle and Break values.

#### Scenario: Flavor Variation and melee Burst

- **GIVEN** Lacrimosa is ranged with 120 Ultimate energy
- **WHEN** she switches to melee and uses Burst
- **THEN** the stance action deals its ranged-to-melee packet and changes the active stance
- **AND** Burst spends 120 energy and delivers the two opening, five flurry and three finishing melee packets

### Requirement: Sleep In

One ordinary Morning Tomato cooldown SHALL govern admission. Its fifth-stage follow-up window SHALL admit the next Normal at stage five in either stance. At breakthrough four, five admitted Normal sections during that cooldown SHALL earn one extra use. Field exit SHALL clear the partial section count. Spending the extra use SHALL preserve the ordinary cooldown.

#### Scenario: Extra cast during an ordinary cooldown

- **GIVEN** breakthrough-four Lacrimosa has used Morning Tomato and admitted five Normal sections while its cooldown is active
- **WHEN** she uses the extra Morning Tomato
- **THEN** the use is consumed and the ordinary deadline persists
- **AND** further sections grant no additional use in that window

### Requirement: Nightmare on contact

Source inputs SHALL apply Nightmare to living recipients of eligible packets. Each source and target SHALL have its own ten-stack cap, one-second tick grid and three-second expiry interval. A1 SHALL select the enhanced per-stack Normal coefficient; A4 SHALL extend the expiry interval to six seconds. Nightmare SHALL retain source attribution off field.

#### Scenario: Multi-hit application

- **GIVEN** a living dummy has no Nightmare
- **WHEN** all three ranged second-stage projectiles connect with it
- **THEN** the dummy gains three stacks on a shared grid and deadline
- **AND** a different dummy receives stacks only from its own contacts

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

### Requirement: Support and resonance

A2 SHALL grant Lacrimosa 15% damage for 15 World seconds on a Support entry. The selected A6 source rule SHALL permit one free qualifying Support entry within five World seconds of Skill and SHALL start a five-World-second cooldown upon consumption. The third owned awakening SHALL add one Normal, Skill and Burst level. The sixth SHALL add 20% DEF ignore, subject to the shared cap.

#### Scenario: Qualifying A6 return during readiness

- **GIVEN** Lacrimosa has selected A6 and an eligible outgoing ally takes the field after her Skill
- **WHEN** she returns before the readiness deadline and the A6 cooldown is ready
- **THEN** the qualifying Support and reaction are admitted without spending the outgoing ally's Cycle
- **AND** the A6 window is consumed

### Requirement: Devilish Gift

The source DSL SHALL allow selecting one of five modeled Devilish Gift techniques through character parameters or a precombat assignment. The selection SHALL remain fixed during the rotation. The ordinary Skill SHALL use the selected technique on the shared Skill cooldown and keep its existing owner after a swap. An earned Sleep In use SHALL execute Morning Tomato. Headless Rider's second strike SHALL require a Normal input within its modeled spin window.

#### Scenario: Swap during Tomato Devil

- **GIVEN** Lacrimosa has selected Tomato Devil
- **WHEN** she activates Skill, then swaps at its early swap window
- **THEN** the incoming ally may act while the remaining missiles are pending
- **AND** Lacrimosa owns the missile damage, energy and Esper Cycle while the dummy receives their Break

#### Scenario: Choose the technique before combat

- **GIVEN** Lacrimosa has a technique in her character parameters
- **WHEN** the script overrides it before the rotation
- **THEN** the rotation uses the assigned technique
- **AND** a later assignment is rejected
