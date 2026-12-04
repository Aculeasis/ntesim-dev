# Stellar Veil

Native identity `weapon:fork_moon`. Aqua Astra adds the refinement's Psyche DMG bonus to the wearer.

## Base stats and scaling

Base weapon ATK follows the upgrade progression curve and breakthrough stages:

| Level | Base ATK (Curve) | Breakthrough Stage | Max Level | Breakthrough ATK Add | Secondary Stat |
|---|---|---|---|---|---|
| Lv 1 | 33.0 | Stage 0 | Max Lv 20 | +0.0 | AtkUp: 11.00% |
| Lv 20 | 116.0 | Stage 1 | Max Lv 30 | +21.0 | AtkUp: 13.75% |
| Lv 40 | 203.0 | Stage 2 | Max Lv 40 | +43.0 | AtkUp: 16.50% |
| Lv 60 | 290.0 | Stage 3 | Max Lv 50 | +66.0 | AtkUp: 19.25% |
| Lv 80 | 377.0 | Stage 4 | Max Lv 60 | +89.0 | AtkUp: 22.00% |
| Lv 80 | 377.0 | Stage 5 | Max Lv 70 | +112.0 | AtkUp: 24.75% |
| Lv 80 | 377.0 | Stage 6 | Max Lv 80 | +135.0 | AtkUp: 27.50% |

- At level 80 with Breakthrough 6, the weapon contributes 512 base ATK and 27.5% ATK.

## Refinement scaling

Parameters across refinement ranks T1 to T5 from `DT_ForkUpgradeStarDataTable` and `CT_ForkBuff`:

| Rank | Psyche DMG | CRIT DMG per stack | Duration (s) |
|---|---|---|---|
| T1 | 12.00% | 2.00% | 5.00 |
| T2 | 14.50% | 2.40% | 5.00 |
| T3 | 17.00% | 2.80% | 5.00 |
| T4 | 19.50% | 3.20% | 5.00 |
| T5 | 21.00% | 3.60% | 5.00 |

## Stack timing

A connected Psyche packet grants one CRIT DMG stack after damage, up to 10 stacks. The shared .1-second cooldown runs from the last accepted grant. Accepted grants at cap refresh the shared five-second lifetime. The bonus survives field exit and expires before equal-time hits.

Legato's closely spaced fourth-stage hits exercise the cooldown across distinct timestamps. The continuing scenario reaches cap twice, with expiry while Aurelia is off field. [Scenario](../../../../examples/stellar-veil-critical-cycles.nte) · [Aurelia timing](../../characters/aurelia/action-damage.md#public-timing)
