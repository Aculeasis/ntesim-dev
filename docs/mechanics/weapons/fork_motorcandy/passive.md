# Fluff of Fleetness — passive

- Native identity: `weapon:fork_MotorCandy`.
- Responsibility: this card owns the item's combat passive behavior in the frozen Global package.
- Weapon Quality: `EItemQuality::ITEM_QUALITY_ORANGE`; Group: `ECharacterGroupType::CHARACTER_GROUP_TYPE_TWO`.
- Global Version 1.4 Circle Bounty offered Fluff of Fleetness in Arc-light Trove II from September 30 after the update through November 10, 2026 at 23:59 (UTC+8). [Official Version 1.4 patch notes](https://nte.perfectworld.com/en/article/news/gamenews/20260929/264409.html)

## Base stats and scaling

Level 1 starts at 33 base ATK and +17.60% Crit DMG. `DT_ForkUpgradeData`
and `DT_ForkBreakthroughData` each point to additive modifiers in
`DT_ForkModifyData`. The table shows the stats at each stage's level cap.

| Stage | Level cap | Level ATK | Breakthrough ATK | Weapon base ATK | Crit DMG |
|---|---:|---:|---:|---:|---:|
| 0 | 20 | 116 | +0 | 116 | +17.60% |
| 1 | 30 | 160 | +21 | 181 | +22.00% |
| 2 | 40 | 203 | +43 | 246 | +26.40% |
| 3 | 50 | 247 | +66 | 313 | +30.80% |
| 4 | 60 | 290 | +89 | 379 | +35.20% |
| 5 | 70 | 334 | +112 | 446 | +39.60% |
| 6 | 80 | 377 | +135 | 512 | +44.00% |

## Refinement scaling

**Passive Name**: Motor Candy

> Increases <lv>{1}</> ATK every <lv>{0}</>s while the wearer is the active character, up to <lv>5</> stacks. Resets when the wearer leaves the field.

Parameters across refinement ranks T1 to T5 from `DT_ForkUpgradeStarDataTable` and `CT_ForkBuff`:

| Rank | buff_MotorCandy_CD | buff_MotorCandy_AtkUp |
|---|---|---|
| T1 | 1.00 | 5.00% |
| T2 | 1.00 | 6.00% |
| T3 | 1.00 | 7.00% |
| T4 | 1.00 | 8.00% |
| T5 | 1.00 | 9.00% |

## Activation and trigger mechanics

The frozen client assigns `Buff_Fork_MotorCandy_Lv1` through `Lv5` by
refinement. The rank buff adds `Buff_Fork_MotorCandy_periodic` on field entry
and removes the timer and all stacks on field exit or buff finish. The timer
disables the application tick and applies `Buff_Fork_MotorCandy_Effect` to
the wearer each period. The effect caps additive `AtkUp` at five stacks per
source. `Cau_Fork_MotorCandy` selects `buff_MotorCandy_AtkUp` by the wearer's
rank buff class. These client assets are recorded in the PC 1.4 build 566459
export bundle. The rank asset also references the 10-second
`buff_bogetedeliwu_CD` curve in its duration magnitude. The export omits the
duration policy, so the parent buff's native expiry remains unresolved.

`weapons.motor_candy_v1` starts a world-time clock at initial active
placement and each successful entry. Every full second adds one wearer-only
stack until the cap. Departure clears the stacks and invalidates the pending
tick. Same-actor and rejected switches preserve the clock. Each stack adds
its refinement ratio against base ATK alongside existing ATK%. Idle time
advances the clock. Initial activation, defeat cleanup, equal-time ordering,
and delivery-time stack reads are simulator rules.

The [continuing source](../../../../examples/motor-candy-field-cycles.nte)
uses legal A0 Mint/Adler builds and two field periods. Rust fixes base ATK at
1,000 and compiled ATK at 2,000 and compares every native packet against a
control run with the passive disabled. Each stack adds 50/60/70/80/90 ATK
at T1–T5, giving 2,250/2,300/2,350/2,400/2,450 ATK at the cap. Both entries
emit exactly five one-second ticks. Normal and Skill packets exercise zero,
one and capped stacks. The second period rebuilds from zero while cooldowns
and resources continue, peer damage stays identical, and the final departure
clears the weapon buff.
Native/WASM/actual Worker compare all refinements, complete reports,
aggregation and replay. Existing Rust cases retain equal-time ticks,
initially off-field carriers, stale-generation cancellation, delayed hits,
same-actor/rejected switches and source binding. Native timing and lifecycle
fidelity remain the disclosed checked model.

With 600 character base ATK and a fully upgraded Fluff of Fleetness, the
build has 1,112 base ATK and gains 44 percentage points of Crit DMG from the
weapon. Five T1 stacks contribute `1,112 × 0.25 = 278` additional ATK.
