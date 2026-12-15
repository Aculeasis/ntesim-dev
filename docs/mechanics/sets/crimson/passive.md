# Twin Butterflies (Crimson)

`set:Suit4`

## Set bonuses

> Epic (2): Incantation DMG +10%.

> Legendary (4): Increases wearer's ATK by 6% when a nearby enemy takes Incantation DMG from the Team, up to 6 stacks. Each stack lasts 10s. Effect remains active when the character is off-field.

## Simulator behavior

After a living team member deals Incantation damage that removes target HP, every living wearer gains one stack, including off-field wearers. The triggering hit uses the previous stack count.

Each stack adds 6% of the wearer's base ATK for 10 seconds. Stacks expire independently. At six stacks the next grant renews the earliest expiry.

## Open questions

Native refresh and expiry rules remain unverified. A hit whose damage element differs from the attacker’s element would help resolve the trigger discrepancy below.

## Client evidence

### Two pieces

- Modifier pack `DT_EquipmentModifyData` → `Incantation_2`.
- Static contribution `DamageUpIncantationBase=10.0%`.

### Four pieces

- Buff class `BlueprintGeneratedClass'Buff_Equipment_Incantation_4_C'`.
- **Curve Parameters from `CT_Equipmentbuff`**:
  - `Incantation_2` = `[0.1]`
  - `Incantation_4_1` = `[0.06]`
  - `Incantation_4_2` = `[6.0]`
  - `Incantation_4_3` = `[10.0]`

The attack callback checks the attacker's character element for Incantation and grants the wearer up to six ATK stacks per source.

Both English and Chinese `ST_Equipment.Incantation_4` specify the damage element. The simulator follows that wording for mixed-element packets because the native attack listener’s filtering and the getter’s behavior during such hits remain unknown.

[Rust implementation](../../../../crates/content/src/sets/crimson)
