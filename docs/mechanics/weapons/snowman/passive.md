# The Fools' Spring — Solifugae Vita

The Fools' Spring (`weapon:fork_snowman`) is a purple Group Five Arc in the frozen item table.

## Simulator behavior

The model reads the living wearer's settled shields whenever it samples live ATK. At least one positive, unexpired shield grants the tier bonus once, including while the wearer is off field. The model removes that contribution as soon as the last shield expires or is depleted. The order of shield updates relative to simultaneous damage remains unverified. The model adds `base_atk × tier_bonus` to live ATK. A wearer with 600 character base ATK and the maxed Arc has 995 combined base ATK, so the shield adds 179.1 ATK at T1 or 298.5 at T5.

## Open questions

Global release availability remains unverified.

## Refinement scaling

> Increases ATK by `{0}` while the wearer has a Shield.

`DT_ForkUpgradeStarDataTable` binds T1–T5 to wearer-local `Buff_Fork_snowman_Lv1`–`Lv5` and supplies the percentage hint for `CT_ForkBuff.buff_snowman_AtkUp`.

| Rank | `buff_snowman_AtkUp` |
| --- | --- |
| T1 | 18.00% |
| T2 | 21.00% |
| T3 | 24.00% |
| T4 | 27.00% |
| T5 | 30.00% |

## Base stats and scaling

`DT_ForkUpgradeData` binds levels 1–80 through `upgrade_pack_Fork_rank4_3`. `DT_ForkBreakthroughData` binds the stage caps and modifiers. `DT_ForkModifyData` supplies the two additive `AtkBase` contributions and stage-based `DefUp`.

| Stage | Level cap | Level ATK at cap | Stage ATK | Total base weapon ATK at cap | `DefUp` |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0 | 20 | 88 | 0 | 88 | 21.00% |
| 1 | 30 | 121 | 18 | 139 | 26.25% |
| 2 | 40 | 154 | 36 | 190 | 31.50% |
| 3 | 50 | 187 | 54 | 241 | 36.75% |
| 4 | 60 | 220 | 72 | 292 | 42.00% |
| 5 | 70 | 253 | 90 | 343 | 47.25% |
| 6 | 80 | 286 | 109 | 395 | 52.50% |

At level 1 and stage 0 the Arc grants 25 base weapon ATK and 21% DEF. At level 80 and stage 6 it grants 395 base weapon ATK and 52.50% DEF. The build adds weapon base ATK to character base ATK and applies `DefUp` in the DEF percentage zone.

## Client evidence

Each rank buff adds `Buff_Fork_snowman_Effect` to the wearer on `BUFF_EVENT_SHIELDHEALTHSTART` and removes it on `BUFF_EVENT_FINISH`. The effect adds one `AtkUp` modifier per source. `Cau_Fork_snowman` checks the wearer's rank buff and reads the matching `CT_ForkBuff.buff_snowman_AtkUp` value. The rank buffs and the effect inherit infinite duration from `Buff_Fork_Base` and `Buff_Fork_Sub_Base`, respectively. The serialized `buff_haokewu_CD2` magnitude is 20, while the inherited duration policy is infinite.

The rank cues bind `GC_Buff_Fork_snowman`. It reads `GetShieldHealth` on activation and listens
to both current and maximum shield changes. The two handlers compare
`CurShield` and `NewMaxShieldValue`, respectively, to zero with a tolerance
of 0.000001. Each removes the effect at zero and applies it otherwise.
The simulator uses settled whole shield HP when these updates coincide.

## Checks and calculations

[Adler and Mint](../../../../examples/snowman-blessing-cycles.nte) repeat two
eight-second Blessing windows. Each cycle has 13 Skill packets (three direct
hits and ten ticks), eight [Adler Normal hits](../../characters/adler/action-damage.md#damage-and-resources)
(1 + 1 + 2 + 3 + 1), two Mint hits and one returning Adler Normal. That gives
**2 × (13 + 8 + 2 + 1) = 48 packets**. The first cycle earns nine Karma,
so the second Skill uses a final multiplier of `1 + 9 × 0.02 = 1.18` at A0.

With 1,000 base and total ATK before the passive, Adler's first Normal deals
`201 × 1.18 = 237.18` at T1 or `201 × 1.30 = 261.3` at T5. The returning
Normal lands at shield expiry (8.574703 s and 26.574703 s) for 201 at every
tier. Mint's packets and Adler's DEF-scaled Skill are independent of this
ATK bonus.
