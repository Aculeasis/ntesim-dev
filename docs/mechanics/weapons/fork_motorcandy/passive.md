# Fluff of Fleetness

`weapon:fork_MotorCandy` · `EItemQuality::ITEM_QUALITY_ORANGE` · `ECharacterGroupType::CHARACTER_GROUP_TYPE_TWO`
- Global Version 1.4 Circle Bounty offered Fluff of Fleetness in Arc-light Trove II from September 30 after the update through November 10, 2026 at 23:59 (UTC+8). [Official Version 1.4 patch notes](https://nte.perfectworld.com/en/article/news/gamenews/20260929/264409.html)

## Simulator behavior

`weapons.motor_candy_v1` starts a world-time clock at initial active
placement and each successful entry. Every full second adds one wearer-only
stack up to five per source. Departure clears the stacks and invalidates the pending
tick. Same-actor and rejected switches preserve the clock. Each stack adds
its refinement ratio against base ATK alongside existing ATK%. Idle time
advances the clock. The rank buff, timer and stacks inherit infinite duration,
so the 10 s magnitude cannot expire them. Removing the buff clears both timer and stacks. Initial activation, defeat cleanup, equal-time ordering,
and delivery-time stack reads are simulator rules.

## Open questions

Native timing of the initial field entry and equal-time switches remains unverified.

## Refinement scaling

**Motor Candy**

> Increases `{1}` ATK every `{0}`s while the wearer is the active character, up to 5 stacks. Resets when the wearer leaves the field.

See [refinement parameters](../../shared/weapon-refinement-values.md) for the tier values.

## Checks and calculations

In the [A0 Mint and Adler rotation](../../../../examples/motor-candy-field-cycles.nte), each entry starts at zero stacks and reaches five after five seconds. Cooldowns and resources persist across swaps. Only the wearer's Normal and Skill damage changes. At 1,000 base and 2,000 compiled ATK, each stack adds 50/60/70/80/90 ATK at T1–T5, giving 2,250/2,300/2,350/2,400/2,450 at cap.

With 600 character base ATK and a fully upgraded Fluff of Fleetness, the
build has 1,112 base ATK and gains 44 percentage points of Crit DMG from the
weapon. Five T1 stacks contribute `1,112 × 0.25 = 278` additional ATK.
