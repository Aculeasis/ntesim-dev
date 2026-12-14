# Quiet Manor

`set:Suit12`

## Set bonuses

> Epic (2): Mental DMG +10%.

> Legendary (4): Grants wearer a 12% Mental DMG Bonus per Basic Attack, up to 3 stacks. Each stack lasts 6s.

## Simulator behavior

The first standard hit of an admitted Normal Attack that removes target HP grants the wearer one stack after damage. A multi-hit attack grants at most one stack.

Each stack adds 12% Mental DMG for six seconds. Stacks expire independently. At three stacks a new grant renews the earliest expiry.

## Open questions

Native reapplication and expiry still need a runtime trace.

## Client evidence

### Two pieces

- Modifier pack `DT_EquipmentModifyData` → `Psychically_2`.
- Static contribution `DamageUpPsychicallyBase=10.0%`.

### Four pieces

- Buff class `BlueprintGeneratedClass'Buff_Equipment_Psychically_4_C'`.
- **Curve Parameters from `CT_Equipmentbuff`**:
  - `Psychically_4` = `[0.12]`
  - `Psychically_4_CD` = `[6.0]`
  - `Psychically_4_stack` = `[3.0]`

`Buff_Equipment_Psychically_4` grants its child through `BUFF_EVENT_SKILL_AFTER_HIT` with `Con_Equipment_Psychically_4`, which calls `IsUsingMelee`. The child serializes source aggregation and `RemoveSingleStackAndRefreshDuration`.

[Rust implementation](../../../../crates/content/src/sets/quiet_manor)
