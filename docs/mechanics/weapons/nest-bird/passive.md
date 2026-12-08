# Tears Beneath the Mask

`weapon:fork_NestBird` is an Orange Group Four weapon with an empty exclusive-character list.

## Base stats and scaling

The item row in `DT_ForkItemData` binds `upgrade_pack_Fork_rank52_1` and
`Breakthrough_pack_fork_NestBird`. Level 1 starts at 33 Base ATK and 11.00%
ATK. The table shows each stage at its own level cap.

| Stage | Level cap | Level ATK | Breakthrough ATK | Total Base ATK | ATK bonus (`AtkUp`) |
|---|---:|---:|---:|---:|---:|
| 0 | 20 | 116 | 0 | 116 | 11.00% |
| 1 | 30 | 160 | 21 | 181 | 13.75% |
| 2 | 40 | 203 | 43 | 246 | 16.50% |
| 3 | 50 | 247 | 66 | 313 | 19.25% |
| 4 | 60 | 290 | 89 | 379 | 22.00% |
| 5 | 70 | 334 | 112 | 446 | 24.75% |
| 6 | 80 | 377 | 135 | 512 | 27.50% |

For a character with 600 Base ATK, the maxed weapon gives 1,112 combined Base
ATK and contributes 27.50 percentage points to the ATK bonus pool.

## Refinement scaling

The localized **Nestbound Bird** tooltip says the wearer's Ultimate hits apply
Warning Gaze to the enemies hit, reducing their outgoing damage. The effect
does not stack.

The tooltip comes from `DT_ForkUpgradeStarDataTable`. Damage reduction and
duration use [typed sparse curves](../../../../crates/data/src/weapon_curves/mod.rs).
`buff_NestBird_down` retains signed native ratios which the owner explicitly
converts to positive reduction magnitudes. `buff_NestBird_CD1` retains keys at
T1 and T5. T2–T4 use the T1 key through constant interpolation.

| Rank | Outgoing damage reduction | Mark duration |
|---|---|---|
| T1 | 18% | 20s |
| T2 | 21% | 20s |
| T3 | 24% | 20s |
| T4 | 27% | 20s |
| T5 | 30% | 20s |

## Activation and trigger mechanics

The PC 1.4.0 build 566459 exports bind each `Buff_Fork_NestBird_Lv1` through
`Lv5` carrier to two `BUFF_EVENT_SKILL_AFTER_HIT` operations on the hit target.
They remove and then add `Buff_Fork_NestBird_Effect`. Both use
`Con_UltraSkilCheck`, which checks the `State.Damage.UltraSkill` asset tag on the
instigator's current damage effect. The marked effect uses `buff_NestBird_CD1`,
aggregates by target with a stack cap of one, and adds the signed
`buff_NestBird_down` value to the target's `DamageUpGeneralBase`.
`Cau_Fork_NestBird` selects the curve rank from the instigator's tier carrier.

`weapons.nest_bird_v2` uses damage source category Q for the Ultimate gate.
The `DT_SkillDamageData` category agreed with the serialized tag for all 143
matching effect assets checked for Sakiri, Skia, Zankou, Blackbird and Chiz,
including Zankou's Bloodfeast and Vile Ash. Each connected eligible
packet marks its actual target after damage settles, including off-field Vile
Ash ticks. The model tracks one stack per wearer and target, with reapplication
resetting the 20-second expiry. It reports the outgoing reduction as mark
state because the declared dummies are stationary and have no attack rotation.

Native dispatch and interaction between different wearers' marks remain
unverified. The tier carriers reference the shared 10-second
`buff_bogetedeliwu_CD` in their duration magnitude without serializing a
duration policy. The frozen table also contains the 30-second
`buff_NestBird_CD2` curve without a consumer identified in the passive assets.
Both observations remain outside the modeled trigger and expiry rules.

## Verification

The [Vile Ash tests](../../../../crates/content/src/simulation/tests/zankou_dot.rs)
check all five ratios on two dummies during off-field ticks. The
[continuing-cycle test](../../../../crates/content/src/simulation/tests/nest_bird_cycles.rs)
uses [the shared script](../../../../examples/nestbird-gaze-cycles.nte) with an
A4 Zankou wearer, two Bloodfeast casts, an interleaved 30-input melee chain and
a swap to Mint. It checks 29 ticks per target per cast, 240 energy spent, charge
and fractional carry from melee packets and Mint Support, deterministic replay
and both marks expiring at 109.868376s without changing settled damage. The
[transport fixture](../../../../web/tests/fixtures/equipped_dot_parity.mjs)
uses the same script for native, WASM and Worker parity.
