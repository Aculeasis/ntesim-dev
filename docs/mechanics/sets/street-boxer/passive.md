# Street Boxer

`set:Suit5`

## Set bonuses

> Epic (2): Lakshana DMG +10%.

> Legendary (4): Increases Crit Chance by 14%. After the team triggers Remora or Stain, increases Crit Chance by an extra 14% for 20s.

## Simulator behavior

`sets.street_boxer_v2` adds the baseline once. Equipped build projection includes it in static `CritBase`. Each team Cycle that produces Stain or Remora starts one self-only window for every living wearer, including off-field teammates outside the triggering pair. Further qualifying reactions refresh the same world-time window. At expiry the wearer retains the baseline. Packet-specific fixed crit overrides take precedence.

## Open questions

The listener is visible in the client. Native broadcast timing, refresh defaults and the exact clock remain unverified.

## Client evidence

### Two pieces

- Modifier pack `DT_EquipmentModifyData` → `Lakshana_2`.
- Static contribution `DamageUpLakshanaBase=10.0%`.

### Four pieces

- Buff class `BlueprintGeneratedClass'Buff_Equipment_Lakshana2_4_C'`.

`Buff_Equipment_Lakshana2_4` supplies an infinite additive `CritBase` modifier from `Lakshana_4_1=.14`. Its timed child `Buff_Equipment_Lakshana2_4_2` independently adds `Lakshana_4_2=.14` to the same attribute for `Lakshana_4_CD=20` seconds. The October 16 English client string and the Chinese source both describe the second increase as additional.

The wearer listens for Stain (Psyche and Lakshana) and Remora (Lakshana and Cosmos). Either grants the wearer one stack without checking whether they participated in the reaction. This supports off-field activation.

[Rust implementation](../../../../crates/content/src/sets/street_boxer)

## Checks and calculations

With an ordinary crit rate of 50%, Rust fixtures check 64% without the window and 78% during it. Enhanced Remora's target-specific 10 percentage points apply separately.
