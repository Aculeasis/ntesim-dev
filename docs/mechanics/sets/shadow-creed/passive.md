# Shadow Creed

`set:Suit8`

## Set bonuses

> Epic (2): ATK +10%.

> Legendary (4): Increases wearer's ATK by 25% for 20s after casting a Skill.

## Simulator behavior

Aurelia's Skill and the profiled Akane, Chaos and Elyms Skills use their existing finish callbacks. The buff belongs to the wearer and reapplication refreshes one window.

## Open questions

Successful admission approximates Skill finish on paths without a finish callback. In that case the triggering Skill can benefit from the bonus from its first hit. A hit before a modeled finish receives no new bonus.

## Client evidence

### Two pieces

- Modifier pack `DT_EquipmentModifyData` → `Attack_2`.
- Static contribution `AtkUp=10.0%`.

### Four pieces

- Buff class `BlueprintGeneratedClass'Buff_Equipment_Atk_4_C'`.

`Buff_Equipment_Atk_4` applies `Buff_Equipment_Atk_4_Effect` on `BUFF_EVENT_SKILL_REALFINISH` with `BySelf=true`. The child adds `AtkUp` for 20 s (`Attack2_4_AtkUp=.25`, `Attack2_4_CD=20`), capped at one stack per source. Only the infinite parent explicitly specifies `NeverRefresh`. Resetting the child's duration on reapplication remains an assumption. With 1,000 base ATK and no other bonuses, the two-piece bonus gives 1,100 ATK and the timed increase adds 250 for a total of 1,350.

[Rust implementation](../../../../crates/content/src/sets/shadow_creed.rs)
