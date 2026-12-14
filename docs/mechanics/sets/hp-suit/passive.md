# Tiny Big Adventure (HP Suit)

`set:Suit10`

## Set bonuses

> Epic (2): HP +10%.

> Legendary (4): Increases wearer's Max HP by 4% when taking damage, up to 10 stacks. Each stack lasts 10s. Casting Ultimate instantly grants 10 stacks.

## Simulator behavior

The wearer gains one 4% Max HP stack after taking damage that removes HP. Each stack has an independent ten-second lifetime. Positive HP loss at the cap renews the first stack due to expire. An Ultimate grants ten fresh stacks, renewing any earlier deadlines.

## Client evidence

### Two pieces

- Modifier pack `DT_EquipmentModifyData` → `Mag_2`.
- Static contribution `HPMaxUp=10.0%`.

### Four pieces

- Buff class `BlueprintGeneratedClass'Buff_Equipment_HPsuit_4_C'`.
- **Curve Parameters from `CT_Equipmentbuff`**:
  - `Hpsuit_4_CD` = `[10.0]`
  - `Hpsuit_4_HpMaxUp` = `[0.04]`

[Rust implementation](../../../../crates/content/src/sets/hp_suit)
