# Speedy Hedgehog

`set:Suit11`

## Set bonuses

> Epic (2): Charge Efficiency +12%.

> Legendary (4): Increases all allies' ATK by 15% for 20s after the wearer casts Ultimate. Effect does not stack.

## Simulator behavior

An admitted wearer Ultimate grants team actors 15% ATK for 20 seconds.
Another admissible Ultimate from a wearer refreshes the shared effect, which
has one active instance.

## Open questions

Native callback timing and clock behavior remain unverified.

## Client evidence

### Two pieces

- Modifier pack `DT_EquipmentModifyData` → `GetEfficiency_2`.
- Static contribution `ChargeGetEfficiencyBase=12.0%`.

### Four pieces

- Buff class `BlueprintGeneratedClass'Buff_Equipment_GetEfficiency2_4_C'`.
- **Curve Parameters from `CT_Equipmentbuff`**:
  - `GetEfficiency2_4_Atk` = `[0.15]`
  - `GetEfficiency2_4_CD` = `[20.0]`

`Equipment_015` adds `Buff_Equipment_GetEfficiency2_4_1` on `BUFF_EVENT_Q_SKILL_BEGIN`. The child adds `AtkUp` and has a global component, `AggregateByTarget` and a limit of one. This agrees with the whole-team wording of Chinese `ST_Equipment.GetEfficiency_4`. Two wearers casting five seconds apart give a teammate with 500 base ATK a single 75 ATK bonus until 25 seconds after the first cast under the simulator's refresh rule.

The child carries [`Event.Common.OnlyServer`](../../shared/evidence-applicability.md#server-side-behavior). The simulator grants the bonus before same-time hits. The client data alone cannot establish server refresh timing.

[Rust implementation](../../../../crates/content/src/sets/speedy_hedgehog)
