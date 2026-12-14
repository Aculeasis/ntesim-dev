# Kingdom's Guard

`set:Suit7`

## Set bonuses

> Epic (2): DEF +15%.

> Legendary (4): Increases wearer's shields by 20%.

## Simulator behavior

Both thresholds contribute static build modifiers.

## Client evidence

### Two pieces

- Modifier pack `DT_EquipmentModifyData` → `Shield_2`.
- Static contribution `DefUp=15.0%`.

### Four pieces

- Buff class `None`.
- **Static Modify Pack**: `Shield_4`:
  - `ShieldEfficiency`: `0.2`

[Rust implementation](../../../../crates/data/src/set_modifiers.rs)
