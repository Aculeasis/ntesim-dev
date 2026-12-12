# Fireflies

- Native identity: `set:Suit2`.

## 2-piece set bonus

> Epic (2): Anima DMG +10%.

- **Modifier Pack Binding**: [typed static modifiers](../../../../crates/data/src/set_modifiers.rs) -> `Nature_2` (original `DT_EquipmentModifyData` evidence is cache-only).
- **Stat Contributions**: `DamageUpNatureBase=10.0%`.

## 4-piece set bonus

> Legendary (4): Increases wearer's CRIT DMG by 8% when a nearby enemy takes Anima DMG from the Team, up to 7 stacks. Each stack lasts 10s. Effect remains active when the character is off-field.

- **Blueprint / Buff Class**: `BlueprintGeneratedClass'Buff_Equipment_Nature2_4_C'`.
- **Consumed [typed parameters](../../../../crates/data/src/set_parameters.rs)** (original `CT_Equipmentbuff` evidence is cache-only):
  - `Nature2_4_CD`: values = `[10.0]`
  - `Nature2_4_CritDamage`: values = `[0.08]`
  - `Nature2_4_Stack`: values = `[7.0]`

## Combat procs and team interactions

Delivered Anima hits that remove target HP feed the team listener for both native and research-declared actions. Every living wearer receives one self CRIT DMG stack per qualifying hit, including off-field wearers. The simulator models independent ten-second lifetimes and renews the earliest expiry on a qualifying hit at the cap. The child `Buff_Equipment_Nature2_4_1` serializes source aggregation and `RemoveSingleStackAndRefreshDuration`. How the game applies and refreshes this effect at the cap needs a runtime trace.
