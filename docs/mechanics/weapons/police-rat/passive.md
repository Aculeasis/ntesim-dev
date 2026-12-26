# Hethereau's Keeper — Justice Executioner

`weapon:fork_PoliceRat` is Hethereau's Keeper. Justice Executioner is the passive title. The frozen item row marks it Orange and Group One (Solid), with an empty exclusive-character list.

## Simulator behavior

`weapons.police_rat_v3` applies the live base-ATK-scaled ATK ratio and uses the dummy's authored `boss=true` flag for the additive damage bonus.

Explicit `haniel arc` by the living, active wearer starts the modeled 30 s summon and wearer cooldown. Officer Whisker attacks once per World second, including the final tick at +30 s in an uninterrupted cycle. Under the [shared clock policy](../../shared/clocks-and-action-timing.md), active Time Stop consumes summon lifetime and pauses attacks without catch-up.

Each Physical ATK hit reads live wearer and target stats. Attacks continue off field until wearer defeat. Pending owner hits cancel on defeat. A second admission at exact cooldown readiness keeps continuing resources and records a new generation and its own Arc command parent. The input receipt retains the resolved Arc ability under [ADR-0012](../../../decisions/0012-admitted-arc-input-identity.md).

Each modeled tick keeps the previous living dummy or selects the lowest living index. Every living dummy is in range. The train ends when no living dummy remains. A same-time defeat after selection can cancel delivery, with no second selection on that tick.

## Open questions

Native recipient selection, damage element behavior and stat capture remain unverified.

Cooldown propagation between multiple wearers remains unverified.

The summon’s choice of attack, native cadence and hit count remain unresolved.

## Refinement scaling

> Increases ATK by `{0}`. Increases damage dealt to Bosses by `{1}`. Unlocks Arc: Officer Whisker. Arc: Officer Whisker — Summons Officer Whisker to assist in combat. Officer Whisker continuously attacks enemies, dealing `{2}` of the wearer's ATK as damage per hit. Lasts 30s. Cooldown: `{3}`s.

See [refinement parameters](../../shared/weapon-refinement-values.md) for the tier values.

## Client evidence

The model uses T2 and T4 coefficients of 125% and 175%, matching NTEGame. Prydwen lists 120% and 180%. [NTEGame](https://www.ntegame.com/arcs/Hethereaus_Keeper_5_fork_PoliceRat/), [Prydwen](https://www.prydwen.gg/neverness-to-everness/arcs)

The wearer's tier sets the ATK and Boss damage bonuses. Their infinite duration overrides the unused 10 s magnitude. The summon uses input 18, a shared cooldown and a separate 30 s lifetime, matching both tooltip languages.

Both projectiles deal Normal category F damage tagged `State.Damage.Summon` on timed explosion. Their scaling arrays are empty, so the coefficient comes from the wearer's refinement tier. Live attack selection remains uncertain.
