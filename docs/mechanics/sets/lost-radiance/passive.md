# Lost Radiance

`set:Suit6`

## Set bonuses

> Epic (2): Cosmos DMG +10%.

> Legendary (4): Ignores 25% of enemies' DEF for 20s after the wearer casts Ultimate. Effect does not stack.

## Simulator behavior

An admitted wearer Ultimate grants the wearer 25% DEF ignore for 20 seconds.
Another admitted Ultimate refreshes the window.

## Open questions

Native callback timing and
clock behavior remain unverified.

## Client evidence

### Two pieces

- Modifier pack `DT_EquipmentModifyData` → `Cosmos_2`.
- Static contribution `DamageUpCosmosBase=10.0%`.

### Four pieces

- Buff class `BlueprintGeneratedClass'Buff_Equipment_Cosmos2_4_C'`.
- **Curve Parameters from `CT_Equipmentbuff`**:
  - `Cosmos2_4_CD` = `[20.0]`
  - `Cosmos2_4_DefIgnore` = `[0.25]`

[Rust implementation](../../../../crates/content/src/sets/lost_radiance.rs)
