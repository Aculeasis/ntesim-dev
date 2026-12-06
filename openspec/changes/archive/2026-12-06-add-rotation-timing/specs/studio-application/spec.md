# Spec Delta

## ADDED Requirements

### Requirement: Rotation timing in Settings

Studio Settings SHALL display **Rotation timing** as **Normal** or **Full recovery**, using the current editor script and defaulting to Normal. Applying Full recovery SHALL write `rotation_timing=full_recovery`. Applying Normal SHALL leave the option absent.

#### Scenario: Settings show and apply implicit normal timing
- **GIVEN** the editor script omits `rotation_timing`
- **WHEN** the user applies Settings with **Normal** selected
- **THEN** the script continues to omit the option

#### Scenario: Settings set and clear the recovery policy
- **WHEN** the user applies **Full recovery** and reopens Settings
- **THEN** the script declares `rotation_timing=full_recovery` and the field displays **Full recovery**
- **AND** applying **Normal** removes the option while preserving unrelated source content
