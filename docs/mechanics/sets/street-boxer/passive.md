# Street Boxer (Street Boxer) — set effects

- Native identity: `set:Suit5`.
- Responsibility: this card owns the set's threshold effects and combat execution model.

## 2-piece set bonus

> Epic (2): Lakshana DMG +10%.

- **Modifier Pack Binding**: `DT_EquipmentModifyData` -> `Lakshana_2`.
- **Stat Contributions**: `DamageUpLakshanaBase=10.0%`.
- **Formula Zone**: Evaluated during static build compilation (`ntesim_data::stat_projection`); adds directly into the character's base/damage stat pool.

## 4-piece set bonus

> Legendary (4): Increases Crit Chance by 14%. After the team triggers Remora or Stain, increases Crit Chance by an extra 14% for 20s.

- **Blueprint / Buff Class**: `BlueprintGeneratedClass'Buff_Equipment_Lakshana2_4_C'`.

## Combat procs and team interactions

- `Buff_Equipment_Lakshana2_4` supplies an infinite additive `CritBase` modifier from `Lakshana_4_1=.14`. Its timed child `Buff_Equipment_Lakshana2_4_2` independently adds `Lakshana_4_2=.14` to the same attribute for `Lakshana_4_CD=20` seconds. The October 16 English client string and the Chinese source both describe the second increase as additional.
- `sets.street_boxer_v2` adds the baseline once. Equipped build projection includes it in static `CritBase`. Each team Cycle that produces Stain or Remora starts one self-only window for every living wearer, including off-field teammates outside the triggering pair. Further qualifying reactions refresh the same world-time window. At expiry the wearer retains the baseline. Packet-specific fixed crit overrides take precedence.
- With an ordinary crit rate of 50%, Rust fixtures check 64% without the window and 78% during it. Enhanced Remora's target-specific 10 percentage points apply separately. Native callback dispatch and exact clock behavior remain unverified.

## Complete implementation handoff

- **Engine Mapping & Zone Placement**:
  - 2-piece effect applies statically in compiled build stats.
  - 4-piece unconditional crit compiles statically. The temporary crit bonus uses the team reaction listener.
- **Independent Verification Case**:
  - Equipping 2 pieces of Street Boxer activates `Lakshana_2` (DamageUpLakshanaBase=10.0%).
  - Equipping 4 pieces unlocks `BlueprintGeneratedClass'Buff_Equipment_Lakshana2_4_C'`, transitioning active/powered combat multipliers when activation conditions are satisfied.
  - Replay and multi-trial traces verify determinism and exact stat conservation.
