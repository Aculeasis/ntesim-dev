# Kingdom's Guard

`set:Suit7`

## Set bonuses

> Epic (2): DEF +15%.

> Legendary (4): Increases wearer's shields by 20%.

## Simulator behavior

Both thresholds contribute static build modifiers. The simulator reads the wearer's shield bonus when the wearer grants a shield, including one given to an ally. A recipient's own set adds nothing to a shield from another source. With no other bonuses, a grant of 1,000 becomes 1,200 and keeps that capacity across a swap.

## Client evidence

### Two pieces

- Modifier pack `DT_EquipmentModifyData` → `Shield_2`.
- Static contribution `DefUp=15.0%`.

### Four pieces

- Buff class `None`.
- **Static Modify Pack**: `Shield_4`:
  - `ShieldEfficiency`: `0.2`

`DT_EquipmentModifyData` gives both packs an empty condition list and additive modifiers. The text and pack identify the wearer as the stat owner. Applying the bonus on the granting side is a simulator assumption about the native consumer.

[Rust implementation](../../../../crates/data/src/set_modifiers.rs)
