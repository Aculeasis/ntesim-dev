# Mind Royale — passive

- Native identity: `weapon:fork_lingganzhongjiezhe`.
- Responsibility: this card owns the item's combat passive behavior in the frozen Global package.
- Weapon Quality: `EItemQuality::ITEM_QUALITY_PURPLE`; Group: `ECharacterGroupType::CHARACTER_GROUP_TYPE_TWO`.

## Base stats and scaling

`DT_ForkItemData/fork_lingganzhongjiezhe` binds `DT_ForkUpgradeData/upgrade_pack_Fork_rank4_5` and `DT_ForkBreakthroughData/Breakthrough_pack_fork_lingganzhongjiezhe` to additive modifiers in `DT_ForkModifyData`. Level 1 starts at 36 base ATK. The table shows each breakthrough stage at its level cap.

| Stage | Level cap | Level ATK | Stage ATK | Total base ATK | Break Intensity |
|---|---|---|---|---|---|
| 0 | 20 | 124 | 0 | 124 | 24 |
| 1 | 30 | 171 | 25 | 196 | 30 |
| 2 | 40 | 217 | 51 | 268 | 36 |
| 3 | 50 | 264 | 76 | 340 | 42 |
| 4 | 60 | 310 | 102 | 412 | 48 |
| 5 | 70 | 357 | 127 | 484 | 54 |
| 6 | 80 | 403 | 152 | 555 | 60 |

## Refinement scaling

**Passive Name**: Inspiration Terminator

> Grants the wearer <lv>{0}</> Ultimate Energy when casting a Redirect Skill. Triggers up to once every <lv>{1}</>s.

Each `DT_ForkUpgradeStarDataTable/upgradestar_pack_fork_lingganzhongjiezhe_{1..5}` row binds `Buff_Fork_xiangdao_{rank}_1` and lists both parameters with `bIsPercent=false`. The cooldown curve has constant keys of 20 at T1 and T5.

| Rank | `buff_xiangdao_energy` (points) | `buff_xiangdao_CD` (seconds) |
|---|---|---|
| T1 | 10.00 | 20.00 |
| T2 | 12.00 | 20.00 |
| T3 | 14.00 | 20.00 |
| T4 | 16.00 | 20.00 |
| T5 | 18.00 | 20.00 |

## Native effects

The PC_140 / logic 566459 client exports under `Fork_Xiangdao` show all five rank buffs listening for `BUFF_EVENT_SKILL_REALFINISH` on the wearer. `Con_Fork_Xiangdao_1` requires server or standalone execution, a valid source ability system component and absence of `Buff_Fork_xiangdao_1_2`. The listener applies the charge child `Buff_Fork_xiangdao_1_3` and the cooldown child `Buff_Fork_xiangdao_1_2` to the wearer. The cooldown child uses `CT_ForkBuff:buff_xiangdao_CD`, with one stack per source and no duration refresh.

The charge child uses `ChargeExecution` and the `Cau_Fork_Xiangdao` magnitude calculator. The calculator checks the wearer's active rank buff and evaluates `CT_ForkBuff:buff_xiangdao_energy` at that rank's numeric coordinate. The native dispatcher and charge execution remain unresolved, including which action variants emit the finish event, its timestamp under cancellation or switching, and whether the grant scales with charge efficiency.

## Simulator policy and checks

Under `weapons.mind_royale_v1`, admitting a Redirect Skill approximates the native finish event. Admission reserves the weapon cooldown and schedules energy for the captured wearer at the cast timestamp. Delivery requires a living wearer outside Time Piece. Switching preserves the scheduled grant. Death skips delivery without altering the energy ledger or refunding the cooldown. The simulator applies the wearer's charge efficiency, fractional carry and capacity.

For an off-field wearer with efficiency 3/2, carry 1/3 and a pool at 95/100, 18 base energy yields 27 whole units, 5 retained, 22 overflow and carry 1/3. The same callback after death leaves the pool and carry intact and emits no receipt. The energy observation tests also cover fatal incoming damage between Skill admission and grant delivery at the same timestamp. [Energy observation tests](../../../../crates/content/src/simulation/tests/energy_observations.rs)

The continuing Mint example exercises grants at 0, 20 and 40 seconds, a Skill inside the cooldown after the 10-second switch, overflow at the opening full pool, and two paid Bursts. Adler receives ordinary team energy while the weapon grant remains wearer-only. Existing replay and CLI/WASM/Worker coverage uses all five refinements. [Cycle example](../../../../examples/mind-royale-energy-cycles.nte), [Rust cycle test](../../../../crates/content/src/simulation/tests/mind_royale_cycles.rs)

At level 80 and stage 6, 555 weapon ATK joins character base ATK once. The 60 Break Intensity points feed the Break formula. Against the example's zero-DEF/RES dummy with maximum Break gauge 30, the cycle test checks `3603 × (1 + 60/300) × (30/3) = 43236` damage.
