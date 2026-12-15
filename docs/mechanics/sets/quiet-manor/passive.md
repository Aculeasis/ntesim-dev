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

`Buff_Equipment_Psychically_4` grants its child on `BUFF_EVENT_SKILL_AFTER_HIT` via `Con_Equipment_Psychically_4`, which calls `IsUsingMelee`. The melee check leaves HP loss and hit counting unresolved. The model follows the English “per Basic Attack” wording.

`Equipment_011` child `Buff_Equipment_Psychically_4_1` adds `DamageUpPsychicallyBase` and caps at three per source. `SingleTimeGEComponent` and `RemoveSingleStackAndRefreshDuration` leave expiry order uncertain. Both languages of `ST_Equipment.Psychically_4` specify independent lifetimes. With grants at 0, 1 and 2 s, total Mental DMG including the two-piece bonus falls from 46% to 34% at 6 s.

[Rust implementation](../../../../crates/content/src/sets/quiet_manor)
