# Fireflies and the Forest

`set:Suit2`

## Set bonuses

> Epic (2): Anima DMG +10%.

> Legendary (4): Increases wearer's CRIT DMG by 8% when a nearby enemy takes Anima DMG from the Team, up to 7 stacks. Each stack lasts 10s. Effect remains active when the character is off-field.

## Simulator behavior

After a living team member deals Anima damage that removes target HP, every living wearer gains 8% CRIT DMG, including off-field wearers. The triggering hit uses the previous stack count. Both native and research-declared actions qualify.

Each stack lasts 10 seconds. At seven stacks a new grant renews the earliest expiry.

## Open questions

A runtime trace could establish how the client reapplies the effect at the cap.

## Client evidence

### Two pieces

- Modifier pack [typed static modifiers](../../../../crates/data/src/set_modifiers.rs) → `Nature_2` (original `DT_EquipmentModifyData` evidence is cache-only).
- Static contribution `DamageUpNatureBase=10.0%`.

### Four pieces

- Buff class `BlueprintGeneratedClass'Buff_Equipment_Nature2_4_C'`.
- **Consumed [typed parameters](../../../../crates/data/src/set_parameters.rs)** (original `CT_Equipmentbuff` evidence is cache-only):
  - `Nature2_4_CD` = `[10.0]`
  - `Nature2_4_CritDamage` = `[0.08]`
  - `Nature2_4_Stack` = `[7.0]`

The attack callback checks for Anima damage and grants the wearer a stack, consistent with the English and Chinese descriptions. Whether zero damage triggers the callback remains unresolved.

The child adds `CritDamageBase`, aggregates by source and caps at seven. It serializes both `RemoveSingleStackAndRefreshDuration` and `SingleTimeGEComponent_0`. Their interaction is uncertain. The model follows the tooltip's per-stack duration. For hits at 0 through 7 seconds spaced one second apart, the eighth grant moves the first deadline from 10 to 17 seconds. At 10 seconds all seven stacks still contribute 56% CRIT DMG.

[Rust implementation](../../../../crates/content/src/sets/fireflies)
