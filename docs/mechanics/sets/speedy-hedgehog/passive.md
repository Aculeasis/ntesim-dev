# Speedy Hedgehog

`set:Suit11`

## Set bonuses

> Epic (2): Charge Efficiency +12%.

> Legendary (4): Increases all allies' ATK by 15% for 20s after the wearer casts Ultimate. Effect does not stack.

## Simulator behavior

An admitted wearer Ultimate grants team actors 15% ATK for 20 seconds.
Another admissible Ultimate from a wearer refreshes the shared effect, which
has one active instance.

## Open questions

Native callback timing and clock behavior remain unverified.

## Client evidence

### Two pieces

- Modifier pack `DT_EquipmentModifyData` → `GetEfficiency_2`.
- Static contribution `ChargeGetEfficiencyBase=12.0%`.

### Four pieces

- Buff class `BlueprintGeneratedClass'Buff_Equipment_GetEfficiency2_4_C'`.
- **Curve Parameters from `CT_Equipmentbuff`**:
  - `GetEfficiency2_4_Atk` = `[0.15]`
  - `GetEfficiency2_4_CD` = `[20.0]`

[Rust implementation](../../../../crates/content/src/sets/speedy_hedgehog)
