# Diabolos

`set:Suit1`

## Set bonuses

> Epic (2): Chaos DMG +10%.

> Legendary (4): Ignores 12% of enemies' Chaos RES. Ignores 24% of enemies' Chaos RES for 20s after the wearer participates in Nova or Scorch reactions.

## Simulator behavior

`sets.diabolos_v2` binds the reaction window through equipped-effect participation dispatch. A qualified engine Cycle snapshots its reaction owner, then treats both living outgoing/incoming actors as participants before spending the outgoing pool and producing the reaction. Each Diabolos wearer among those two receives a self-only twenty-second world-clock window for Nova/Scorch, regardless of reaction ownership.

Its 24-point Chaos RES ignore **replaces** the baseline 12; it does not add to 36. Reparticipation refreshes one window, field exit preserves it, and exact expiry restores 12. Deliveries of Chaos Scorch read the damage owner's same live ignore value. Same-actor/unqualified switches, Blossom, unrelated equipped teammates and non-Chaos packets receive no powered effect.

## Open questions

The modeled participation rule and clock still need native confirmation.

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

The projector consumes only the three typed curve values. The existing gear validation boundary checks horizon plus duration before execution; the dispatcher prepares every participant's buff, assumptions and causal receipt before publishing any of them.

[Rust implementation](../../../../crates/content/src/sets/diabolos)

## Checks and calculations

The [Rust owner tests](../../../../crates/content/src/simulation/tests/diabolos.rs) isolate the RES zone with ATK 1000, coefficient 1, level-80 DEF factor 1/2 and original RES .20. Baseline `.20-.12=.08` gives **460**. During the window, `R=-.04` uses the selected `standard_rational` branch: `1-R/(1-R)=27/26`, giving exactly **6750/13**. Incorrectly summing to .36 would give 16500/29. Hits immediately before/at/after 20 s distinguish expiry; a second qualified Cycle at 10 s extends it to 30 s. Other checks cover incoming nonowner participation, both equipped participants, third-party exclusion, other elements/reactions, failed preparation and explicit-overlay missing/invalid parameters. Native/WASM/Worker compare legal four-piece sources over two continuing Nova and Scorch cycles with aggregation/replay.

For an ordinary Scorch tick from a level-80 Chaos owner with zero Cycle Intensity, the 2,700 base damage meets 1,080 DEF and 20% Chaos RES. With the powered set the tick deals `2700 × 1/2 × 27/26 = 18225/13` noncritical damage. The [Scorch check](../../../../crates/content/src/simulation/tests/diabolos.rs) verifies all 15 ticks against the damage owner's bonus.
