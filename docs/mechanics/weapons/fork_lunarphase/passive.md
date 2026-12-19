# Blushing Mirage

`weapon:fork_LunarPhase` · `EItemQuality::ITEM_QUALITY_ORANGE` · `ECharacterGroupType::CHARACTER_GROUP_TYPE_FIVE`

## Simulator behavior

The `weapons.lunarphase_v1` model adds the ATK percentage of combined base
ATK to the wearer's live ATK. Successful Ultimate admission starts or
refreshes the one-stack window before same-time hits, including Shinku's
admitted Rage follow-ups. The Cosmos bonus joins the ordinary damage zone
for Cosmos packets. DEF ignore is independent of the wearer's damage
element. Switching preserves the window, which expires on the World clock
before equal-time hits.

## Open questions

Native callback order, clock behavior, listener cleanup and Rage follow-up event dispatch remain unverified.

## Refinement scaling

**Moonphase Shift**

> Increases ATK by `{0}`.  After casting Ultimate, increases the wearer's Cosmos DMG dealt by `{1}` and allows the wearer to ignore `{2}` of enemy DEF for `{3}`s. Resets the duration when triggered again.

The T1–T5 parameters come from `DT_ForkUpgradeStarDataTable` and `CT_ForkBuff`.

See [refinement parameters](../../shared/weapon-refinement-values.md) for the tier values.

## Build notes

The localized item row describes Shinku's exclusive effect as a weapon skin.

## Client evidence

Blushing Mirage debuted in the limited Resolve Special Arc Research Program on
July 8, 2026 and returned in Global version 1.5.
[Official version 1.2 patch notes](https://nte.perfectworld.com/en/article/news/gamenews/20260706/263029.html),
[official version 1.5 patch notes](https://nte.perfectworld.com/en/article/news/gamenews/20261109/264948.html)

The PC 1.4 client binds each refinement to a wearer-only
`Buff_Fork_LunarPhase_Lv1` through `Buff_Fork_LunarPhase_Lv5` listener. These
listeners inherit infinite duration and add `AtkUp`. They add
`Buff_Fork_LunarPhase_Effect` to the wearer on `BUFF_EVENT_Q_SKILL_BEGIN` and
remove it on `BUFF_EVENT_FINISH`. The child effect has a one-stack cap per
recipient, lasts 20 seconds via `CT_ForkBuff:buff_LunarPhase_CD`, and adds
`DamageUpCosmosBase` and `DefIgnore`. The three `Cau_Fork_LunarPhase*`
magnitude functions select their corresponding curves by checking the
wearer's refinement listener. The child leaves its refresh policy implicit.
The tooltip specifies a duration reset on retrigger.

## Checks and calculations

The [continuing legal Shinku script](../../../../examples/blushing-mirage-cosmos-cycles.nte)
funds two initial Bursts from zero, spends 120 Defiant Spirit and lets both
weapon windows expire. Rust checks all five refinements packet by packet,
including Shinku's separate Surging Crimson and Wrathscale modifiers and
Mint's unaffected damage. With 1,000 base ATK, 1,500 compiled ATK, 25%
general damage bonus, 1,080 target DEF and zero resistance, T1 adds 200 ATK.
The first level-one Normal packet deals 193.375 noncritical damage. The first
Burst packet deals exactly 149073/376, from
`0.185 × 1700 × (1 + 0.25 + 0.30 + 0.50 + 0.32) / (2 - 0.12)`.

A wearer with 600 character base ATK and the level 80, stage 6 Arc has
1,170 combined base ATK and gains 24 percentage points of CRIT Rate from the
Arc. Moonphase Shift at T1 adds `1170 × 0.20 = 234` ATK.
