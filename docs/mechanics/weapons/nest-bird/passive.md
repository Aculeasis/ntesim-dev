# Tears Beneath the Mask

`weapon:fork_NestBird` is an Orange Group Four weapon with an empty exclusive-character list.

## Simulator behavior

`weapons.nest_bird_v2` uses damage source category Q for the Ultimate gate.
For example, Zankou's Ultimate DoT has category Q and `State.Damage.UltraSkill`, while his ordinary DoT has category A and `State.Damage.Melee`. Each connected eligible
packet marks its actual target after damage settles, including off-field Vile
Ash ticks. The model tracks one stack per wearer and target, with reapplication
resetting the 20-second expiry. It reports the outgoing reduction as mark
state because the declared dummies are stationary and have no attack rotation.

## Open questions

Native dispatch and interaction between different wearers' marks remain
unverified. The tier carriers reference the shared 10-second
`buff_bogetedeliwu_CD` in their duration magnitude without serializing a
duration policy. The frozen table also contains the 30-second
`buff_NestBird_CD2` curve without a consumer identified in the passive assets.
Both observations remain outside the modeled trigger and expiry rules.

## Refinement scaling

The localized **Nestbound Bird** tooltip says the wearer's Ultimate hits apply
Warning Gaze to the enemies hit, reducing their outgoing damage. The effect
does not stack.

The tooltip comes from `DT_ForkUpgradeStarDataTable`. Damage reduction and
duration use [typed sparse curves](../../../../crates/data/src/weapon_curves/curves.rs)
that are not listed in the tooltip parameters.
`buff_NestBird_down` retains signed native ratios which the owner explicitly
converts to positive reduction magnitudes. `CT_ForkBuff` uses
linear interpolation. At T3, the T2 and T5 keys for `buff_NestBird_down` give
`−0.21 + (−0.30 + 0.21) / 3 = −0.24`. The T1 and T5 keys for
`buff_NestBird_CD1` both give 20 seconds, so the typed duration curve uses
constant interpolation between them.

## Mark replacement

The hit condition checks `State.Damage.UltraSkill`. Each qualifying hit removes the old mark before applying the new one. The mark caps at one per target and adds the instigator's signed tier modifier to the target's general damage bonus.

## Checks and calculations

In the [A4 Zankou rotation](../../../../examples/nestbird-gaze-cycles.nte), two Bloodfeast casts spend 240 Energy and deal 29 [Vile Ash ticks](../../../../crates/content/src/simulation/tests/zankou_dot.rs) per target per cast, including off-field ticks on both dummies. The intervening 30 melee inputs and Mint Support supply [Charge and fractional carry](../../../../crates/content/src/simulation/tests/nest_bird_cycles.rs). Both marks expire at 109.868376 s without changing settled damage.
