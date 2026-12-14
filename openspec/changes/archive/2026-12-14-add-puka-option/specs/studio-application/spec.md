# Spec Delta

## ADDED Requirements

### Requirement: Puka Boot Camp setting

Settings SHALL expose the optional `puka` level as Puka Boot Camp and preserve unrelated source when applying edits.

#### Scenario: Omission and zero
- **WHEN** a user opens Settings for a script without `puka`
- **THEN** the field is empty and applying unchanged settings leaves the option absent
- **WHEN** the user applies zero and reopens Settings
- **THEN** the script contains `puka=0` and the field displays zero
- **WHEN** the user clears the field and applies
- **THEN** the script omits the option
