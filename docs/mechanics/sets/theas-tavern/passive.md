# Thea's Tavern (Thea's Night Tavern)

`set:Suit9`

## Set bonuses

> Epic (2): HP +10%.

> Legendary (4): Increases wearer's Healing Bonus by 20%.

## Simulator behavior

Both thresholds contribute static build modifiers.

## Client evidence

### Two pieces

- Modifier pack `DT_EquipmentModifyData` → `Heal_2`.
- Static contribution `HPMaxUp=10.0%`.

### Four pieces

- Buff class `None`.
- **Static Modify Pack**: `Heal_4`:
  - `HealUp`: `0.2`

[Rust implementation](../../../../crates/data/src/set_modifiers.rs)
