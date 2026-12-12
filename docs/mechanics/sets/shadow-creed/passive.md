# Shadow Creed

- Native identity: `set:Suit8`.

## 2-piece set bonus

> Epic (2): ATK +10%.

- **Modifier Pack Binding**: `DT_EquipmentModifyData` -> `Attack_2`.
- **Stat Contributions**: `AtkUp=10.0%`.

## 4-piece set bonus

> Legendary (4): Increases wearer's ATK by 25% for 20s after casting a Skill.

- **Blueprint / Buff Class**: `BlueprintGeneratedClass'Buff_Equipment_Atk_4_C'`.

## Combat procs and team interactions

`Buff_Equipment_Atk_4` applies the timed child on `BUFF_EVENT_SKILL_REALFINISH`. Its child contributes `Attack2_4_AtkUp=.25` for `Attack2_4_CD=20` seconds. Aurelia's Skill and the profiled Akane, Chaos and Elyms Skills use their existing finish callbacks. Other skill paths approximate the trigger at successful admission until their finish events are modeled. The buff belongs to the wearer and reapplication refreshes one window.
