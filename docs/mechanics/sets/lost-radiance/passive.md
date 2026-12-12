# Lost Radiance

- Native identity: `set:Suit6`.

## 2-piece set bonus

> Epic (2): Cosmos DMG +10%.

- **Modifier Pack Binding**: `DT_EquipmentModifyData` -> `Cosmos_2`.
- **Stat Contributions**: `DamageUpCosmosBase=10.0%`.

## 4-piece set bonus

> Legendary (4): Ignores 25% of enemies' DEF for 20s after the wearer casts Ultimate. Effect does not stack.

- **Blueprint / Buff Class**: `BlueprintGeneratedClass'Buff_Equipment_Cosmos2_4_C'`.
- **Curve Parameters from `CT_Equipmentbuff`**:
  - `Cosmos2_4_CD`: values = `[20.0]`
  - `Cosmos2_4_DefIgnore`: values = `[0.25]`

## Combat procs and team interactions

An admitted wearer Ultimate grants the wearer 25% DEF ignore for 20 seconds.
Another admitted Ultimate refreshes the window. Native callback timing and
clock behavior remain unverified.
