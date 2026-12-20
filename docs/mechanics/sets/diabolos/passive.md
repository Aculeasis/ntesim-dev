# Diabolos

`set:Suit1`

## Set bonuses

> Epic (2): Chaos DMG +10%.

> Legendary (4): Ignores 12% of enemies' Chaos RES. Ignores 24% of enemies' Chaos RES for 20s after the wearer participates in Nova or Scorch reactions.

## Simulator behavior

`sets.diabolos_v2` binds the reaction window through equipped-effect participation dispatch. A qualified engine Cycle snapshots its reaction owner, then treats both living outgoing/incoming actors as participants before spending the outgoing pool and producing the reaction. Each Diabolos wearer among those two receives a self-only twenty-second world-clock window for Nova/Scorch, regardless of reaction ownership.

The triggering original Support hit against the selected target uses the powered value in its own damage calculation. Recorded Chaos hits after expiry support this ordering. The preview grants no persistent effect by itself. Reaction consumption and participant windows still depend on the resolved contact.

Its 24-point Chaos RES ignore **replaces** the baseline 12. Reparticipation refreshes one window, field exit preserves it, and exact expiry restores 12. Deliveries of Chaos Scorch read the damage owner's same live ignore value. Same-actor/unqualified switches, Blossom, unrelated equipped teammates and non-Chaos packets receive no powered effect.

## Open questions

Native event timing, the clock and reapplication during the powered window still need confirmation.

## Client evidence

### Two pieces

- Modifier pack `DT_EquipmentModifyData` → `Chaos_2`.
- Static contribution `DamageUpChaosBase=10.0%`.

### Four pieces

- Buff class `BlueprintGeneratedClass'Buff_Equipment_Chaos2_4_C'`.
- **Curve Parameters from `CT_Equipmentbuff`**:
  - `Chaos2_4_CD` = `[20.0]`
  - `Chaos2_4_IgnoreChaos` = `[0.12]`
  - `Chaos2_4_IgnoreChaos2` = `[0.24]`

Scorch and Nova qualify when the wearer is either the previous or current participant. The temporary Chaos Penetration bonus removes the permanent bonus on entry and restores it on exit, so the two cannot stack.

The projector consumes only the three typed curve values. The existing gear validation boundary checks horizon plus duration before execution; the dispatcher prepares every participant's buff, assumptions and causal receipt before publishing any of them.

[Rust implementation](../../../../crates/content/src/sets/diabolos)

## Checks and calculations

At 1000 ATK, coefficient 1, level 80 DEF factor 1/2 and 20% initial RES, baseline `0.20 − 0.12 = 0.08` gives **460** damage. Powered RES is −0.04, so `standard_rational` gives `1 − R/(1 − R) = 27/26` and **6750/13** damage. Stacking both bonuses to 36% would give 16500/29. The effect expires before a hit at 20 s unless refreshed. A qualifying Cycle at 10 s moves expiry to 30 s.

For an ordinary Scorch tick from a level-80 Chaos owner with zero Cycle Intensity, the 2,700 base damage meets 1,080 DEF and 20% Chaos RES. With the powered set the tick deals `2700 × 1/2 × 27/26 = 18225/13` noncritical damage. The [Scorch check](../../../../crates/content/src/simulation/tests/diabolos.rs) verifies all 15 ticks against the damage owner's bonus.
