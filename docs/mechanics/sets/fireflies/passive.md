# Fireflies and the Forest

`set:Suit2`

## Set bonuses

> Epic (2): Anima DMG +10%.

> Legendary (4): Increases wearer's CRIT DMG by 8% when a nearby enemy takes Anima DMG from the Team, up to 7 stacks. Each stack lasts 10s. Effect remains active when the character is off-field.

## Simulator behavior

Each team Anima hit that removes target HP gives every living wearer 8% CRIT DMG, including off-field wearers. Both native and research-declared actions qualify.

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

The child `Buff_Equipment_Nature2_4_1` serializes source aggregation and `RemoveSingleStackAndRefreshDuration`.

[Rust implementation](../../../../crates/content/src/sets/fireflies)
