## MODIFIED Requirements

### Requirement: Sonic Boom Two-Stage Ultimate and Solo Cadenza
`Sonic Boom` Stage 1 (`GA_Akane_UltraSkill`) SHALL cost `100` Ultimate Energy, trigger a `20.0s` cooldown and `4_012_833 us` world pause (subsuming hitpause), deal `10x UltraSkill1_Damage`, and grant `20.0s` `Solo Cadenza` and `20.0s` `Starlit Anthem` (`+20% ATK`). Between `4.0s` and `20.0s` elapsed in `Solo Cadenza`, Stage 2 (`GA_Akane_UltraSkill_End`, `0` cost, `0.1s` CD) SHALL unlock manually without resetting Stage 1's cooldown or auto-casting at expiry.

#### Scenario: Stage 1 activation, world pause, and Stage 2 window
- **WHEN** Akane Rin casts `Sonic Boom` Stage 1 at `t0` with `100` Ultimate Energy
- **THEN** world timers pause for `4_012_833 us`, `Solo Cadenza` and `Starlit Anthem` (`+20% ATK`) run for `20.0s`, and Stage 2 remains locked until `4.0s` have elapsed in `Solo Cadenza`
- **AND** Ultimate Energy continues accumulating normally during `Solo Cadenza`

#### Scenario: Manual Stage 2 cast vs Solo Cadenza natural expiry
- **WHEN** Stage 2 is cast at `6.0s` elapsed in `Solo Cadenza` vs omitted until `20.0s` expires
- **THEN** manual Stage 2 deals `UltraSkill2_Damage`, refreshes `Starlit Anthem` to `20.0s`, ends `Solo Cadenza`, and preserves Stage 1's remaining `20.0s` cooldown
- **AND** world timers pause through the Stage 2 release marker at `1_547_001 us` while the attack advances on its action clock
- **AND** a jump requested at the earlier animation gate waits for the pause to release
- **AND** letting `Solo Cadenza` reach `20.0s` ends the state cleanly without auto-casting Stage 2
