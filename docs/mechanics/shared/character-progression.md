# Character progression

`character-stats REQUEST.json` reports base, growth and breakthrough HP,
ATK and DEF, plus Ultimate Energy capacity. The
[typed character definitions](../../../crates/data/src/constants/character/definitions.rs)
supply those base inputs, element and weapon group. Default Crit Rate is 5%,
additional Crit DMG is 50%, and Charge and Break efficiency are both 100%.
Equipment and live buffs apply through [damage and stat zones](damage-and-stat-zones.md).

`DT_PlayerPackData.ChargeMax` is 100 for both [Shinku](../characters/shinku/action-damage.md) and [Hotori](../characters/hotori/time-stop-resource-and-cooldown.md). Shinku's report uses 60 Defiant Spirit (`DT_ShinkuEffectFigure.ShinkuUltraEnergyMax`). Crimson Fury spends all 60 and no ordinary Energy. Hotori reports 100 Energy but uses a 120-point Timepiece in combat (`DT_JinEffectFigure.Jin_MaxTimeValue`).

See the [character index](../characters/README.md) for individual effects.

## Request and scope

The [example request](../../../examples/character-constants.json) uses schema
1, content ID `ntesim-current`, a canonical `character:NATIVE_ID` and integer
level and breakthrough. The service rejects unsupported identities, unknown
fields and invalid values. Its `character-constants-v1` report retains each
calculation term and input fingerprints for replay.

This service projects static stats. Combat adapters own skill, passive and
awakening behavior. A valid stat projection alone leaves build legality and
whether the build can be acquired in game unverified.

## Exact growth rule

For base stat `B`, level `L` and breakthrough stage `S`:

```text
HP/DEF growth = round_positive(B * 8 * (L - 1) / 100)
ATK growth    = round_positive(B * 5 * (L - 1) / 100)
HP/DEF bonus  = round_positive(B * 8 * S / 10)
ATK bonus     = round_positive(B * 5 * S / 10)
total         = B + growth + bonus
```

Round growth and bonus separately to the nearest integer, with positive
halves rounded up. Only the selected stage's breakthrough bonus applies.
`DT_Character.ElementData` identifies the base pack and the level and breakthrough prefixes. `DT_CharacterBreakthroughDataTable.ModifyPackID` selects the stage pack. Stage 0 has no matching modifier rows, so [the model assumes zero bonus](build-legality.md).

For Edgar at level 50, stage 3, `DT_PlayerModifyPackData` rows `Edgar_lv_50` and `Edgar_stage_3` give 130 and 80 ATK. With 53 base ATK, `53 + round(129.85) + round(79.5) = 263`. Rounding only the total gives 262.

## Talent purchases

| Breakthrough stage | 0 | 1 | 2 | 3 | 4 | 5 | 6 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [Character level cap](../../../crates/data/src/constants/character/progression.rs) | 20 | 30 | 40 | 50 | 60 | 70 | 80 |
| Maximum purchased talent level | 1 | 1 | 2 | 4 | 6 | 8 | 10 |

Scripts select the stage by cap. Character level must be between 1 and that cap. Native requests without a cap use the first stage that fits.

Every proactive slot, including Support, starts at level 1. In `DT_CharacterAbilityConfig.LevelsCostItems`, coordinate L buys level L + 1. `RequireTupoLevel` sets the limits above and `RequireAwakenLevel` is always zero.

## Character passives

The model assumes purchase at the first eligible stage, 2 and 4 respectively (`PassiveAbilityList[1]`, cost coordinate 0). Builds track no separate purchase state. Each passive still requires its combat trigger.

## Awakening selection

Rank N selects the first N effects. An explicit list selects distinct indices 1–6. Each index identifies an `EffectID` in the owner's `AwakenEffectStructList`. Resonance counts selections, consistent with the English and Chinese exchange and bonus descriptions in `ST_Ui.ui_characterawaken_08` through `_10`. Effect 3 alone grants no resonance.

[Action projection](native-action-projection.md) applies `resonance_3` by `SkillName` after purchase checks. With at least three awakenings selected, the usual bonus is one level each to Normal, Skill and Burst. Edgar and Linko gain a Support level in place of Normal. Chiz gains a buff only. At stage 3, Edgar with effects 1, 2 and 4 can buy Support 4 and use level 5 (index 4). Buying 5 requires stage 4.

The model ignores acquisition gates such as Lacrimosa's `1004AwakenEffect.Effect6.AwakenUnlockQuest = L110139`. Until completion, `ST_Common.ui_awaken_unlock_quest` directs players to another effect.
