# Speedy Hedgehog

- Native identity: `set:Suit11`.

## 2-piece set bonus

> Epic (2): Charge Efficiency +12%.

- **Modifier Pack Binding**: `DT_EquipmentModifyData` -> `GetEfficiency_2`.
- **Stat Contributions**: `ChargeGetEfficiencyBase=12.0%`.

## 4-piece set bonus

> Legendary (4): Increases all allies' ATK by 15% for 20s after the wearer casts Ultimate. Effect does not stack.

- **Blueprint / Buff Class**: `BlueprintGeneratedClass'Buff_Equipment_GetEfficiency2_4_C'`.
- **Curve Parameters from `CT_Equipmentbuff`**:
  - `GetEfficiency2_4_Atk`: values = `[0.15]`
  - `GetEfficiency2_4_CD`: values = `[20.0]`

## Combat procs and team interactions

An admitted wearer Ultimate grants team actors 15% ATK for 20 seconds.
Another admissible Ultimate from a wearer refreshes the shared effect, which
has one active instance. Native callback timing and clock behavior remain unverified.
