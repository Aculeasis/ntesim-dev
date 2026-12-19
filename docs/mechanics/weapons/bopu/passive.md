# Cosmos Daze, Wild Reverie

`weapon:fork_bopu` · `EItemQuality::ITEM_QUALITY_PURPLE` · `ECharacterGroupType::CHARACTER_GROUP_TYPE_FOUR`

## Simulator behavior

`weapons.bopu_v1` grants one self-only general damage bonus on admitted Support
QTE casts, for 10 s with an independent 20 s ICD. The buff uses the equipped
[refinement ratio](#refinement-scaling) in the ordinary damage-bonus zone,
applies before the admitted Support impact, does not stack, and remains tied
to the wearer while off field. Switching does not reset its clock or ICD.
Support is the sole trigger. An admitted cast against an immune target still
reserves the ICD and grants the buff. A rejected admission grants nothing.

The highest active rank sets the bonus. The bonus and cooldown each cap at one per source and cannot refresh. Removing the rank buff also removes the bonus.

## Open questions

Live hit ordering at expiry and clock behavior through switches remain unverified.

## Refinement scaling

**"Bopp"**

See [refinement parameters](../../shared/weapon-refinement-values.md) for the tier values.

## Checks and calculations

The [shared continuing script](../../../../examples/bopu-support-cycles.nte)
uses legal A0 Sakiri equipment and three reaction-qualified Supports at 0, 15 and 30 seconds.
The independent 20-second weapon cooldown permits grants at 0 and 30 seconds. Rust fixes compiled ATK to 1000 and removes other
bonuses: level-1 QTE hits deal 2360/2420/2480/2540/2600 during the equipped
window at T1..T5, and 2000 at the unbuffed 15-second entry. Each Incantation packet hits both authored dummies. Three packets grant Sakiri
32 energy with carry 7/10, and each teammate 19 with carry 31/50, independently of
two-target fanout. The prerequisite Support model is owned by
[`sakiri.support_packets_v1`](../../characters/sakiri/action-damage.md#automatic-support-bounded-executable-model).
An 80/80 wearer with 600 character base ATK and no other bonuses has
`(600 + 475) × 1.25 = 1343.75` ATK. While Bopp is active, T1 scales the damage
of a 100% ATK packet to `1343.75 × 1.18 = 1585.625` before crit, defense,
resistance and final rounding.
