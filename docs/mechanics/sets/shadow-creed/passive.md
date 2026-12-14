# Shadow Creed

`set:Suit8`

## Set bonuses

> Epic (2): ATK +10%.

> Legendary (4): Increases wearer's ATK by 25% for 20s after casting a Skill.

## Simulator behavior

Aurelia's Skill and the profiled Akane, Chaos and Elyms Skills use their existing finish callbacks. The buff belongs to the wearer and reapplication refreshes one window.

## Open questions

Successful admission approximates Skill finish on paths without a finish callback.

## Client evidence

### Two pieces

- Modifier pack `DT_EquipmentModifyData` → `Attack_2`.
- Static contribution `AtkUp=10.0%`.

### Four pieces

- Buff class `BlueprintGeneratedClass'Buff_Equipment_Atk_4_C'`.

`Buff_Equipment_Atk_4` applies the timed child on `BUFF_EVENT_SKILL_REALFINISH`. Its child contributes `Attack2_4_AtkUp=.25` for `Attack2_4_CD=20` seconds.

[Rust implementation](../../../../crates/content/src/sets/shadow_creed.rs)
