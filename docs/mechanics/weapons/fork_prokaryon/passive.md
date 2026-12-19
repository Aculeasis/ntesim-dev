# Us.

`weapon:fork_Prokaryon` is a Blue group-three Arc.

## Simulator behavior

`weapons.prokaryon_v1` adds the tier ratio to the wearer's additive damage
bonus on eligible delivered packets, including off-field hits. The simulator
uses the native source category for packets without a specific tag override.
Native category X carries `State.Damage.Melee` on Nanally, Hathor, Aurelia and
Exe's plunges. Aurelia's two category-Z perfect-dodge bullets carry the same
tag. Linko's charged branch carries `State.Damage.Skill`, and Exe's
Echo attack and explosion carry `State.Damage.Summon`. All three have category A
and lack `State.Damage.Melee`. Linko's Xiaozhen pulse also fails this
tag check despite category A. Unknown or missing categories stop evaluation
when the simulator must fall back to category. Duplicate configured
passives fail validation.

## Open questions

The category fallback remains an assumption for packets with no confirmed damage tag.

## Refinement scaling

**Protocore**

> Increases the wearer's Basic Attack damage by `{0}`.

Each `DT_ForkUpgradeStarDataTable` tier binds the wearer-only
`Buff_Fork_Prokaryon_<tier>_1` and marks `CT_ForkBuff:buff_Prokaryon_Up` as a
percentage.

See [refinement parameters](../../shared/weapon-refinement-values.md) for the tier values.

## Client evidence

### Native buff and packet eligibility

The five `Buff_Fork_Prokaryon_<tier>_1` assets add to `DamageUpGeneralBase` and
require source tag `State.Damage.Melee`. `Cau_Fork_Prokaryon_1` checks the
wearer's installed buff classes from T5 down to T1 and reads the matching
`buff_Prokaryon_Up` value. The buffs inherit infinite duration and a one-stack
limit from `Buff_Fork_Base`. The serialized `buff_bogetedeliwu_CD` duration
magnitude is inactive under that duration policy.

[Xiaozhen's off-field hit](../oraora/passive.md#xiaozhens-off-field-hit) lacks the required tag. With 1,000 ATK and no other
modifiers, the level-one pulse deals `1000 × 0.50 = 500` at every tier.

## Checks and calculations

The [continuing Nanally script](../../../../examples/prokaryon-normal-cycles.nte)
uses two five-stage chains separated by a teammate's chain and an automatic
Support. With 1000 ATK and an authored 25% damage bonus, the 56 Basic Attack
hits use their native coefficients times `1.25 + [.12, .13, .14, .15, .16]` at
T1–T5. Each Support recipient takes `2000 × 1.25 = 2500`. Separate native
cases fix T1 and 1000 ATK with zero defense and resistance. Nanally's plunge
deals `1000 × .50 × 1.12 = 560`, and Linko's charged branch deals
`1000 × 1.00 = 1000`.
