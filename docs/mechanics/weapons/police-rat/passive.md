# Hethereau's Keeper — Justice Executioner

`weapon:fork_PoliceRat` is Hethereau's Keeper. Justice Executioner is the passive title. The frozen item row marks it Orange and Group One (Solid), with an empty exclusive-character list.

## Simulator behavior

`weapons.police_rat_v3` applies the live base-ATK-scaled ATK ratio and uses the dummy's authored `boss=true` flag for the additive damage bonus.

Explicit `haniel arc` by the living, active wearer starts the modeled 30 s summon and wearer cooldown. The model emits one Physical ATK hit each second from +1 s through +30 s, reads live wearer and target stats, and continues off field until wearer defeat. Pending owner hits cancel on defeat. A second admission at exact cooldown readiness keeps continuing resources and records a new generation and its own Arc command parent. The input receipt retains the resolved Arc ability under [ADR-0012](../../../decisions/0012-admitted-arc-input-identity.md).

Each modeled tick keeps the previous living dummy or selects the lowest living index. Every living dummy is in range. The train ends when no living dummy remains. A same-time defeat after selection can cancel delivery, with no second selection on that tick.

## Open questions

Native recipient selection, damage element behavior and stat capture remain unverified.

Cooldown propagation between multiple wearers remains unverified.

The summon’s choice of attack, native cadence and hit count remain unresolved.

## Refinement scaling

> Increases ATK by `{0}`. Increases damage dealt to Bosses by `{1}`. Unlocks Arc: Officer Whisker. Arc: Officer Whisker — Summons Officer Whisker to assist in combat. Officer Whisker continuously attacks enemies, dealing `{2}` of the wearer's ATK as damage per hit. Lasts 30s. Cooldown: `{3}`s.

| Rank | `buff_PoliceRat_AtkUp` | `buff_PoliceRat_Up` | `buff_PoliceRat_SkillDamage` | `buff_Rat_CD` (s) |
| --- | --- | --- | --- | --- |
| T1 | 15.00% | 15.00% | 100.00% | 60.00 |
| T2 | 17.50% | 17.50% | 125.00% | 60.00 |
| T3 | 20.00% | 20.00% | 150.00% | 60.00 |
| T4 | 22.50% | 22.50% | 175.00% | 60.00 |
| T5 | 25.00% | 25.00% | 200.00% | 60.00 |

## Base stats and scaling

Level 1 starts at 33 base weapon ATK with an 11% ATK secondary stat.

| Stage | Level cap | Level ATK at cap | Stage ATK | Base weapon ATK at cap | ATK secondary |
| --- | --- | --- | --- | --- | --- |
| 0 | 20 | 116 | +0 | 116 | 11% |
| 1 | 30 | 160 | +21 | 181 | 13.75% |
| 2 | 40 | 203 | +43 | 246 | 16.50% |
| 3 | 50 | 247 | +66 | 313 | 19.25% |
| 4 | 60 | 290 | +89 | 379 | 22% |
| 5 | 70 | 334 | +112 | 446 | 24.75% |
| 6 | 80 | 377 | +135 | 512 | 27.50% |

## Client evidence

The model uses T2 and T4 coefficients of 125% and 175%, matching NTEGame. Prydwen lists 120% and 180%. [NTEGame](https://www.ntegame.com/arcs/Hethereaus_Keeper_5_fork_PoliceRat/), [Prydwen](https://www.prydwen.gg/neverness-to-everness/arcs)

The wearer's tier sets the ATK and Boss damage bonuses. Their infinite duration overrides the unused 10 s magnitude. The summon uses input 18, a shared cooldown and a separate 30 s lifetime, matching both tooltip languages.

Both projectiles deal Normal category F damage tagged `State.Damage.Summon` on timed explosion. Their scaling arrays are empty, so the coefficient comes from the wearer's refinement tier. Live attack selection remains uncertain.
