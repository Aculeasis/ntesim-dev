# Spec Delta

## ADDED Requirements

### Requirement: Contemplative Cat in standard Team List builds

Standard Team List builds that equip Contemplative Cat SHALL declare `fons=1000000` on that weapon.

#### Scenario: Select a standard team with Contemplative Cat
- **WHEN** the user loads a Team List entry that equips Contemplative Cat as part of a standard build
- **THEN** the loaded script explicitly configures `fons=1000000` on that weapon declaration

### Requirement: Fons is authored in the Studio equipment declaration

Studio SHALL keep Contemplative Cat's `fons` in the weapon declaration. Settings SHALL offer no global Fons control and SHALL preserve the authored weapon field when editing scenario options.

#### Scenario: Edit settings for a script with Contemplative Cat
- **GIVEN** a script equips `fork_mamen` with `fons=1000000`
- **WHEN** the user opens Settings and applies a valid scenario option edit
- **THEN** no Fons setting is offered and the weapon's `fons=1000000` remains intact
