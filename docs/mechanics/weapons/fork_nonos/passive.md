# First Step to Success — Noros

First Step to Success (`weapon:fork_nonos`) contributes 380 base ATK and
20% ATK at level 80 and breakthrough 6. See
[weapon progression](../../shared/equipment-builds.md).

## Combat model

An admitted Redirect Skill grants the wearer 12/13/14/15/16% ATK at T1–T5
before impact. The bonus joins the ATK percentage stat and lasts for ten
world seconds. Expiry precedes a hit at the same timestamp, including
off-field Pact damage.

The 20-second internal cooldown starts at admission on the combat timeline.
A cast at the exact cooldown deadline can trigger a new window. Switching
preserves both timers. Rejected casts, other actions and casts during the
cooldown leave the timers intact.

## Evidence

Refinement values come from `DT_ForkUpgradeStarDataTable` and `CT_ForkBuff`.
Cast admission and the exact timer boundaries are simulator rules. See the
[combat test](../../../../crates/content/src/simulation/tests/noros_cycles.rs)
and [continuing Pact example](../../../../examples/first-step-pact-cycles.nte).
