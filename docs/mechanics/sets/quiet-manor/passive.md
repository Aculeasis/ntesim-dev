# Quiet Manor

- Native identity: `set:Suit12`.

## 2-piece set bonus

> Epic (2): Mental DMG +10%.

- **Modifier Pack Binding**: `DT_EquipmentModifyData` -> `Psychically_2`.
- **Stat Contributions**: `DamageUpPsychicallyBase=10.0%`.

## 4-piece set bonus

> Legendary (4): Grants wearer a 12% Mental DMG Bonus per Basic Attack, up to 3 stacks. Each stack lasts 6s.

- **Blueprint / Buff Class**: `BlueprintGeneratedClass'Buff_Equipment_Psychically_4_C'`.
- **Curve Parameters from `CT_Equipmentbuff`**:
  - `Psychically_4`: values = `[0.12]`
  - `Psychically_4_CD`: values = `[6.0]`
  - `Psychically_4_stack`: values = `[3.0]`

## Combat procs and team interactions

`Buff_Equipment_Psychically_4` grants its child through `BUFF_EVENT_SKILL_AFTER_HIT` with `Con_Equipment_Psychically_4`, which calls `IsUsingMelee`. The simulator grants one stack after the first HP-removing hit of an admitted Normal Attack. A multi-hit attack can feed the stack once. The child serializes source aggregation and `RemoveSingleStackAndRefreshDuration`. The simulator keeps independent six-second deadlines and renews the earliest expiry on a qualifying hit at the cap. Native reapplication and expiry still need a runtime trace.
