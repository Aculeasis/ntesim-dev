# Tiny Big Adventure

- Native identity: `set:Suit10`.

## 2-piece set bonus

> Epic (2): HP +10%.

- **Modifier Pack Binding**: `DT_EquipmentModifyData` -> `Mag_2`.
- **Stat Contributions**: `HPMaxUp=10.0%`.

## 4-piece set bonus

> Legendary (4): Increases wearer's Max HP by 4% when taking damage, up to 10 stacks. Each stack lasts 10s. Casting Ultimate instantly grants 10 stacks.

- **Blueprint / Buff Class**: `BlueprintGeneratedClass'Buff_Equipment_HPsuit_4_C'`.
- **Curve Parameters from `CT_Equipmentbuff`**:
  - `Hpsuit_4_CD`: values = `[10.0]`
  - `Hpsuit_4_HpMaxUp`: values = `[0.04]`

## Combat procs and team interactions

Each stack has an independent ten-second lifetime. Positive HP loss at the cap renews the first stack due to expire. An Ultimate grants ten fresh stacks, renewing any earlier deadlines.
