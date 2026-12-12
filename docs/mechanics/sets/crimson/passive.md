# Crimson: Twin Butterflies

- Native identity: `set:Suit4`.

## 2-piece set bonus

> Epic (2): Incantation DMG +10%.

- **Modifier Pack Binding**: `DT_EquipmentModifyData` -> `Incantation_2`.
- **Stat Contributions**: `DamageUpIncantationBase=10.0%`.

## 4-piece set bonus

> Legendary (4): Increases wearer's ATK by 6% when a nearby enemy takes Incantation DMG from the Team, up to 6 stacks. Each stack lasts 10s. Effect remains active when the character is off-field.

- **Blueprint / Buff Class**: `BlueprintGeneratedClass'Buff_Equipment_Incantation_4_C'`.
- **Curve Parameters from `CT_Equipmentbuff`**:
  - `Incantation_2`: values = `[0.1]`
  - `Incantation_4_1`: values = `[0.06]`
  - `Incantation_4_2`: values = `[6.0]`
  - `Incantation_4_3`: values = `[10.0]`

## Combat procs and team interactions

Team Incantation hits that remove target HP grant a self ATK stack to each living four-piece wearer, including off-field wearers. The triggering hit has already settled when the stack applies. One grant adds 6% of the wearer's base ATK, up to six stacks. The child effect `Buff_Equipment_Incantation_4_1` declares source aggregation and cap six. The simulator gives each stack ten seconds. At the cap a qualifying hit renews the stack due to expire first. Native refresh and expiry rules remain unverified.
